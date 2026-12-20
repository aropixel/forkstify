<?php

namespace App\Catalog;

/**
 * How familiar an artist is, from its learned file (0001, 0014) — the
 * core's `Learned::familiarity01`, in PHP (0079, 1), tested on the same
 * cases (tests/fixtures/familiarity.json). The plays decay with a
 * six-month half-life and saturate: half familiar at five plays. The
 * Spotify library, the core's other source, stays on the machine (0030):
 * the hub knows the plays only. The tuning is the default one.
 */
final class Familiarity
{
    public const PLAYS_REFERENCE = 5.0;
    public const HALF_LIFE_DAYS = 182.5;

    /** @param array<string, mixed> $learned an artist's learned file, decoded */
    public static function of(array $learned, \DateTimeImmutable $today): float
    {
        $plays = (float) ($learned['plays'] ?? 0.0);
        $last = \is_string($learned['last'] ?? null) ? self::day($learned['last']) : null;
        if (null !== $last) {
            $days = max(0, self::days($today) - $last);
            $plays *= 0.5 ** ($days / self::HALF_LIFE_DAYS);
        }

        return max(0.0, min(1.0, 1.0 - 0.5 ** ($plays / self::PLAYS_REFERENCE)));
    }

    /** On the app's scale of five, as its catalog shows it. */
    public static function outOf5(float $familiarity): int
    {
        return (int) round($familiarity * 5.0);
    }

    /** "2026-12-20" as a day count, null when it is not a date. */
    private static function day(string $iso): ?int
    {
        if (1 !== preg_match('~\A(\d{1,4})-(\d{1,2})-(\d{1,2})\z~', $iso, $m) || !checkdate((int) $m[2], (int) $m[3], (int) $m[1])) {
            return null;
        }

        return self::days(new \DateTimeImmutable(\sprintf('%04d-%02d-%02d', $m[1], $m[2], $m[3]), new \DateTimeZone('UTC')));
    }

    private static function days(\DateTimeImmutable $date): int
    {
        return intdiv((int) $date->setTimezone(new \DateTimeZone('UTC'))->setTime(0, 0)->format('U'), 86400);
    }
}
