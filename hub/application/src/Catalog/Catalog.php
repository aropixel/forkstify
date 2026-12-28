<?php

namespace App\Catalog;

/**
 * An account's catalog as its profile shows it (0079, 1): the artists in
 * it — added, not excluded (0053) — their familiarity, and the links
 * between them, the reference's with the patches applied and mine laid
 * over, as the core weaves them (0055, 0067).
 */
final class Catalog
{
    /**
     * @param array<string, array{name: string, mbid: ?string, tags: list<string>, origin: ?string, begin: ?string, end: ?string,
     *                            familiarity: float, of5: int, card: string}> $artists
     *                                                                         by slug, sorted by name; `card`: reference, changed (by me) or made (here)
     * @param list<array{a: string, b: string, strength: int, how: string, why: list<string>, mine: bool, patch: ?string, on: ?string}> $links
     *                                                                                                                       one per pair, a < b; `on`: the day I tied it (0100)
     */
    public function __construct(
        public readonly array $artists,
        public readonly array $links,
        /** @var list<array{slug: string, title: string, on: ?string}> the albums given a heart (0063), the last liked first (0100), those with no day after, by artist then title */
        public readonly array $albums = [],
        /** @var array<string, string> the day each artist was last played, the latest first */
        public readonly array $played = [],
    ) {
    }

    public function has(string $slug): bool
    {
        return isset($this->artists[$slug]);
    }

    /** @return array{artists: int, links: int, mine: int} */
    public function counts(): array
    {
        return [
            'artists' => \count($this->artists),
            'links' => \count($this->links),
            'mine' => \count(array_filter($this->links, static fn (array $l): bool => $l['mine'])),
        ];
    }

    /**
     * The genre tags, by number of artists — countries and decades are
     * context, not taste (the core's `genre_tags`).
     *
     * @return array<string, int>
     */
    public function tags(): array
    {
        $counts = [];
        foreach ($this->artists as $artist) {
            foreach (array_unique($artist['tags']) as $tag) {
                if (1 !== preg_match('~\A(?:\d+s|[a-z]{2})\z~i', $tag)) {
                    $counts[$tag] = ($counts[$tag] ?? 0) + 1;
                }
            }
        }
        uksort($counts, static fn (string $x, string $y): int => [$counts[$y], $x] <=> [$counts[$x], $y]);

        return $counts;
    }

    /** @return list<array{a: string, b: string, strength: int, how: string, why: list<string>, mine: bool, patch: ?string, on: ?string}> an artist's links, the strongest first */
    public function linksOf(string $slug): array
    {
        $links = array_values(array_filter($this->links, static fn (array $l): bool => $l['a'] === $slug || $l['b'] === $slug));
        usort($links, static fn (array $x, array $y): int => $y['strength'] <=> $x['strength']);

        return $links;
    }
}
