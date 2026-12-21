<?php

namespace App\Discography;

use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Contracts\HttpClient\HttpClientInterface;

/**
 * The reference catalog on GitHub, fetched as an archive, with no git
 * (0038): its last commit, and its discographies at that commit.
 */
class ReferenceArchive
{
    public function __construct(
        private readonly HttpClientInterface $http,
        #[Autowire('%env(REFERENCE_REPOSITORY)%')] private readonly string $repository,
        #[Autowire('%env(REFERENCE_BRANCH)%')] private readonly string $branch,
        #[Autowire('%kernel.project_dir%/var/reference')] private readonly string $directory,
    ) {
    }

    public function lastCommit(): string
    {
        $sha = trim($this->http->request('GET', \sprintf('https://api.github.com/repos/%s/commits/%s', $this->repository, $this->branch), [
            'headers' => ['Accept' => 'application/vnd.github.sha', 'User-Agent' => 'forkstify-hub'],
        ])->getContent());
        if (1 !== preg_match('~\A[0-9a-f]{40}\z~', $sha)) {
            throw new \RuntimeException('GitHub did not answer with a commit.');
        }

        return $sha;
    }

    /** @return iterable<string, string> the discographies by slug */
    public function discographies(string $commit): iterable
    {
        foreach ($this->files($commit) as $path => $content) {
            if (str_starts_with($path, 'discography/')) {
                yield substr($path, 12, -5) => $content;
            }
        }
    }

    /**
     * The files the hub reads at a commit, fetched once: `catalog.toml`,
     * `cards/`, `patches/` and `discography/` (0041; 0079, 1).
     *
     * @return iterable<string, string> by path in the catalog
     */
    public function files(string $commit): iterable
    {
        if (!is_dir($this->directory) && !mkdir($this->directory, 0o755, true)) {
            throw new \RuntimeException(\sprintf('Cannot create "%s".', $this->directory));
        }
        $path = \sprintf('%s/%s.tar.gz', $this->directory, $commit);
        $response = $this->http->request('GET', \sprintf('https://codeload.github.com/%s/tar.gz/%s', $this->repository, $commit), [
            'headers' => ['User-Agent' => 'forkstify-hub'],
        ]);
        $out = fopen($path, 'w');
        foreach ($this->http->stream($response) as $chunk) {
            fwrite($out, $chunk->getContent());
        }
        fclose($out);

        try {
            yield from self::readAll($path);
        } finally {
            unlink($path);
        }
    }

    /** @return iterable<string, string> the discographies of an archive, by slug */
    public static function read(string $archive): iterable
    {
        foreach (self::readAll($archive) as $path => $content) {
            if (str_starts_with($path, 'discography/')) {
                yield substr($path, 12, -5) => $content;
            }
        }
    }

    /** @return iterable<string, string> what the hub reads of an archive (the reference's, or a fork's), by path */
    public static function readAll(string $archive): iterable
    {
        $root = 'phar://'.$archive.'/';
        foreach (new \RecursiveIteratorIterator(new \PharData($archive)) as $file) {
            // <repository>-<commit>/<what the hub reads>, nothing deeper;
            // learned/ is a fork's (0076, 1), the reference has none
            $inside = substr($file->getPathname(), \strlen($root));
            if (1 === preg_match('~\A[^/]+/((?:discography|cards|patches|learned/artists|learned/patches)/[a-z0-9][a-z0-9-]{0,199}\.toml|catalog\.toml)\z~', $inside, $match)) {
                yield $match[1] => $file->getContent();
            }
        }
    }
}
