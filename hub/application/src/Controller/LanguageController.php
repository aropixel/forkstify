<?php

namespace App\Controller;

use App\EventListener\Language;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Cookie;
use Symfony\Component\HttpFoundation\RedirectResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\Routing\Attribute\Route;

final class LanguageController extends AbstractController
{
    /** FR | EN in the header: the choice kept a year, back to the same page. */
    #[Route('/language/{code}', name: 'language', requirements: ['code' => 'en|fr'], methods: ['GET'])]
    public function choose(string $code, Request $request): RedirectResponse
    {
        // only a page of this hub: a path, never another site
        $back = $request->query->getString('back', '/');
        if (!str_starts_with($back, '/') || str_starts_with($back, '//') || str_contains($back, '\\')) {
            $back = '/';
        }
        $response = new RedirectResponse($back);
        $response->headers->setCookie(Cookie::create(Language::COOKIE, $code, new \DateTimeImmutable('+1 year'), sameSite: Cookie::SAMESITE_LAX));

        return $response;
    }
}
