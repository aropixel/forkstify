<?php

namespace App\Sync;

/** The files a catalog syncs (0040, 0070); the old learned/*.json are not among them. */
final class SyncPath
{
    private const PATTERN = '~\A(cards|learned/artists|learned/marks|learned/patches)/[a-z0-9][a-z0-9-]{0,199}\.toml\z~';

    public static function isValid(string $path): bool
    {
        return 1 === preg_match(self::PATTERN, $path);
    }
}
