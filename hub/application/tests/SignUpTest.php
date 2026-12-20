<?php

namespace App\Tests;

use App\Account\Handle;
use App\Entity\Account;
use Doctrine\ORM\EntityManagerInterface;

/** Creating an account and signing in (H1; 0074, 0076, 0079). */
final class SignUpTest extends HubTestCase
{
    private function signUp(array $fields): void
    {
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', $fields + ['name' => 'Joël G.', 'email' => 'joel@example.org', 'password' => 'a long enough password']);
    }

    private function account(string $email): ?Account
    {
        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $entities->clear();

        return $entities->getRepository(Account::class)->findOneBy(['email' => $email]);
    }

    public function testTheHandleIsProposedFromTheNameAndThePageIsPrivateByDefault(): void
    {
        $this->signUp([]);
        $account = $this->account('joel@example.org');
        self::assertSame('joel-g', $account->getHandle());
        self::assertSame('Joël G.', $account->getName());
        self::assertFalse($account->isPublic());
        // 0074: my links, the familiarity and the recent plays off at first
        self::assertTrue($account->shows('tastes'));
        self::assertFalse($account->shows('links'));
        self::assertFalse($account->shows('plays'));
    }

    public function testAHandleTypedAndThePageMadePublic(): void
    {
        $this->signUp(['handle' => 'Kbyjoel', 'public' => '1']);
        $account = $this->account('joel@example.org');
        self::assertSame('kbyjoel', $account->getHandle());
        self::assertTrue($account->isPublic());
    }

    public function testAHandleTakenKeptBackOrMalformedIsRefused(): void
    {
        $this->signUp(['handle' => 'joel']);
        $this->client->request('GET', '/sign-out');
        foreach (['joel' => 'taken', 'admin' => 'kept back', 'Jo el!' => 'small letters', 'jo' => '3 to 30'] as $handle => $said) {
            $this->signUp(['handle' => $handle, 'email' => 'other@example.org']);
            self::assertResponseStatusCodeSame(422);
            self::assertSelectorTextContains('.errors', $said);
        }
        self::assertNull($this->account('other@example.org'));
    }

    public function testAShortPasswordIsRefused(): void
    {
        $this->signUp(['password' => 'eleven char']);
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('.errors', '12 characters');
    }

    public function testThePageSaysTheCc0LineAndSpeaksFrench(): void
    {
        $this->client->request('GET', '/sign-up', server: ['HTTP_ACCEPT_LANGUAGE' => 'fr']);
        self::assertSelectorTextContains('main', 'domaine public (CC0)');
        self::assertSelectorTextContains('button[type=submit]', 'Créer mon compte');
    }

    public function testAWrongPasswordSaysSoPlainly(): void
    {
        $this->signUp([]);
        $this->client->request('GET', '/sign-out');
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'joel@example.org', 'password' => 'not the password']);
        $this->client->followRedirect();
        self::assertSelectorTextContains('.field-error', 'email or password not recognised');
    }

    public function testHandlesProposedSkipWhatIsTaken(): void
    {
        $taken = ['joel' => true, 'joel-2' => true];
        self::assertSame('joel-3', Handle::propose('Joël', static fn (string $h): bool => isset($taken[$h])));
        self::assertSame('listener', Handle::propose('!!', static fn (): bool => false));
        self::assertSame('listener', Handle::propose('Admin', static fn (): bool => false));
    }
}
