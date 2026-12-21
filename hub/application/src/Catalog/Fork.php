<?php

namespace App\Catalog;

use App\Discography\ReferenceArchive;
use App\Entity\Account;
use Psr\Clock\ClockInterface;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Contracts\HttpClient\Exception\ExceptionInterface;
use Symfony\Contracts\HttpClient\HttpClientInterface;

/**
 * A light account's public repository (0076, 1): read as its forge's
 * archive of the default branch, with no git — as the reference is
 * (0038) —, its catalog files kept in a cache on disk, read again by
 * `app:forks:read`. GitHub, GitLab and Codeberg, whose archives answer
 * to an address with no credentials.
 */
class Fork
{
    /** An archive larger than this is not read: a catalog is a few megabytes. */
    public const LIMIT = 64 * 1024 * 1024;

    private const ADDRESS = '~\A(?:https?://(?:www\.)?|git@)(github\.com|gitlab\.com|codeberg\.org)[/:]([A-Za-z0-9_][A-Za-z0-9_.-]{0,99})/([A-Za-z0-9_][A-Za-z0-9_.-]{0,99}?)(?:\.git)?/?\z~';

    public function __construct(
        #[Autowire(service: 'forks.client')] private readonly HttpClientInterface $http,
        private readonly ReferenceCards $reference,
        private readonly ClockInterface $clock,
        #[Autowire('%kernel.project_dir%/var/forks/%kernel.environment%')] private readonly string $directory,
    ) {
    }

    /** The address as the hub keeps it, `https://<host>/<owner>/<name>`, or null when it cannot read it. */
    public static function address(string $pasted): ?string
    {
        return 1 === preg_match(self::ADDRESS, trim($pasted), $m) ? \sprintf('https://%s/%s/%s', $m[1], $m[2], $m[3]) : null;
    }

    /** The archive of the default branch, from a kept address. */
    public static function archive(string $address): string
    {
        if (1 !== preg_match(self::ADDRESS, $address, $m)) {
            throw new \InvalidArgumentException(\sprintf('Not a repository address: "%s".', $address));
        }
        [, $host, $owner, $name] = $m;

        return match ($host) {
            'github.com' => "https://codeload.github.com/$owner/$name/tar.gz/HEAD",
            'gitlab.com' => "https://gitlab.com/$owner/$name/-/archive/HEAD/$name-HEAD.tar.gz",
            'codeberg.org' => "https://codeberg.org/$owner/$name/archive/HEAD.tar.gz",
        };
    }

    /**
     * Reads the account's repository whole and keeps its catalog files;
     * the account is told (read, moved, or why not). The caller flushes.
     *
     * @return array{cards: int, learned: int} what was read: the cards that differ from the reference's, the artists in `learned/`
     *
     * @throws ForkUnreadable
     */
    public function read(Account $account): array
    {
        $address = $account->getFork() ?? throw new \LogicException('The account follows no repository.');
        try {
            $files = $this->download($address);
        } catch (ForkUnreadable $problem) {
            $account->forkFailed($problem->getMessage());
            throw $problem;
        }

        $kept = $this->kept($account);
        $hash = hash('sha256', json_encode($files, \JSON_THROW_ON_ERROR));
        $this->keep($account, ['address' => $address, 'hash' => $hash, 'files' => $files]);
        $account->forkRead(\DateTimeImmutable::createFromInterface($this->clock->now()), $hash !== ($kept['hash'] ?? null));

        $mine = $this->files($account);

        return [
            'cards' => \count(array_filter(array_keys($mine), static fn (string $p): bool => str_starts_with($p, 'cards/'))),
            'learned' => \count(array_filter(array_keys($mine), static fn (string $p): bool => str_starts_with($p, 'learned/artists/'))),
        ];
    }

    /**
     * The catalog files last read from the account's repository, by path,
     * as an account that syncs holds them: the cards the reference has
     * word for word left out — a fork carries every card (0016), only
     * those changed or made are its own.
     *
     * @return array<string, string>
     */
    public function files(Account $account): array
    {
        $kept = $this->kept($account);
        if (null === $kept || $kept['address'] !== $account->getFork()) {
            return [];
        }
        $reference = $this->reference->cards();
        $files = [];
        foreach ($kept['files'] as $path => $content) {
            if (str_starts_with($path, 'cards/')) {
                $slug = substr($path, 6, -5);
                $card = Card::parse($content);
                if (null === $card || (isset($reference[$slug]) && json_encode($card) === json_encode($reference[$slug]))) {
                    continue;
                }
            }
            $files[$path] = $content;
        }

        return $files;
    }

    /** Forgets what was read: the address changed, or the account goes. */
    public function forget(Account $account): void
    {
        if (is_file($file = $this->file($account))) {
            unlink($file);
        }
    }

    /** @return array<string, string> the catalog files of the archive, by path */
    private function download(string $address): array
    {
        if (!is_dir($this->directory) && !mkdir($this->directory, 0o755, true)) {
            throw new \RuntimeException(\sprintf('Cannot create "%s".', $this->directory));
        }
        $archive = \sprintf('%s/%s.tar.gz', $this->directory, bin2hex(random_bytes(8)));
        try {
            $response = $this->http->request('GET', self::archive($address), ['max_duration' => 120]);
            if (200 !== $response->getStatusCode()) {
                throw new ForkUnreadable('The repository did not answer: is it public, and is the address right?');
            }
            $out = fopen($archive, 'w');
            $size = 0;
            foreach ($this->http->stream($response) as $chunk) {
                $size += \strlen($bytes = $chunk->getContent());
                if ($size > self::LIMIT) {
                    fclose($out);
                    throw new ForkUnreadable('The repository is too large to be a catalog.');
                }
                fwrite($out, $bytes);
            }
            fclose($out);
            $files = iterator_to_array(ReferenceArchive::readAll($archive));
        } catch (ExceptionInterface) {
            throw new ForkUnreadable('The repository could not be reached. The hub tries again tomorrow.');
        } catch (\UnexpectedValueException) {
            throw new ForkUnreadable('The repository’s archive could not be opened.');
        } finally {
            if (is_file($archive)) {
                unlink($archive);
            }
        }

        $files = array_filter($files, static fn (string $path): bool => str_starts_with($path, 'cards/') || str_starts_with($path, 'learned/'), \ARRAY_FILTER_USE_KEY);
        if ([] === array_filter(array_keys($files), static fn (string $p): bool => str_starts_with($p, 'learned/artists/'))) {
            throw new ForkUnreadable('No forkstify catalog in this repository: there is no learned/artists/ at its root.');
        }
        ksort($files);

        return $files;
    }

    /** @return array{address: string, hash: string, files: array<string, string>}|null */
    private function kept(Account $account): ?array
    {
        $file = $this->file($account);
        if (!is_file($file)) {
            return null;
        }
        $kept = json_decode((string) file_get_contents($file), true);

        return \is_array($kept) && \is_string($kept['address'] ?? null) && \is_array($kept['files'] ?? null) ? $kept : null;
    }

    /** @param array{address: string, hash: string, files: array<string, string>} $kept */
    private function keep(Account $account, array $kept): void
    {
        // whole or not at all: a page read meanwhile sees the old one
        $temporary = $this->file($account).'.'.bin2hex(random_bytes(4));
        file_put_contents($temporary, json_encode($kept, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_UNICODE | \JSON_UNESCAPED_SLASHES));
        rename($temporary, $this->file($account));
    }

    private function file(Account $account): string
    {
        return \sprintf('%s/%s.json', $this->directory, $account->getId()->toRfc4122());
    }
}
