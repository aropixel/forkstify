<?php

namespace App\Mail;

use App\Entity\Account;
use Symfony\Bridge\Twig\Mime\TemplatedEmail;
use Symfony\Component\Mailer\MailerInterface;
use SymfonyCasts\Bundle\ResetPassword\Model\ResetPasswordToken;
use SymfonyCasts\Bundle\VerifyEmail\VerifyEmailHelperInterface;

/** The service's emails: checking an address, a forgotten password (0038). */
final class Mails
{
    public function __construct(
        private readonly MailerInterface $mailer,
        private readonly VerifyEmailHelperInterface $verifyEmail,
    ) {
    }

    public function checkAddress(Account $account): void
    {
        $id = $account->getId()->toRfc4122();
        // the id in the link: it may be opened in a browser that is not signed in
        $signature = $this->verifyEmail->generateSignature('verify_email', $id, $account->getEmail(), ['id' => $id]);

        $this->mailer->send((new TemplatedEmail())
            ->to($account->getEmail())
            ->subject('Check your address for forkstify')
            ->textTemplate('emails/check_address.txt.twig')
            ->htmlTemplate('emails/check_address.html.twig')
            ->context(['link' => $signature->getSignedUrl(), 'expires' => $signature->getExpiresAt()]));
    }

    public function inactivityWarning(Account $account, \DateTimeImmutable $deletion): void
    {
        $this->mailer->send((new TemplatedEmail())
            ->to($account->getEmail())
            ->subject('Your forkstify account will be deleted on '.$deletion->format('F j, Y'))
            ->textTemplate('emails/inactivity.txt.twig')
            ->htmlTemplate('emails/inactivity.html.twig')
            ->context(['deletion' => $deletion, 'last' => $account->lastActivity()]));
    }

    public function resetPassword(Account $account, ResetPasswordToken $token): void
    {
        $this->mailer->send((new TemplatedEmail())
            ->to($account->getEmail())
            ->subject('Choose a new password for forkstify')
            ->textTemplate('emails/reset_password.txt.twig')
            ->htmlTemplate('emails/reset_password.html.twig')
            ->context(['token' => $token->getToken(), 'expires' => $token->getExpiresAt()]));
    }
}
