<?php

namespace App\Controller;

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

final class PagesController extends AbstractController
{
    #[Route('/', name: 'home', methods: ['GET'])]
    public function home(): Response
    {
        return $this->render('pages/home.html.twig');
    }

    #[Route('/terms', name: 'terms', methods: ['GET'])]
    public function terms(): Response
    {
        return $this->render('pages/terms.html.twig');
    }

    #[Route('/privacy', name: 'privacy', methods: ['GET'])]
    public function privacy(
        #[Autowire('%env(HUB_OPERATOR)%')] string $operator,
        #[Autowire('%env(HUB_CONTACT)%')] string $contact,
    ): Response {
        return $this->render('pages/privacy.html.twig', ['operator' => $operator, 'contact' => $contact]);
    }
}
