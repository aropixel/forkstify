<?php

namespace App\Catalog;

use App\Entity\Account;
use App\Entity\File;
use Devium\Toml\Toml;
use Doctrine\ORM\EntityManagerInterface;

/**
 * Composes an account's catalog from the reference's cards and the files
 * it synced (0045; 0079, 1), the way the core does on a computer:
 *
 * - its `cards/` over the reference's (a card changed or made here);
 * - the links of the cards, their strength from the grid (0010);
 * - the patches it applied (`learned/patches/`), in their order (0067, 0070);
 * - its own links (`learned/artists/`), which always win (0055);
 * - the artists it added and did not exclude (0053), with their familiarity.
 *
 * A light account's files are its public repository's (0076, 1).
 *
 * The Spotify library the core also counts as added stays on the
 * computer (0030): an artist known only from it is not on the hub.
 */
class AccountCatalog
{
    private const MINE = 'mine';
    private const PATCH = 'patch';

    public function __construct(
        private readonly ReferenceCards $reference,
        private readonly EntityManagerInterface $entities,
        private readonly Fork $fork,
    ) {
    }

    public function of(Account $account, ?\DateTimeImmutable $today = null): Catalog
    {
        $files = $this->files($account);

        return self::compose($this->reference->cards(), $this->reference->proximities(), $files, $today ?? new \DateTimeImmutable());
    }

    /**
     * @param array<string, array<string, mixed>> $reference the reference's cards, by slug
     * @param array<string, int>                  $grid      the proximity of each link type
     * @param array<string, string>               $files     the account's files, by path
     */
    public static function compose(array $reference, array $grid, array $files, \DateTimeImmutable $today): Catalog
    {
        $cards = $reference;
        $made = [];
        $learned = [];
        $patches = [];
        foreach ($files as $path => $content) {
            $slug = substr((string) strrchr($path, '/'), 1, -5);
            if (str_starts_with($path, 'cards/')) {
                if (null !== $card = Card::parse($content)) {
                    $made[$slug] = isset($reference[$slug]) ? 'changed' : 'made';
                    $cards[$slug] = $card;
                }
            } elseif (str_starts_with($path, 'learned/artists/')) {
                $learned[$slug] = self::toml($content) ?? [];
            } elseif (str_starts_with($path, 'learned/patches/') && null !== $patch = self::patch($content)) {
                $patches[] = $patch + ['slug' => $slug];
            }
        }

        // the links, directed as the cards hold them: $woven[from][to]
        $woven = [];
        foreach ($cards as $from => $card) {
            foreach ($card['links'] as $link) {
                $woven[$from][$link['to']] = [
                    'strength' => $link['proximity'] ?? $grid[$link['type']] ?? 3,
                    'how' => $link['type'],
                    'why' => null === $link['note'] ? [] : [$link['note']],
                    'mine' => false,
                    'patch' => null,
                    'on' => null,
                ];
            }
        }
        // the patches applied, in their order: each link replaces what the
        // cards say of the pair, or takes it away
        usort($patches, static fn (array $x, array $y): int => [$x['order'], $x['slug']] <=> [$y['order'], $y['slug']]);
        foreach ($patches as $patch) {
            foreach ($patch['links'] as $link) {
                if (!isset($cards[$link['from']], $cards[$link['to']])) {
                    continue;
                }
                unset($woven[$link['from']][$link['to']], $woven[$link['to']][$link['from']]);
                if (!$link['removed']) {
                    $woven[$link['from']][$link['to']] = [
                        'strength' => max(1, min(5, $link['strength'] ?? $grid[$link['how'] ?? self::PATCH] ?? 3)),
                        'how' => $link['how'] ?? self::PATCH, 'why' => $link['why'], 'mine' => false, 'patch' => $patch['name'], 'on' => null,
                    ];
                }
            }
        }
        // mine, last: it always wins
        ksort($learned);
        foreach ($learned as $from => $artist) {
            $links = self::myLinks($artist);
            ksort($links);
            foreach ($links as $to => $link) {
                unset($woven[$from][$to], $woven[$to][$from]);
                if (!($link['removed'] ?? false)) {
                    $why = array_values(array_filter(\is_array($link['why'] ?? null) ? $link['why'] : [], \is_string(...)));
                    $woven[$from][$to] = [
                        'strength' => max(1, min(5, (int) ($link['strength'] ?? 0))),
                        'how' => \is_string($link['how'] ?? null) ? $link['how'] : self::MINE, 'why' => $why, 'mine' => true, 'patch' => null,
                        'on' => self::day($link['added_on'] ?? null),
                    ];
                }
            }
        }

        // the artists in my catalog: added, not excluded, with a card
        $artists = [];
        foreach ($learned as $slug => $artist) {
            if (true === ($artist['added'] ?? false) && true !== ($artist['blacklisted'] ?? false) && isset($cards[$slug])) {
                $familiarity = Familiarity::of($artist, $today);
                $card = $cards[$slug];
                $artists[$slug] = [
                    'name' => $card['name'], 'mbid' => $card['mbid'], 'tags' => $card['tags'], 'origin' => $card['origin'],
                    'begin' => $card['begin'], 'end' => $card['end'],
                    'familiarity' => $familiarity, 'of5' => Familiarity::outOf5($familiarity), 'card' => $made[$slug] ?? 'reference',
                ];
            }
        }
        uasort($artists, static fn (array $x, array $y): int => strcoll(mb_strtolower($x['name']), mb_strtolower($y['name'])));

        // the albums liked whole (0063) and the last plays, of my artists
        $albums = [];
        $played = [];
        foreach ($artists as $slug => $artist) {
            foreach (\is_array($learned[$slug]['albums'] ?? null) ? $learned[$slug]['albums'] : [] as $title => $record) {
                if (true === ($record['liked'] ?? false)) {
                    $albums[] = ['slug' => $slug, 'title' => (string) $title, 'on' => self::day($record['liked_on'] ?? null)];
                }
            }
            $last = self::day($learned[$slug]['last'] ?? null);
            if (null !== $last && (float) ($learned[$slug]['plays'] ?? 0) > 0) {
                $played[$slug] = $last;
            }
        }
        arsort($played);
        // the last liked first; those with no day (before 0100) after, as they were
        usort($albums, static fn (array $x, array $y): int => $y['on'] <=> $x['on']);

        // one link per pair, between two of my artists: the strongest of the
        // two directions, mine when either is
        $pairs = [];
        foreach ($woven as $from => $tos) {
            foreach ($tos as $to => $link) {
                if ($from === $to || !isset($artists[$from], $artists[$to])) {
                    continue;
                }
                [$a, $b] = strcmp($from, $to) < 0 ? [$from, $to] : [$to, $from];
                $held = $pairs["$a $b"] ?? null;
                if (null === $held || $link['mine'] > $held['mine'] || ($link['mine'] === $held['mine'] && $link['strength'] > $held['strength'])) {
                    $pairs["$a $b"] = ['a' => $a, 'b' => $b] + $link;
                }
            }
        }
        ksort($pairs);

        return new Catalog($artists, array_values($pairs), $albums, $played);
    }

    /**
     * The cards the account changed or made, as their files hold them,
     * for those the reference lacks (0075, 3).
     *
     * @return array<string, array<string, mixed>> by slug
     */
    public function cardsTheReferenceLacks(Account $account): array
    {
        $reference = $this->reference->cards();
        $cards = [];
        foreach ($this->files($account) as $path => $content) {
            $slug = substr($path, 6, -5);
            if (str_starts_with($path, 'cards/') && !isset($reference[$slug]) && null !== $data = self::toml($content)) {
                $cards[$slug] = $data;
            }
        }

        return $cards;
    }

    /** @return array<string, string> the account's catalog files, by path: synced, or read from its repository (0076, 1) */
    private function files(Account $account): array
    {
        if (null !== $account->getFork()) {
            return $this->fork->files($account);
        }
        $rows = $this->entities->createQueryBuilder()
            ->select('f.path', 'f.content')
            ->from(File::class, 'f')
            ->where('f.account = :account')
            ->andWhere('f.deleted = false')
            ->andWhere("f.path LIKE 'cards/%' OR f.path LIKE 'learned/artists/%' OR f.path LIKE 'learned/patches/%'")
            ->setParameter('account', $account->getId(), 'uuid')
            ->getQuery()->getArrayResult();

        return array_column($rows, 'content', 'path');
    }

    /**
     * An artist's links of mine; the connections of before 0055 are links
     * — their proximity the strength — unless a link is already there.
     *
     * @param array<string, mixed> $artist
     *
     * @return array<string, array<string, mixed>>
     */
    private static function myLinks(array $artist): array
    {
        $links = array_filter(\is_array($artist['links'] ?? null) ? $artist['links'] : [], \is_array(...));
        foreach (\is_array($artist['connections'] ?? null) ? $artist['connections'] : [] as $to => $proximity) {
            $links[$to] ??= ['strength' => max(1, min(5, (int) $proximity))];
        }

        return $links;
    }

    /**
     * An applied patch (0069, 0070): its name, its order, its links that
     * hold together — both ends among its artists, a strength 1–5 unless
     * removed, never `audience`.
     *
     * @return array{name: string, order: int, links: list<array{from: string, to: string, strength: ?int, how: ?string, why: list<string>, removed: bool}>}|null
     */
    private static function patch(string $text): ?array
    {
        $data = self::toml($text);
        if (null === $data || 1 !== ($data['format'] ?? null) || !\is_string($data['name'] ?? null) || !\is_array($data['artists'] ?? null)) {
            return null;
        }
        $links = [];
        foreach (\is_array($data['links'] ?? null) ? $data['links'] : [] as $link) {
            $from = $link['from'] ?? null;
            $to = $link['to'] ?? null;
            $strength = \is_int($link['strength'] ?? null) ? $link['strength'] : null;
            $removed = true === ($link['removed'] ?? false);
            $how = \is_string($link['how'] ?? null) ? $link['how'] : null;
            if (\is_string($from) && \is_string($to) && $from !== $to && isset($data['artists'][$from], $data['artists'][$to])
                && ($removed || (null !== $strength && $strength >= 1 && $strength <= 5)) && 'audience' !== $how) {
                $why = array_values(array_filter(\is_array($link['why'] ?? null) ? $link['why'] : [], \is_string(...)));
                $links[] = ['from' => $from, 'to' => $to, 'strength' => $strength, 'how' => $how, 'why' => $why, 'removed' => $removed];
            }
        }

        return ['name' => $data['name'], 'order' => \is_int($data['applied']['order'] ?? null) ? $data['applied']['order'] : 0, 'links' => $links];
    }

    /** A day as the core writes it, `YYYY-MM-DD`; anything else is none. */
    private static function day(mixed $value): ?string
    {
        return \is_string($value) && 1 === preg_match('~\A\d{4}-\d{2}-\d{2}\z~', $value) ? $value : null;
    }

    /** @return array<string, mixed>|null */
    private static function toml(string $text): ?array
    {
        try {
            $data = Toml::decode($text, asArray: true);
        } catch (\Throwable) {
            return null;
        }

        return \is_array($data) ? $data : null;
    }
}
