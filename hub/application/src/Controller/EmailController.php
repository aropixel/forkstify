<?php

namespace App\Controller;

use App\Entity\Account;
use App\Mail\Mails;
use App\Repository\AccountRepository;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\DependencyInjection\Attribute\Autowire;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\RateLimiter\RateLimiterFactoryInterface;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Attribute\CurrentUser;
use Symfony\Component\Uid\Uuid;
use SymfonyCasts\Bundle\VerifyEmail\Exception\VerifyEmailExceptionInterface;
use SymfonyCasts\Bundle\VerifyEmail\VerifyEmailHelperInterface;

final class EmailController extends AbstractController
{
    /** The link of the email: a signature, no table (0042). */
    #[Route('/verify-email', name: 'verify_email', methods: ['GET'])]
    public function verify(Request $request, AccountRepository $accounts, VerifyEmailHelperInterface $helper, EntityManagerInterface $entities): Response
    {
        $id = (string) $request->query->get('id', '');
        $account = Uuid::isValid($id) ? $accounts->find(Uuid::fromString($id)) : null;

        try {
            if (null === $account) {
                throw new \InvalidArgumentException();
            }
            $helper->validateEmailConfirmationFromRequest($request, $id, $account->getEmail());
        } catch (VerifyEmailExceptionInterface|\InvalidArgumentException) {
            return $this->render('pages/message.html.twig', [
                'title' => 'This link does not work',
                'message' => 'It expired, or it was already used, or it was cut in two. Sign in and ask for another one from your account page.',
            ], new Response(status: 400));
        }

        $account->verifyEmail(new \DateTimeImmutable());
        $entities->flush();

        return $this->render('pages/message.html.twig', ['title' => 'Address confirmed', 'message' => 'Thank you. You can go back to forkstify.']);
    }

    #[Route('/account/check-address', name: 'check_address', methods: ['POST'])]
    public function sendAgain(
        Request $request,
        #[CurrentUser] Account $account,
        Mails $mails,
        #[Autowire(service: 'limiter.email')] RateLimiterFactoryInterface $limiter,
    ): Response {
        if (!$this->isCsrfTokenValid('check_address', (string) $request->request->get('_csrf_token'))) {
            $this->addFlash('error', 'The form expired. Try again.');
        } elseif (null !== $account->getEmailVerifiedAt()) {
            $this->addFlash('notice', 'Your address is already confirmed.');
        } elseif (!$limiter->create($account->getId()->toRfc4122())->consume()->isAccepted()) {
            $this->addFlash('error', 'An email left a moment ago. Wait a little before asking again.');
        } else {
            $mails->checkAddress($account);
            $this->addFlash('notice', 'An email is on its way to '.$account->getEmail().'.');
        }

        return $this->redirectToRoute('account');
    }
}
