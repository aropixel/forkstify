<?php

namespace App\Controller;

use App\Entity\Account;
use App\Repository\AccountRepository;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Bundle\SecurityBundle\Security;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\PasswordHasher\Hasher\UserPasswordHasherInterface;
use Symfony\Component\RateLimiter\RateLimiterFactoryInterface;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Validator\Constraints as Assert;
use Symfony\Component\Validator\Validator\ValidatorInterface;

final class SignUpController extends AbstractController
{
    #[Route('/sign-up', name: 'sign_up', methods: ['GET', 'POST'])]
    public function __invoke(
        Request $request,
        AccountRepository $accounts,
        EntityManagerInterface $entities,
        UserPasswordHasherInterface $hasher,
        ValidatorInterface $validator,
        Security $security,
        #[Autowire(service: 'limiter.sign_up')] RateLimiterFactoryInterface $limiter,
    ): Response {
        $email = trim((string) $request->request->get('email', ''));
        $errors = [];

        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('sign_up', (string) $request->request->get('_csrf_token'))) {
                $errors[] = 'The form expired. Try again.';
            } elseif (!$limiter->create($request->getClientIp() ?? '')->consume()->isAccepted()) {
                $errors[] = 'Too many accounts from here. Try again later.';
            } else {
                $password = (string) $request->request->get('password', '');
                $violations = $validator->validate(['email' => $email, 'password' => $password], new Assert\Collection([
                    'email' => [new Assert\NotBlank(message: 'Give an email address.'), new Assert\Email(message: 'This is not an email address.'), new Assert\Length(max: 180)],
                    'password' => [new Assert\Length(min: 10, max: 4096, minMessage: 'The password needs 10 characters at least.'), new Assert\NotCompromisedPassword(message: 'This password appeared in a data breach. Choose another.', skipOnError: true)],
                ]));
                foreach ($violations as $violation) {
                    $errors[] = (string) $violation->getMessage();
                }
                if (!$request->request->getBoolean('cc0')) {
                    $errors[] = 'Accept that the discographies you send are shared.';
                }
                if ([] === $errors && null !== $accounts->findOneBy(['email' => mb_strtolower($email)])) {
                    $errors[] = 'An account already uses this address. Sign in instead.';
                }
                if ([] === $errors) {
                    $account = new Account($email);
                    $account->setPassword($hasher->hashPassword($account, $password));
                    $entities->persist($account);
                    $entities->flush();
                    // form_login's success handler sends back to the page that asked
                    // for a sign-in: the app's authorize request
                    return $security->login($account, 'form_login', 'main')
                        ?? $this->redirectToRoute('account');
                }
            }
        }

        return $this->render('pages/sign_up.html.twig', ['email' => $email, 'errors' => $errors], new Response(status: [] === $errors ? 200 : 422));
    }
}
