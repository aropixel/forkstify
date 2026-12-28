<?php

namespace App\Twig;

use Twig\Attribute\AsTwigFilter;

/** What stands in for a picture: one of six gradients (`.tint-1` to `.tint-6`), the same for a name as in the app (`placeholder.ts`). */
final class Tint
{
    #[AsTwigFilter('tint')]
    public function tint(string $name): int
    {
        $h = 0;
        foreach (mb_str_split($name) as $c) {
            $h = ($h * 31 + mb_ord($c)) & 0xFFFFFFFF;
        }

        return $h % 6 + 1;
    }

    /** The first letter or digit of a name. */
    #[AsTwigFilter('initial')]
    public function initial(string $name): string
    {
        return 1 === preg_match('~[\p{L}\p{N}]~u', $name, $m) ? mb_strtoupper($m[0]) : '?';
    }
}
