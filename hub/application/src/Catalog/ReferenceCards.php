<?php

namespace App\Catalog;

use Devium\Toml\Toml;
use Symfony\Component\DependencyInjection\Attribute\Autowire;

/**
 * The reference catalog's cards at the commit the hub follows (0079, 1),
 * kept on disk as one file read whole — the proximity grid, the cards
 * parsed, the official patches as they are — rewritten by
 * `app:reference:pull` when the reference moves.
 */
class ReferenceCards
{
    /** The reference's grid when catalog.toml says nothing (the core's DEFAULT_PROXIMITIES). */
    public const PROXIMITIES = ['member' => 5, 'collab' => 4, 'similar' => 4, 'family' => 3, 'scene' => 3, 'influence' => 2, 'audience' => 2];

    /** @var array{commit: string, proximities: array<string, int>, cards: array<string, array<string, mixed>>, patches: array<string, string>}|null */
    private ?array $snapshot = null;

    public function __construct(
        #[Autowire('%kernel.project_dir%/var/reference/catalog.json')] private readonly string $file,
    ) {
    }

    /**
     * Keeps the cards of an archive's files, read at `$commit`.
     *
     * @param iterable<string, string> $files by path, as ReferenceArchive::files gives them
     *
     * @return int the cards kept
     */
    public function keep(string $commit, iterable $files): int
    {
        $snapshot = ['commit' => $commit, 'proximities' => self::PROXIMITIES, 'cards' => [], 'patches' => []];
        foreach ($files as $path => $content) {
            if ('catalog.toml' === $path) {
                try {
                    $grid = Toml::decode($content, asArray: true)['proximity'] ?? [];
                    $snapshot['proximities'] = array_merge(self::PROXIMITIES, array_filter(\is_array($grid) ? $grid : [], \is_int(...)));
                } catch (\Throwable) {
                }
            } elseif (str_starts_with($path, 'cards/') && null !== $card = Card::parse($content)) {
                $snapshot['cards'][substr($path, 6, -5)] = $card;
            } elseif (str_starts_with($path, 'patches/')) {
                $snapshot['patches'][substr($path, 8, -5)] = $content;
            }
        }
        ksort($snapshot['cards']);
        $dir = \dirname($this->file);
        if (!is_dir($dir) && !mkdir($dir, 0o755, true)) {
            throw new \RuntimeException(\sprintf('Cannot create "%s".', $dir));
        }
        // whole or not at all: a page read meanwhile sees the old one
        $temporary = $this->file.'.'.bin2hex(random_bytes(4));
        file_put_contents($temporary, json_encode($snapshot, \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_UNICODE | \JSON_UNESCAPED_SLASHES));
        rename($temporary, $this->file);
        $this->snapshot = $snapshot;

        return \count($snapshot['cards']);
    }

    /** The commit kept, null when none is yet. */
    public function commit(): ?string
    {
        return $this->load()['commit'] ?? null;
    }

    /** @return array<string, array<string, mixed>> the cards by slug; none before the first pull */
    public function cards(): array
    {
        return $this->load()['cards'] ?? [];
    }

    /** @return array<string, int> */
    public function proximities(): array
    {
        return $this->load()['proximities'] ?? self::PROXIMITIES;
    }

    /** @return array<string, string> the official patches, by slug, as the reference has them */
    public function patches(): array
    {
        return $this->load()['patches'] ?? [];
    }

    /** @return array{commit: string, proximities: array<string, int>, cards: array<string, array<string, mixed>>, patches: array<string, string>}|null */
    private function load(): ?array
    {
        if (null === $this->snapshot && is_file($this->file)) {
            $this->snapshot = json_decode((string) file_get_contents($this->file), true, flags: \JSON_THROW_ON_ERROR);
        }

        return $this->snapshot;
    }
}
