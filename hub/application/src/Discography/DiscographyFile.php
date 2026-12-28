<?php

namespace App\Discography;

use Devium\Toml\Toml;

/**
 * A discography file as 0027, 0028 and 0029 shape it, checked on arrival
 * (0044, 1): what a release must hold, and nothing else.
 */
final class DiscographyFile
{
    public const MAX_BYTES = 1048576;
    public const SLUG = '~\A[a-z0-9][a-z0-9-]{0,199}\z~';

    private const MBID = '~\A[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\z~';
    private const DATE = '~\A(\d{4}(-\d{2}(-\d{2})?)?)?\z~';
    private const SPOTIFY = '~\A[0-9A-Za-z]{22}\z~';
    private const TYPES = ['album', 'ep', 'single'];

    /**
     * @param list<string>                       $artists
     * @param array<string, array<string, mixed>> $releases by release group MBID, each in a canonical form
     */
    private function __construct(public readonly array $artists, public readonly array $releases)
    {
    }

    public static function read(string $content): self
    {
        if (\strlen($content) > self::MAX_BYTES) {
            throw new InvalidDiscography(\sprintf('A discography is %d bytes at most.', self::MAX_BYTES));
        }
        if (!mb_check_encoding($content, 'UTF-8')) {
            throw new InvalidDiscography('A discography is UTF-8 text.');
        }
        try {
            $data = Toml::decode($content, asArray: true);
        } catch (\Throwable $error) {
            throw new InvalidDiscography('This is not TOML: '.$error->getMessage());
        }

        self::only($data, ['format', 'artists', 'release'], 'the file');
        if (1 !== ($data['format'] ?? null)) {
            throw new InvalidDiscography('"format" must be 1.');
        }

        $artists = $data['artists'] ?? [];
        if (!\is_array($artists) || !array_is_list($artists)) {
            throw new InvalidDiscography('"artists" must be a list of MBIDs.');
        }
        foreach ($artists as $artist) {
            self::mbid($artist, 'artists');
        }

        $list = $data['release'] ?? [];
        if (!\is_array($list) || !array_is_list($list)) {
            throw new InvalidDiscography('"release" must be a list of tables.');
        }
        $releases = [];
        foreach ($list as $i => $release) {
            $where = \sprintf('release %d', $i + 1);
            if (!\is_array($release)) {
                throw new InvalidDiscography($where.' is not a table.');
            }
            self::only($release, ['mbid', 'title', 'type', 'date', 'by_hand', 'spotify', 'tracks'], $where);
            $mbid = self::mbid($release['mbid'] ?? null, $where.' mbid');
            if (isset($releases[$mbid])) {
                throw new InvalidDiscography(\sprintf('%s is listed twice.', $mbid));
            }
            self::text($release['title'] ?? null, $where.' title');
            if (!\in_array($release['type'] ?? null, self::TYPES, true)) {
                throw new InvalidDiscography($where.' type must be album, ep or single.');
            }
            if (!\is_string($release['date'] ?? '') || 1 !== preg_match(self::DATE, $release['date'] ?? '')) {
                throw new InvalidDiscography($where.' date must be YYYY, YYYY-MM or YYYY-MM-DD.');
            }
            if (isset($release['spotify']) && (!\is_string($release['spotify']) || 1 !== preg_match(self::SPOTIFY, $release['spotify']))) {
                throw new InvalidDiscography($where.' spotify must be a Spotify album id.');
            }
            if (isset($release['by_hand']) && !\is_bool($release['by_hand'])) {
                throw new InvalidDiscography($where.' by_hand must be true or false.');
            }
            $tracks = $release['tracks'] ?? [];
            if (!\is_array($tracks) || !array_is_list($tracks)) {
                throw new InvalidDiscography($where.' tracks must be a list.');
            }
            foreach ($tracks as $j => $track) {
                $at = \sprintf('%s track %d', $where, $j + 1);
                if (!\is_array($track)) {
                    throw new InvalidDiscography($at.' is not a table.');
                }
                self::only($track, ['n', 'disc', 'title', 'mbid'], $at);
                foreach (['n', 'disc'] as $number) {
                    if (($number === 'n' || isset($track[$number])) && (!\is_int($track[$number] ?? null) || $track[$number] < 1)) {
                        throw new InvalidDiscography(\sprintf('%s %s must be a number from 1.', $at, $number));
                    }
                }
                self::text($track['title'] ?? null, $at.' title');
                self::mbid($track['mbid'] ?? null, $at.' mbid');
            }

            ksort($release);
            $release['date'] ??= '';
            $releases[$mbid] = $release;
        }

        return new self($artists, $releases);
    }

    /**
     * 0044, 2: every release of $this still there and unchanged, every
     * artist still listed; the rest only added.
     */
    public function isKeptWhole(self $next): bool
    {
        foreach ($this->releases as $mbid => $release) {
            if (($next->releases[$mbid] ?? null) != $release) {
                return false;
            }
        }

        return [] === array_diff($this->artists, $next->artists);
    }

    /** @param array<mixed> $table @param list<string> $allowed */
    private static function only(array $table, array $allowed, string $where): void
    {
        $unknown = array_diff(array_keys($table), $allowed);
        if ([] !== $unknown) {
            throw new InvalidDiscography(\sprintf('%s has a field the format does not: %s.', ucfirst($where), implode(', ', $unknown)));
        }
    }

    private static function mbid(mixed $value, string $where): string
    {
        if (!\is_string($value) || 1 !== preg_match(self::MBID, $value)) {
            throw new InvalidDiscography($where.' must be an MBID.');
        }

        return $value;
    }

    private static function text(mixed $value, string $where): void
    {
        if (!\is_string($value) || '' === trim($value) || mb_strlen($value) > 1000) {
            throw new InvalidDiscography($where.' must be a text of 1 to 1000 characters.');
        }
    }
}
