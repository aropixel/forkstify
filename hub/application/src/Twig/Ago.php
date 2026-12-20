<?php

namespace App\Twig;

use Symfony\Contracts\Translation\TranslatorInterface;
use Twig\Attribute\AsTwigFilter;

/** "20 minutes ago", in the page's language. */
final class Ago
{
    public function __construct(private readonly TranslatorInterface $translator)
    {
    }

    #[AsTwigFilter('ago')]
    public function ago(\DateTimeInterface $when, ?\DateTimeInterface $now = null): string
    {
        $seconds = max(0, ($now ?? new \DateTimeImmutable())->getTimestamp() - $when->getTimestamp());
        [$key, $count] = match (true) {
            $seconds < 60 => ['just now', 0],
            $seconds < 3600 => ['one minute ago|%count% minutes ago', intdiv($seconds, 60)],
            $seconds < 86400 => ['one hour ago|%count% hours ago', intdiv($seconds, 3600)],
            $seconds < 86400 * 60 => ['one day ago|%count% days ago', intdiv($seconds, 86400)],
            default => ['one month ago|%count% months ago', intdiv($seconds, 86400 * 30)],
        };

        return $this->translator->trans($key, ['%count%' => $count]);
    }
}
