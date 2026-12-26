<?php

namespace App\MusicBrainz;

use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Contracts\HttpClient\HttpClientInterface;

/**
 * The hub's MusicBrainz files (0091, 0093): the builds the workflow
 * publishes as the assets of a release `mb-<build>`, fetched, checked and
 * unpacked under the public directory, `latest.json` written last so that
 * the apps never see a half-unpacked build. The web server serves them as
 * they are: no code answers them.
 */
class Builds
{
    /** The builds kept side by side (0093, 2), and the change lists. */
    public const KEEP = 2;
    public const KEEP_CHANGES = 12;

    /** The archives a build is published in. */
    private const KINDS = ['artist', 'name', 'spotify', 'discography'];

    public function __construct(
        private readonly HttpClientInterface $http,
        #[Autowire('%env(MB_REPOSITORY)%')] private readonly string $repository,
        #[Autowire('%kernel.project_dir%/public/mb')] private readonly string $directory,
        #[Autowire('%kernel.project_dir%/var/mb')] private readonly string $incoming,
    ) {
    }

    /**
     * The newest build published: its name and its assets' addresses.
     *
     * @return array{build: string, assets: array<string, string>}|null
     */
    public function published(): ?array
    {
        $releases = $this->http->request('GET', \sprintf('https://api.github.com/repos/%s/releases?per_page=100', $this->repository), [
            'headers' => ['Accept' => 'application/vnd.github+json', 'User-Agent' => 'forkstify-hub'],
        ])->toArray();
        $found = null;
        foreach ($releases as $release) {
            $tag = (string) ($release['tag_name'] ?? '');
            if (1 !== preg_match('~\Amb-(\d{8})\z~', $tag, $match) || ($release['draft'] ?? false)) {
                continue;
            }
            if (null === $found || $match[1] > $found['build']) {
                $assets = [];
                foreach ($release['assets'] ?? [] as $asset) {
                    $assets[(string) $asset['name']] = (string) $asset['browser_download_url'];
                }
                $found = ['build' => $match[1], 'assets' => $assets];
            }
        }

        return $found;
    }

    /**
     * Whether the build published is served already: a newer one is, or
     * this one with the same checksums — a build published again under its
     * name (the workflow's `force`) is fetched again.
     *
     * @param array{build: string, assets: array<string, string>} $published
     */
    public function served(array $published): bool
    {
        $current = $this->current();
        if (null === $current || $current < $published['build']) {
            return false;
        }
        if ($current > $published['build']) {
            return true;
        }
        $kept = @file_get_contents(\sprintf('%s/%s/SHA256SUMS', $this->directory, $current));
        $url = $published['assets']['SHA256SUMS'] ?? null;
        if (false === $kept || null === $url) {
            return false;
        }

        return $kept === $this->http->request('GET', $url, ['headers' => ['User-Agent' => 'forkstify-hub']])->getContent();
    }

    /** The build the apps are told of, if any. */
    public function current(): ?string
    {
        $latest = @file_get_contents($this->directory.'/latest.json');
        $build = false === $latest ? null : (json_decode($latest, true)['build'] ?? null);

        return \is_string($build) ? $build : null;
    }

    /**
     * Fetch a build, check every asset against its checksum, unpack it
     * beside the others, then name it in `latest.json`.
     *
     * @param array<string, string> $assets by name
     */
    public function install(string $build, array $assets): void
    {
        foreach ([...array_map(static fn (string $k): string => "$k.tar", self::KINDS), 'manifest.tsv.gz', 'SHA256SUMS'] as $needed) {
            if (!isset($assets[$needed])) {
                throw new \RuntimeException(\sprintf('The build %s has no %s.', $build, $needed));
            }
        }
        $this->mkdir($this->incoming);
        $this->mkdir($this->directory.'/changes');
        $sumsText = $this->http->request('GET', $assets['SHA256SUMS'], ['headers' => ['User-Agent' => 'forkstify-hub']])->getContent();
        $sums = $this->checksums($sumsText);

        $partial = \sprintf('%s/.%s.partial', $this->directory, $build);
        $this->remove($partial);
        $this->mkdir($partial);
        try {
            foreach ($assets as $name => $url) {
                if ('SHA256SUMS' === $name) {
                    continue;
                }
                $file = $this->download($url, $this->incoming.'/'.$name);
                if (($sums[$name] ?? null) !== hash_file('sha256', $file)) {
                    throw new \RuntimeException(\sprintf('%s of the build %s does not match its checksum.', $name, $build));
                }
                if (str_ends_with($name, '.tar')) {
                    (new \PharData($file))->extractTo($partial, null, true);
                } elseif ('manifest.tsv.gz' === $name) {
                    rename($file, $partial.'/manifest.tsv.gz');
                } elseif ('changes.json' === $name) {
                    rename($file, \sprintf('%s/changes/%s.json', $this->directory, $build));
                }
                if (is_file($file)) {
                    unlink($file);
                }
            }
            // kept to tell a build published again under its name
            file_put_contents($partial.'/SHA256SUMS', $sumsText);
            $final = $this->directory.'/'.$build;
            $this->remove($final);
            rename($partial, $final);
        } catch (\Throwable $error) {
            $this->remove($partial);
            throw $error;
        }

        $this->announce($build);
    }

    /** `latest.json` written whole, then the builds and change lists no longer kept go. */
    private function announce(string $build): void
    {
        $builds = [$build];
        foreach ($this->builds() as $other) {
            if ($other !== $build && \count($builds) < self::KEEP) {
                $builds[] = $other;
            }
        }
        $changes = array_map(static fn (string $f): string => basename($f, '.json'), glob($this->directory.'/changes/*.json') ?: []);
        rsort($changes);
        $changes = \array_slice($changes, 0, self::KEEP_CHANGES);

        $tmp = $this->directory.'/.latest.json';
        file_put_contents($tmp, json_encode(['build' => $build, 'builds' => $builds, 'changes' => $changes], \JSON_UNESCAPED_SLASHES)."\n");
        rename($tmp, $this->directory.'/latest.json');

        foreach ($this->builds() as $other) {
            if (!\in_array($other, $builds, true)) {
                $this->remove($this->directory.'/'.$other);
            }
        }
        foreach (glob($this->directory.'/changes/*.json') ?: [] as $file) {
            if (!\in_array(basename($file, '.json'), $changes, true)) {
                unlink($file);
            }
        }
    }

    /** @return list<string> the builds on disk, newest first */
    private function builds(): array
    {
        $found = [];
        foreach (scandir($this->directory) ?: [] as $entry) {
            if (1 === preg_match('~\A\d{8}\z~', $entry) && is_dir($this->directory.'/'.$entry)) {
                $found[] = $entry;
            }
        }
        rsort($found);

        return $found;
    }

    /** @return array<string, string> sha256 by file name */
    private function checksums(string $text): array
    {
        $sums = [];
        foreach (explode("\n", $text) as $line) {
            if (1 === preg_match('~\A([0-9a-f]{64})\s+\*?(\S+)\z~', trim($line), $match)) {
                $sums[$match[2]] = $match[1];
            }
        }

        return $sums;
    }

    private function download(string $url, string $path): string
    {
        $response = $this->http->request('GET', $url, ['headers' => ['User-Agent' => 'forkstify-hub']]);
        $out = fopen($path, 'w');
        foreach ($this->http->stream($response) as $chunk) {
            fwrite($out, $chunk->getContent());
        }
        fclose($out);

        return $path;
    }

    private function mkdir(string $dir): void
    {
        if (!is_dir($dir) && !mkdir($dir, 0o755, true) && !is_dir($dir)) {
            throw new \RuntimeException(\sprintf('Cannot create "%s".', $dir));
        }
    }

    private function remove(string $path): void
    {
        if (!file_exists($path)) {
            return;
        }
        $items = new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator($path, \FilesystemIterator::SKIP_DOTS), \RecursiveIteratorIterator::CHILD_FIRST);
        foreach ($items as $item) {
            $item->isDir() ? rmdir($item->getPathname()) : unlink($item->getPathname());
        }
        rmdir($path);
    }
}
