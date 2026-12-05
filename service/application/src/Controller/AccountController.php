<?php

namespace App\Controller;

use App\Account\AccountDeletion;
use App\Account\AccountExport;
use App\Entity\Account;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Bundle\SecurityBundle\Security;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\PasswordHasher\Hasher\UserPasswordHasherInterface;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Attribute\CurrentUser;

/** The account's own page: its data to take, the account to delete (0043). */
final class AccountController extends AbstractController
{
    #[Route('/account', name: 'account', methods: ['GET'])]
    public function show(): Response
    {
        return $this->render('pages/account.html.twig');
    }

    #[Route('/account/export', name: 'account_export', methods: ['GET'])]
    public function export(#[CurrentUser] Account $account, AccountExport $export): Response
    {
        return $export->response($account);
    }

    #[Route('/account/delete', name: 'account_delete', methods: ['GET', 'POST'])]
    public function delete(
        Request $request,
        #[CurrentUser] Account $account,
        UserPasswordHasherInterface $hasher,
        AccountDeletion $deletion,
        Security $security,
    ): Response {
        $error = null;
        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('account_delete', (string) $request->request->get('_csrf_token'))) {
                $error = 'The form expired. Try again.';
            } elseif (!$hasher->isPasswordValid($account, (string) $request->request->get('password', ''))) {
                $error = 'This is not your password.';
            } else {
                $security->logout(false);
                $deletion->delete($account);

                return $this->render('pages/message.html.twig', [
                    'title' => 'Account deleted',
                    'message' => 'Your catalog, your listening, its history and your computers are gone from the service. The backups follow within 30 days. Your computers keep their own copy.',
                ]);
            }
        }

        return $this->render('pages/account_delete.html.twig', ['error' => $error], new Response(status: null === $error ? 200 : 422));
    }
}
