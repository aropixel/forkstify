<?php

namespace App\Account;

use Symfony\Component\String\Slugger\AsciiSlugger;

/**
 * The handle that makes a profile's address, `/@handle` (0079, 4): small
 * letters, digits and hyphens, unique, a few words kept back. Proposed
 * from the name shown, which stays free.
 */
final class Handle
{
    public const MIN = 3;
    public const MAX = 30;
    private const PATTERN = '/^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$/';

    /** Words nobody takes: the hub's own pages, and names that would pass for it. */
    private const RESERVED = [
        'about', 'abuse', 'account', 'admin', 'api', 'app', 'assets', 'catalog', 'contact', 'dashboard', 'download',
        'explore', 'forkstify', 'help', 'hub', 'language', 'login', 'logout', 'mail', 'me', 'null', 'oauth', 'official',
        'patches', 'privacy', 'profile', 'reference', 'register', 'root', 'security', 'settings', 'sign-in', 'sign-out',
        'sign-up', 'signal', 'staff', 'static', 'support', 'system', 'terms', 'undefined', 'www',
    ];

    /** What is wrong with a handle, in a sentence; null when it is fine (taken aside). */
    public static function problem(string $handle): ?string
    {
        $length = \strlen($handle);
        if ($length < self::MIN || $length > self::MAX) {
            return 'A handle has 3 to 30 characters.';
        }
        if (1 !== preg_match(self::PATTERN, $handle) || str_contains($handle, '--')) {
            return 'A handle uses small letters, digits and single hyphens, neither first nor last.';
        }
        if (\in_array($handle, self::RESERVED, true)) {
            return 'This handle is kept back. Choose another.';
        }

        return null;
    }

    /**
     * A free handle from a name: "Joël G." → "joel-g", then "joel-g-2"… when
     * taken.
     *
     * @param callable(string): bool $taken
     */
    public static function propose(string $name, callable $taken): string
    {
        $base = trim(substr((string) preg_replace('/-+/', '-', (new AsciiSlugger())->slug($name)->lower()->toString()), 0, self::MAX - 3), '-');
        if (\strlen($base) < self::MIN || null !== self::problem($base)) {
            $base = 'listener';
        }
        for ($n = 1, $handle = $base; $taken($handle); $handle = $base.'-'.++$n) {
        }

        return $handle;
    }
}
