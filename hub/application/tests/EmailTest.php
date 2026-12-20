<?php

namespace App\Tests;

use App\Entity\Account;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\Mime\Email;

final class EmailTest extends HubTestCase
{
    public function testSigningUpSendsALinkThatConfirmsTheAddress(): void
    {
        $this->signUp('listener@example.org');
        self::assertEmailCount(1);
        $email = self::getMailerMessage();
        self::assertInstanceOf(Email::class, $email);
        self::assertEmailAddressContains($email, 'To', 'listener@example.org');
        self::assertEmailHeaderSame($email, 'Subject', 'Check your address for forkstify');

        $this->client->request('GET', $this->linkIn($email));
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('h1', 'Address confirmed');
        self::assertNotNull($this->account('listener@example.org')->getEmailVerifiedAt());
    }

    public function testATamperedLinkConfirmsNothing(): void
    {
        $this->signUp('listener@example.org');
        $link = $this->linkIn(self::getMailerMessage());

        $this->client->request('GET', str_replace('signature=', 'signature=x', $link));
        self::assertResponseStatusCodeSame(400);
        self::assertNull($this->account('listener@example.org')->getEmailVerifiedAt());
    }

    public function testAForgottenPasswordIsReplacedThroughTheLink(): void
    {
        $this->signUp('listener@example.org');
        $this->client->getCookieJar()->clear();

        $this->client->request('GET', '/forgot-password');
        $this->client->submitForm('send me the link', ['email' => 'Listener@example.org']);
        self::assertSelectorTextContains('h1', 'Check your email');
        $sent = self::getMailerMessages();
        $email = end($sent);
        self::assertEmailHeaderSame($email, 'Subject', 'Choose a new password for forkstify');

        $this->client->request('GET', $this->linkIn($email));
        self::assertResponseRedirects('/reset-password');
        $this->client->followRedirect();
        $this->client->submitForm('save the password', ['password' => 'another long password']);
        self::assertResponseRedirects('/sign-in');

        $this->client->followRedirect();
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'another long password']);
        self::assertResponseRedirects('/account');
        // the link reached the address: it is confirmed too
        self::assertNotNull($this->account('listener@example.org')->getEmailVerifiedAt());

        // a link works once
        $this->client->getCookieJar()->clear();
        $this->client->request('GET', $this->linkIn($email));
        $this->client->followRedirect();
        self::assertResponseStatusCodeSame(400);
    }

    public function testAnUnknownAddressGetsTheSameAnswerAndNoEmail(): void
    {
        $this->client->request('GET', '/forgot-password');
        $this->client->submitForm('send me the link', ['email' => 'nobody@example.org']);
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('h1', 'Check your email');
        self::assertEmailCount(0);
    }

    private function signUp(string $email): void
    {
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => 'Listener', 'email' => $email, 'password' => 'a long enough password']);
        self::assertResponseRedirects('/account');
    }

    private function linkIn(?\Symfony\Component\Mime\RawMessage $email): string
    {
        self::assertInstanceOf(Email::class, $email);
        self::assertSame(1, preg_match('~https?://\S+~', (string) $email->getTextBody(), $match));

        return $match[0];
    }

    private function account(string $email): Account
    {
        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $entities->clear();

        return $entities->getRepository(Account::class)->findOneBy(['email' => $email]);
    }
}
