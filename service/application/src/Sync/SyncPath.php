<?php

namespace App\Sync;

/** The files a catalog syncs (0040); the old learned/*.json are not among them. */
final class SyncPath
{
    private const PATTERN = '~\A(cards|learned/artists|learned/marks)/[a-z0-9][a-z0-9-]{0,199}\.toml\z~';

    public static function isValid(string $path): bool
    {
        return 1 === preg_match(self::PATTERN, $path);
    }
}
