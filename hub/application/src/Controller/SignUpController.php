<?php

namespace App\Controller;

use App\Account\Handle;
use App\Entity\Account;
use App\Mail\Mails;
use App\Repository\AccountRepository;
use App\Security\PasswordRule;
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
        Mails $mails,
        #[Autowire(service: 'limiter.sign_up')] RateLimiterFactoryInterface $limiter,
    ): Response {
        $form = [
            'name' => trim((string) $request->request->get('name', '')),
            'handle' => mb_strtolower(trim((string) $request->request->get('handle', ''))),
            'email' => trim((string) $request->request->get('email', '')),
            'public' => $request->request->getBoolean('public'),
        ];
        $errors = [];

        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('sign_up', (string) $request->request->get('_csrf_token'))) {
                $errors[] = 'The form expired. Try again.';
            } elseif (!$limiter->create($request->getClientIp() ?? '')->consume()->isAccepted()) {
                $errors[] = 'Too many accounts from here. Try again later.';
            } else {
                $password = (string) $request->request->get('password', '');
                $violations = $validator->validate(['name' => $form['name'], 'email' => $form['email'], 'password' => $password], new Assert\Collection([
                    'name' => [new Assert\NotBlank(message: 'Give the name to show.'), new Assert\Length(max: 60, maxMessage: 'A name has 60 characters at most.')],
                    'email' => [new Assert\NotBlank(message: 'Give an email address.'), new Assert\Email(message: 'This is not an email address.'), new Assert\Length(max: 180)],
                    'password' => PasswordRule::constraints(),
                ]));
                foreach ($violations as $violation) {
                    $errors[] = (string) $violation->getMessage();
                }
                // no handle typed (no script to propose one): made from the name
                if ('' === $form['handle'] && '' !== $form['name']) {
                    $form['handle'] = Handle::propose($form['name'], static fn (string $h): bool => null !== $accounts->findOneBy(['handle' => $h]));
                }
                if (null !== $problem = Handle::problem($form['handle'])) {
                    $errors[] = $problem;
                } elseif (null !== $accounts->findOneBy(['handle' => $form['handle']])) {
                    $errors[] = 'This handle is taken. Choose another.';
                }
                if ([] === $errors && null !== $accounts->findOneBy(['email' => mb_strtolower($form['email'])])) {
                    $errors[] = 'An account already uses this address. Sign in instead.';
                }
                if ([] === $errors) {
                    $account = new Account($form['email'], $form['handle'], $form['name'], $form['public']);
                    $account->setPassword($hasher->hashPassword($account, $password));
                    $entities->persist($account);
                    $entities->flush();
                    $mails->checkAddress($account);
                    // form_login's success handler sends back to the page that asked
                    // for a sign-in: the app's authorize request
                    return $security->login($account, 'form_login', 'main')
                        ?? $this->redirectToRoute('account');
                }
            }
        }

        return $this->render('pages/sign_up.html.twig', ['form' => $form, 'errors' => $errors], new Response(status: [] === $errors ? 200 : 422));
    }
}
