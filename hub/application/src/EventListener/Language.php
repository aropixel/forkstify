<?php

namespace App\EventListener;

use Symfony\Component\EventDispatcher\Attribute\AsEventListener;
use Symfony\Component\HttpKernel\Event\RequestEvent;
use Symfony\Component\HttpKernel\KernelEvents;

/**
 * Which language a page speaks (0079, 5): the one the visitor chose, kept
 * in a cookie, else the browser's — one address per page in both, so a
 * profile's or a patch's address stays the same for everyone.
 */
final class Language
{
    public const COOKIE = 'lang';
    public const LOCALES = ['en', 'fr'];

    #[AsEventListener(event: KernelEvents::REQUEST, priority: 20)]
    public function __invoke(RequestEvent $event): void
    {
        $request = $event->getRequest();
        $chosen = $request->cookies->get(self::COOKIE);
        $request->setLocale(\in_array($chosen, self::LOCALES, true) ? $chosen : ($request->getPreferredLanguage(self::LOCALES) ?? 'en'));
    }
}
