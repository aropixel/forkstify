<?php

namespace App\Controller;

use App\Entity\Account;
use App\Mail\Mails;
use App\Repository\AccountRepository;
use App\Security\PasswordRule;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\PasswordHasher\Hasher\UserPasswordHasherInterface;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Validator\Validator\ValidatorInterface;
use SymfonyCasts\Bundle\ResetPassword\Exception\ResetPasswordExceptionInterface;
use SymfonyCasts\Bundle\ResetPassword\Exception\TooManyPasswordRequestsException;
use SymfonyCasts\Bundle\ResetPassword\ResetPasswordHelperInterface;

/** A forgotten password: an email with a link, then a new password. */
final class PasswordController extends AbstractController
{
    private const SESSION_TOKEN = 'reset_password_token';

    public function __construct(private readonly ResetPasswordHelperInterface $resets)
    {
    }

    #[Route('/forgot-password', name: 'forgot_password', methods: ['GET', 'POST'])]
    public function ask(Request $request, AccountRepository $accounts, Mails $mails): Response
    {
        if (!$request->isMethod('POST')) {
            return $this->render('pages/forgot_password.html.twig', ['error' => null]);
        }
        if (!$this->isCsrfTokenValid('forgot_password', (string) $request->request->get('_csrf_token'))) {
            return $this->render('pages/forgot_password.html.twig', ['error' => 'The form expired. Try again.'], new Response(status: 422));
        }

        $email = mb_strtolower(trim((string) $request->request->get('email', '')));
        $account = $accounts->findOneBy(['email' => $email]);
        if (null !== $account) {
            try {
                $mails->resetPassword($account, $this->resets->generateResetToken($account));
            } catch (TooManyPasswordRequestsException) {
                // an email left less than an hour ago: the same answer, so as not to tell
            }
        }

        // whether an account uses the address or not, the same answer
        return $this->render('pages/message.html.twig', [
            'title' => 'Check your email',
            'message' => 'If an account uses this address, an email with a link to choose a new password is on its way. The link works for 30 minutes.',
        ]);
    }

    #[Route('/reset-password/{token}', name: 'reset_password', methods: ['GET', 'POST'])]
    public function reset(
        Request $request,
        UserPasswordHasherInterface $hasher,
        ValidatorInterface $validator,
        EntityManagerInterface $entities,
        ?string $token = null,
    ): Response {
        if (null !== $token) {
            // keep the token out of the address bar and of any Referer
            $request->getSession()->set(self::SESSION_TOKEN, $token);

            return $this->redirectToRoute('reset_password');
        }
        $token = $request->getSession()->get(self::SESSION_TOKEN);

        try {
            $account = null === $token ? null : $this->resets->validateTokenAndFetchUser($token);
        } catch (ResetPasswordExceptionInterface) {
            $account = null;
        }
        if (!$account instanceof Account) {
            return $this->render('pages/message.html.twig', [
                'title' => 'This link does not work',
                'message' => 'It expired, or it was already used. Ask for another one.',
                'link' => ['label' => 'Forgot your password?', 'route' => 'forgot_password'],
            ], new Response(status: 400));
        }

        $errors = [];
        if ($request->isMethod('POST')) {
            $password = (string) $request->request->get('password', '');
            if (!$this->isCsrfTokenValid('reset_password', (string) $request->request->get('_csrf_token'))) {
                $errors[] = 'The form expired. Try again.';
            } else {
                foreach ($validator->validate($password, PasswordRule::constraints()) as $violation) {
                    $errors[] = (string) $violation->getMessage();
                }
            }
            if ([] === $errors) {
                $this->resets->removeResetRequest($token);
                $request->getSession()->remove(self::SESSION_TOKEN);
                $account->setPassword($hasher->hashPassword($account, $password));
                // the link reached this address: it is the account's
                $account->verifyEmail(new \DateTimeImmutable());
                $entities->flush();
                $this->addFlash('notice', 'Your password is changed. Sign in with it.');

                return $this->redirectToRoute('sign_in');
            }
        }

        return $this->render('pages/reset_password.html.twig', ['errors' => $errors], new Response(status: [] === $errors ? 200 : 422));
    }
}
