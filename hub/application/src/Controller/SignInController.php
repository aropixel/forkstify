<?php

namespace App\Controller;

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Authentication\AuthenticationUtils;

final class SignInController extends AbstractController
{
    /** The form posts back here; the firewall's form_login handles it. */
    #[Route('/sign-in', name: 'sign_in', methods: ['GET', 'POST'])]
    public function signIn(AuthenticationUtils $authentication): Response
    {
        return $this->render('pages/sign_in.html.twig', [
            'email' => $authentication->getLastUsername(),
            'error' => $authentication->getLastAuthenticationError(),
        ]);
    }

    #[Route('/sign-out', name: 'sign_out', methods: ['GET'])]
    public function signOut(): never
    {
        throw new \LogicException('The firewall handles signing out.');
    }
}
