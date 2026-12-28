<?php

namespace App\Tests;

/** The public profile, `/@handle` (0074; H4). */
final class PublicProfileTest extends HubTestCase
{
    private string $token;

    /** An account with a small catalog, signed out afterwards. */
    private function listener(bool $public = true, array $parts = []): void
    {
        $this->token = $this->signUpAndAuthorize()['access_token'];
        $card = static fn (string $name, string $links = ''): string => "format = 1\nname = \"$name\"\nmbid = \"x\"\ntags = [\"trip-hop\", \"uk\"]\nlinks = [$links]\n";
        $this->api('POST', '/v1/changes', $this->token, ['files' => [
            ['path' => 'cards/portishead.toml', 'base' => 0, 'content' => $card('Portishead', '{ to = "massive-attack", type = "similar" }')],
            ['path' => 'cards/massive-attack.toml', 'base' => 0, 'content' => $card('Massive Attack')],
            ['path' => 'cards/king-hannah.toml', 'base' => 0, 'content' => $card('King Hannah')],
            ['path' => 'learned/artists/portishead.toml', 'base' => 0, 'content' => "plays = 30.0\nlast = \"".date('Y-m-d')."\"\nadded = true\n\n[albums.Dummy]\nliked = true\n"],
            ['path' => 'learned/artists/massive-attack.toml', 'base' => 0, 'content' => "added = true\n\n[links.king-hannah]\nstrength = 3\nwhy = [\"the slow build\"]\n"],
            ['path' => 'learned/artists/king-hannah.toml', 'base' => 0, 'content' => "added = true\n"],
        ]]);
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/account');
        $form = $this->client->getCrawler()->filter('#visitors form')->form();
        $values = ['public' => $public];
        foreach (['tastes' => true, 'map' => true, 'links' => false, 'albums' => true, 'familiarity' => false, 'plays' => false] as $part => $on) {
            $values["parts[$part]"] = $parts[$part] ?? $on;
        }
        foreach ($values as $name => $on) {
            $on ? $form[$name]->tick() : $form[$name]->untick();
        }
        $this->client->submit($form);
        $this->client->request('GET', '/sign-out');
    }

    public function testAPublicProfileWithItsDefaultParts(): void
    {
        $this->listener();
        $this->client->request('GET', '/@listener');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('h1', 'Listener');
        self::assertSelectorTextContains('.counts', '3 artists');
        self::assertSelectorTextContains('.counts', '2 links');
        // my links off by default: no count of them, no list, no words on the map
        self::assertSelectorTextNotContains('.counts', 'tied by');
        self::assertSelectorNotExists('a[href="/@listener/links"]');
        $map = json_decode($this->client->getCrawler()->filter('#profile-map-data')->text(), true);
        self::assertCount(3, $map['artists']);
        self::assertFalse($map['familiar']);
        self::assertArrayNotHasKey('of5', $map['artists'][0]);
        self::assertArrayNotHasKey('mine', $map['links'][0] + $map['links'][1]);
        self::assertSelectorTextContains('.bars', 'trip-hop');
        self::assertSelectorTextContains('main', 'Dummy');
        self::assertSelectorTextContains('.private-note', 'Plays are not shown');
        self::assertSelectorNotExists('.owner-note');
        // the excerpt of the catalog: a to z, no familiarity said
        self::assertSelectorTextContains('table.artists tbody tr:first-child', 'King Hannah');
        self::assertSelectorNotExists('.c-fam');

        $this->client->request('GET', '/@listener/links');
        self::assertResponseStatusCodeSame(404);
        $this->client->request('GET', '/@listener/catalog');
        self::assertSelectorTextContains('table.artists', 'King Hannah');
        $this->client->request('GET', '/@listener/albums');
        self::assertSelectorTextContains('.rows', 'Dummy');
        // what was played is not shown: no page of it either
        $this->client->request('GET', '/@listener/played');
        self::assertResponseStatusCodeSame(404);
    }

    public function testTheAlbumsTurnedOffHaveNoPage(): void
    {
        $this->listener(parts: ['albums' => false]);
        $this->client->request('GET', '/@listener');
        self::assertSelectorNotExists('.albums');
        $this->client->request('GET', '/@listener/albums');
        self::assertResponseStatusCodeSame(404);
    }

    public function testEveryPartTurnedOn(): void
    {
        $this->listener(parts: ['links' => true, 'familiarity' => true, 'plays' => true]);
        $this->client->request('GET', '/@listener');
        self::assertSelectorTextContains('.counts', '1 tied by Listener');
        self::assertSelectorTextContains('main', 'the slow build');
        self::assertSelectorNotExists('.private-note');
        self::assertSelectorTextContains('table.artists tbody tr:first-child', 'Portishead');
        self::assertSelectorTextContains('table.artists tbody tr:first-child', 'very familiar');
        $map = json_decode($this->client->getCrawler()->filter('#profile-map-data')->text(), true);
        self::assertTrue($map['familiar']);
        self::assertSame(5, array_column($map['artists'], 'of5', 'slug')['portishead']);
        self::assertSame([['a' => 'king-hannah', 'b' => 'massive-attack', 'strength' => 3, 'mine' => true, 'why' => ['the slow build']]],
            array_values(array_filter($map['links'], static fn ($l) => $l['mine'] ?? false)));

        $this->client->request('GET', '/@listener/played');
        self::assertSelectorTextContains('.rows', 'Portishead');
        $this->client->request('GET', '/@listener/links');
        self::assertSelectorTextContains('.ties', 'Massive Attack');
        $this->client->request('GET', '/@listener/catalog');
        self::assertSelectorTextContains('table.artists tbody tr:first-child', 'Portishead');
    }

    public function testTheLastLinksComeFirst(): void
    {
        $this->listener(parts: ['links' => true]);
        $this->api('POST', '/v1/changes', $this->token, ['files' => [
            ['path' => 'learned/artists/king-hannah.toml', 'base' => $this->revisionOf('learned/artists/king-hannah.toml'), 'content' => "added = true\n\n[links.portishead]\nstrength = 1\nadded_on = \"2026-12-20\"\n"],
        ]]);
        $this->client->request('GET', '/@listener/links');
        self::assertSelectorTextContains('.ties li:first-child', 'Portishead');
        self::assertSelectorTextContains('main', 'the most recent first');
        self::assertSelectorCount(2, '.ties li');
    }

    private function revisionOf(string $path): int
    {
        return (int) array_column($this->api('GET', '/v1/changes?since=0', $this->token)['files'], 'revision', 'path')[$path];
    }

    public function testAPrivatePageSaysNothingOfItsAccount(): void
    {
        $this->listener(public: false);
        $this->client->request('GET', '/@listener');
        self::assertResponseStatusCodeSame(404);
        self::assertSelectorTextContains('h1', 'This page is private');
        self::assertSelectorTextNotContains('main', 'Listener');
        self::assertSelectorExists('meta[name=robots][content=noindex]');
    }

    public function testItsOwnerSeesItAsVisitorsWould(): void
    {
        $this->listener(public: false);
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/@listener');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('.owner-note', 'It is private');
    }

    public function testAHandleLeftOrInCapitalsLeadsToTheProfile(): void
    {
        $this->listener();
        $this->client->request('GET', '/@Listener/catalog');
        self::assertResponseRedirects('/@listener/catalog', 301);

        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/account');
        $this->client->submit($this->client->getCrawler()->filter('#about form')->form(['handle' => 'trip-hop-head']));
        $this->client->request('GET', '/@listener');
        self::assertResponseRedirects('/@trip-hop-head', 301);

        $this->client->request('GET', '/@nobody-here');
        self::assertResponseStatusCodeSame(404);
        self::assertSelectorTextContains('h1', 'No profile here');
    }

    public function testFrench(): void
    {
        $this->listener();
        $this->client->request('GET', '/@listener', server: ['HTTP_ACCEPT_LANGUAGE' => 'fr']);
        self::assertSelectorTextContains('.counts', '3 artistes');
        self::assertSelectorTextContains('.private-note', 'Les écoutes ne sont pas affichées');
    }
}
