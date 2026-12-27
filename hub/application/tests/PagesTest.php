<?php

namespace App\Tests;

/** The hub's frame and its own pages (0077, 0079): home, terms, languages. */
final class PagesTest extends HubTestCase
{
    public function testTheHomeSaysWhoRunsTheHubAndTheWayIn(): void
    {
        $this->client->request('GET', '/');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('main .lead', 'the person who runs this hub');
        self::assertSelectorExists('header a[href="/sign-up"]');
        self::assertSelectorExists('link[href="/signal/tokens.css"]');
        // no showcase configured: no link to its pages
        self::assertSelectorNotExists('header nav a');
        // the narrow window's menu: the way in and the language
        self::assertSelectorExists('#menu a[href="/sign-up"]');
        self::assertSelectorExists('#menu a[href="/sign-in"]');
        self::assertSelectorCount(2, '#menu .lang a');
    }

    public function testTheTermsCarryTheCc0Line(): void
    {
        $this->client->request('GET', '/terms');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('main', 'public domain (CC0)');
    }

    public function testTheBrowsersLanguageComesFirst(): void
    {
        $this->client->request('GET', '/terms', server: ['HTTP_ACCEPT_LANGUAGE' => 'fr-FR,fr;q=0.9']);
        self::assertSelectorTextContains('h1', 'Conditions');
        self::assertSelectorExists('html[lang="fr"]');
    }

    public function testTheChoiceIsKeptOverTheBrowsers(): void
    {
        $this->client->request('GET', '/language/fr?back=/terms');
        self::assertResponseRedirects('/terms');
        $this->client->followRedirect();
        self::assertSelectorTextContains('h1', 'Conditions');

        $this->client->request('GET', '/language/en?back=/terms', server: ['HTTP_ACCEPT_LANGUAGE' => 'fr']);
        $this->client->followRedirect();
        self::assertSelectorTextContains('h1', 'Terms');
    }

    public function testTheWayBackStaysOnTheHub(): void
    {
        foreach (['https://elsewhere.example', '//elsewhere.example', '/\\elsewhere.example'] as $back) {
            $this->client->request('GET', '/language/fr?back='.urlencode($back));
            self::assertResponseRedirects('/');
        }
    }
}
