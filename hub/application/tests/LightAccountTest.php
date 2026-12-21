<?php

namespace App\Tests;

use App\Tests\Catalog\ForkMock;
use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Component\Console\Tester\CommandTester;

/** A git user's profile through a light account (0076, 1; H6). */
final class LightAccountTest extends HubTestCase
{
    public function testAProfileReadFromARepository(): void
    {
        $forge = static::getContainer()->get(ForkMock::class);
        $card = static fn (string $name, string $links = ''): string => "format = 1\nname = \"$name\"\nmbid = \"m-$name\"\nlinks = [$links]\n";
        $forge->files = [
            'cards/portishead.toml' => $card('Portishead', '{ to = "massive-attack", type = "similar" }'),
            'cards/massive-attack.toml' => $card('Massive Attack'),
            'learned/artists/portishead.toml' => "added = true\n",
            'learned/artists/massive-attack.toml' => "added = true\n",
        ];

        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => 'Git', 'handle' => 'git-user', 'email' => 'git@example.org', 'password' => 'a long enough password', 'public' => '1']);
        $this->client->request('GET', '/account');
        self::assertSelectorTextContains('#repository', 'paste its address');

        // an address it cannot read
        $this->client->submitForm('read it', ['repository' => 'https://example.org/me/catalog']);
        $this->client->followRedirect();
        self::assertSelectorTextContains('.errors', 'GitHub, GitLab or Codeberg');

        // read at once
        $this->client->submitForm('read it', ['repository' => 'git@github.com:me/catalog.git']);
        self::assertSame('https://codeload.github.com/me/catalog/tar.gz/HEAD', end($forge->calls));
        $this->client->followRedirect();
        self::assertSelectorTextContains('.notice', 'read again every day');
        self::assertSelectorTextContains('#repository', 'read from your repository');
        self::assertInputValueSame('repository', 'https://github.com/me/catalog');
        self::assertSelectorTextContains('.counts', '2 artists');

        $this->client->request('GET', '/sign-out');
        $this->client->request('GET', '/@git-user');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('.counts', '2 artists');
        self::assertSelectorTextContains('.counts', '1 link');
        self::assertSelectorExists('a[href="https://github.com/me/catalog"]');

        // read again every day; a repository gone says so, the profile keeps the last read
        $forge->status = 404;
        $tester = new CommandTester((new Application(self::$kernel))->find('app:forks:read'));
        $tester->execute([]);
        self::assertStringContainsString('0 read, 1 not', $tester->getDisplay());
        $this->client->request('GET', '/@git-user');
        self::assertSelectorTextContains('.counts', '2 artists');

        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'git@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/account');
        self::assertSelectorTextContains('#repository', 'The last reading failed');

        // no longer read: back to the synced files, none
        $this->client->submitForm('stop reading it');
        $this->client->followRedirect();
        self::assertSelectorTextContains('.counts', '0 artists');
        self::assertSame([], glob(static::getContainer()->getParameter('kernel.project_dir').'/var/forks/test/*.json'));
    }
}
