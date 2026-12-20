<?php

namespace App\Tests;

use App\Entity\Account;
use App\Entity\Device;
use App\Entity\FormerHandle;
use App\Repository\AccountRepository;
use Doctrine\ORM\EntityManagerInterface;

/** My profile (H2): what visitors see, about me, my data. */
final class ProfileTest extends HubTestCase
{
    private function signUp(string $name = 'Joël', string $email = 'joel@example.org', string $handle = 'joel'): void
    {
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => $name, 'handle' => $handle, 'email' => $email, 'password' => 'a long enough password']);
    }

    private function account(string $email = 'joel@example.org'): Account
    {
        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $entities->clear();

        return $entities->getRepository(Account::class)->findOneBy(['email' => $email]);
    }

    public function testThePageIsPrivateAtFirstAndSaysWhoIAm(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('h1', 'Joël');
        self::assertSelectorTextContains('.who .sg-chip', 'private');
        self::assertSelectorTextContains('.who', '/@joel');
        self::assertSelectorTextContains('#data', 'No computer has synced');
    }

    public function testTheSwitchesSave(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account');
        $this->client->submitForm('save', ['public' => '1', 'parts[plays]' => '1', 'parts[tastes]' => false], 'POST');
        self::assertResponseRedirects('/account#visitors');
        $account = $this->account();
        self::assertTrue($account->isPublic());
        self::assertTrue($account->shows('plays'));
        self::assertFalse($account->shows('tastes'));
        self::assertTrue($account->shows('map'));
    }

    public function testAboutMeAndANewHandleThatKeepsTheOldOneAYear(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account');
        $form = $this->client->getCrawler()->filter('#about form')->form(['name' => 'Joël G.', 'handle' => 'kbyjoel', 'about' => 'Bordeaux. Trip-hop first.']);
        $this->client->submit($form);
        self::assertResponseRedirects('/account#about');

        $account = $this->account();
        self::assertSame('kbyjoel', $account->getHandle());
        self::assertSame('Joël G.', $account->getName());
        self::assertSame('Bordeaux. Trip-hop first.', $account->getAbout());
        $former = static::getContainer()->get(EntityManagerInterface::class)->find(FormerHandle::class, 'joel');
        self::assertSame($account->getId()->toRfc4122(), $former->getAccount()->getId()->toRfc4122());

        // nobody else takes it…
        $accounts = static::getContainer()->get(AccountRepository::class);
        self::assertTrue($accounts->handleTaken('joel'));
        // …but its account may take it back
        self::assertFalse($accounts->handleTaken('joel', $account));
        $this->client->request('GET', '/account');
        $this->client->submit($this->client->getCrawler()->filter('#about form')->form(['handle' => 'joel']));
        self::assertSame('joel', $this->account()->getHandle());
        self::assertNull(static::getContainer()->get(EntityManagerInterface::class)->find(FormerHandle::class, 'joel'));
        self::assertNotNull(static::getContainer()->get(EntityManagerInterface::class)->find(FormerHandle::class, 'kbyjoel'));
    }

    public function testAHandleLeftCannotBeTakenAtSignUp(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account');
        $this->client->submit($this->client->getCrawler()->filter('#about form')->form(['handle' => 'kbyjoel']));
        $this->client->request('GET', '/sign-out');
        $this->signUp('Joel', 'other@example.org', 'joel');
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('.errors', 'taken');
    }

    public function testAboutMeRefusesTooManyWordsAndKeepsWhatWasTyped(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account');
        $this->client->submit($this->client->getCrawler()->filter('#about form')->form(['about' => str_repeat('a', 141)]));
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('#about .errors', '140 characters');
        self::assertSame('', $this->account()->getAbout());
    }

    public function testTheLastComputerThatSynced(): void
    {
        $this->signUpAndAuthorize(deviceName: 'joel’s laptop');
        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $device = $entities->getRepository(Device::class)->findOneBy(['name' => 'joel’s laptop']);
        $device->synced(new \DateTimeImmutable('-20 minutes'));
        $entities->flush();
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);

        $this->client->request('GET', '/account');
        self::assertSelectorTextContains('#data', 'last change received 20 minutes ago, from “joel’s laptop”');
        $this->client->request('GET', '/account', server: ['HTTP_ACCEPT_LANGUAGE' => 'fr']);
        self::assertSelectorTextContains('#data', 'il y a 20 minutes');
    }

    public function testChangingThePassword(): void
    {
        $this->signUp();
        $this->client->request('GET', '/account/password');
        $this->client->submitForm('save the password', ['current' => 'not it', 'password' => 'a brand new password']);
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('.errors', 'not your password');
        $this->client->submitForm('save the password', ['current' => 'a long enough password', 'password' => 'a brand new password']);
        self::assertResponseRedirects('/account#data');

        $this->client->request('GET', '/sign-out');
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'joel@example.org', 'password' => 'a brand new password']);
        self::assertResponseRedirects();
        self::assertStringNotContainsString('/sign-in', (string) $this->client->getResponse()->headers->get('Location'));
    }

    public function testTheCountsOfMyCatalog(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];
        $card = static fn (string $name, string $links = ''): string => "format = 1\nname = \"$name\"\nmbid = \"x\"\nlinks = [$links]\n";
        $this->api('POST', '/v1/changes', $desk, ['files' => [
            ['path' => 'cards/odezenne.toml', 'base' => 0, 'content' => $card('Odezenne', '{ to = "fauve", type = "similar" }')],
            ['path' => 'cards/fauve.toml', 'base' => 0, 'content' => $card('Fauve')],
            ['path' => 'cards/feu-chatterton.toml', 'base' => 0, 'content' => $card('Feu! Chatterton')],
            ['path' => 'learned/artists/odezenne.toml', 'base' => 0, 'content' => "added = true\n\n[links.feu-chatterton]\nstrength = 3\n"],
            ['path' => 'learned/artists/fauve.toml', 'base' => 0, 'content' => "added = true\n"],
            ['path' => 'learned/artists/feu-chatterton.toml', 'base' => 0, 'content' => "added = true\n"],
        ]]);
        self::assertResponseIsSuccessful();
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);

        $this->client->request('GET', '/account');
        self::assertSelectorTextContains('.counts', '3 artists');
        self::assertSelectorTextContains('.counts', '2 links');
        self::assertSelectorTextContains('.counts', '1 tied by Listener');
    }
}
