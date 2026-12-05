<?php

namespace App\Tests\Discography;

/** Discography texts for the tests. */
final class Files
{
    public const ARTIST = '03a82b66-d021-4754-aca2-399d51ee6199';
    public const PROJECT = 'fd5dde86-0e6e-4b98-a9df-477dfc544809';

    public static function release(string $mbid, string $title = 'Arno', string $date = '1986'): string
    {
        return <<<TOML

            [[release]]
            mbid = "$mbid"
            title = "$title"
            type = "album"
            date = "$date"
            tracks = [
              { n = 1, title = "Forget the Cold Sweat", mbid = "8b749dbe-662e-4cce-830a-5628fbd235f5" },
              { n = 2, disc = 1, title = "Mother", mbid = "9b749dbe-662e-4cce-830a-5628fbd235f5" },
            ]

            TOML;
    }

    /** @param list<string> $artists */
    public static function file(array $artists, string ...$releases): string
    {
        $list = implode(', ', array_map(static fn (string $a): string => '"'.$a.'"', $artists));

        return "format = 1\nartists = [$list]\n".implode('', $releases);
    }

    public static function one(): string
    {
        return self::file([self::ARTIST], self::release('f12faeb2-4971-357e-bf29-70b1ca374caf'));
    }

    /** One release more than one(). */
    public static function two(): string
    {
        return self::file([self::ARTIST], self::release('f12faeb2-4971-357e-bf29-70b1ca374caf'), self::release('a12faeb2-4971-357e-bf29-70b1ca374caf', 'Charlatan', '1988'));
    }

    /** one() with its release renamed. */
    public static function renamed(): string
    {
        return self::file([self::ARTIST], self::release('f12faeb2-4971-357e-bf29-70b1ca374caf', 'Arno (remastered)'));
    }
}
