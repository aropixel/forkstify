<?php

namespace App\Tests;

use App\Catalog\Catalog;
use App\Patch\PatchMaker;
use Devium\Toml\Toml;

/** Hosted patches (0075; H5): made by picking, looked inside, published. */
final class PatchTest extends HubTestCase
{
    public function testThePatchFileFollows0069(): void
    {
        $catalog = new Catalog(
            [
                'air' => ['name' => 'Air', 'mbid' => 'a-1', 'tags' => [], 'origin' => null, 'begin' => null, 'end' => null, 'familiarity' => 0.0, 'of5' => 0, 'card' => 'reference'],
                'odezenne' => ['name' => 'Odezenne', 'mbid' => 'o-1', 'tags' => [], 'origin' => null, 'begin' => null, 'end' => null, 'familiarity' => 0.0, 'of5' => 0, 'card' => 'made'],
                'portishead' => ['name' => 'Portishead', 'mbid' => 'p-1', 'tags' => [], 'origin' => null, 'begin' => null, 'end' => null, 'familiarity' => 0.0, 'of5' => 0, 'card' => 'reference'],
            ],
            [
                ['a' => 'air', 'b' => 'odezenne', 'strength' => 3, 'how' => 'mine', 'why' => ['summer, late'], 'mine' => true, 'patch' => null],
                ['a' => 'air', 'b' => 'portishead', 'strength' => 4, 'how' => 'similar', 'why' => [], 'mine' => false, 'patch' => null],
                ['a' => 'odezenne', 'b' => 'portishead', 'strength' => 2, 'how' => 'audience', 'why' => [], 'mine' => false, 'patch' => null],
            ],
        );
        $cards = ['odezenne' => ['format' => 1, 'name' => 'Odezenne', 'mbid' => 'o-1', 'tags' => ['rap-francais']]];
        $pairs = [['odezenne', 'air'], ['air', 'portishead'], ['odezenne', 'portishead']];

        [$text, $count] = PatchMaker::text($catalog, 'Summer "late"', 'scene', 'Joël', '', ['portishead', 'odezenne', 'air'], $pairs, $cards, true);
        $patch = Toml::decode($text, asArray: true);
        self::assertSame(1, $patch['format']);
        self::assertSame('Summer "late"', $patch['name']);
        self::assertSame(['air' => 'a-1', 'odezenne' => 'o-1', 'portishead' => 'p-1'], $patch['artists']);
        // the owner's own link without a type, its words kept; never audience
        self::assertSame(2, $count);
        self::assertSame(['from' => 'air', 'to' => 'odezenne', 'strength' => 3, 'why' => ['summer, late']], $patch['links'][0]);
        self::assertSame(['from' => 'air', 'to' => 'portishead', 'strength' => 4, 'how' => 'similar'], $patch['links'][1]);
        self::assertSame('Odezenne', $patch['cards']['odezenne']['name']);

        // the owner's words stay home when the owner does not show them
        [$text] = PatchMaker::text($catalog, 'x', 'scene', 'J', '', ['air', 'odezenne'], $pairs, [], false);
        self::assertArrayNotHasKey('why', Toml::decode($text, asArray: true)['links'][0]);
    }

    public function testPickLookInsidePublish(): void
    {
        $this->owner();

        // picking needs an account
        $this->client->request('GET', '/@listener/pick');
        self::assertResponseRedirects('/sign-in');

        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => 'Picker', 'handle' => 'picker', 'email' => 'picker@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/@listener');
        self::assertSelectorExists('a[href="/@listener/pick"]');
        $this->client->request('GET', '/@listener/pick');
        self::assertResponseIsSuccessful();
        $data = json_decode($this->client->getCrawler()->filter('#pick-data')->text(), true);
        self::assertSame(['king-hannah', 'massive-attack', 'portishead'], array_column($data['artists'], 'slug'));

        $this->client->request('POST', '/@listener/pick', [
            '_csrf_token' => $this->client->getCrawler()->filter('input[name=_csrf_token]')->attr('value'),
            'name' => 'Bristol, picked', 'kind' => 'scene', 'description' => 'The slow ones.',
            'artists' => ['portishead', 'massive-attack', 'king-hannah'], 'links' => ['massive-attack portishead', 'king-hannah massive-attack'],
        ]);
        self::assertResponseRedirects('/@picker/patches/bristol-picked');
        $this->client->followRedirect();
        self::assertSelectorTextContains('h1', 'Bristol, picked');
        self::assertSelectorTextContains('.counts', '3 artists');
        self::assertSelectorTextContains('.counts', '2 links');
        self::assertSelectorTextContains('main', 'carries its card');
        $private = $this->client->getCrawler()->filter('.address code')->text();
        self::assertStringContainsString('?key=', $private);

        // unpublished: not found without its key, the file with it
        $this->client->request('GET', '/sign-out');
        $this->client->request('GET', '/@picker/patches/bristol-picked.toml');
        self::assertResponseStatusCodeSame(404);
        $this->client->request('GET', '/@picker/patches/bristol-picked');
        self::assertResponseStatusCodeSame(404);
        $this->client->request('GET', parse_url($private, \PHP_URL_PATH).'?'.parse_url($private, \PHP_URL_QUERY));
        self::assertResponseIsSuccessful();
        $file = Toml::decode((string) $this->client->getResponse()->getContent(), asArray: true);
        self::assertSame('Picker', $file['by']);
        self::assertCount(3, $file['cards']);
        self::assertSame('the slow build', array_values(array_filter($file['links'], static fn ($l) => 'king-hannah' === $l['from']))[0]['why'][0] ?? null);

        // published: anyone, and on the profile
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'picker@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/@picker/patches/bristol-picked');
        $this->client->submitForm('publish on my profile');
        $this->client->request('GET', '/account');
        $this->client->submit($this->client->getCrawler()->filter('#visitors form')->form(['public' => '1']));
        $this->client->request('GET', '/account');
        self::assertSelectorTextContains('#patches', 'Bristol, picked');
        $this->client->request('GET', '/sign-out');
        $this->client->request('GET', '/@picker/patches/bristol-picked.toml');
        self::assertResponseIsSuccessful();
        $this->client->request('GET', '/@picker');
        self::assertSelectorTextContains('.counts', '1 patch published');
        self::assertSelectorTextContains('main', 'look inside');
    }

    public function testAPrivateProfileCannotBePickedFrom(): void
    {
        $this->owner(public: false);
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => 'Picker', 'handle' => 'picker', 'email' => 'picker@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/@listener/pick');
        self::assertResponseStatusCodeSame(404);
    }

    public function testNothingTickedIsRefused(): void
    {
        $this->owner();
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('create my account', ['name' => 'Picker', 'handle' => 'picker', 'email' => 'picker@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/@listener/pick');
        $this->client->request('POST', '/@listener/pick', [
            '_csrf_token' => $this->client->getCrawler()->filter('input[name=_csrf_token]')->attr('value'),
            'name' => '', 'kind' => 'nonsense', 'artists' => [],
        ]);
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('.errors', 'Give the patch a name');
        self::assertSelectorTextContains('.errors', 'Choose what the patch is');
        self::assertSelectorTextContains('.errors', 'Tick one artist');
    }

    /** The account picked from: three cards of its own, one link of its own, public, its links shown. */
    private function owner(bool $public = true): void
    {
        $token = $this->signUpAndAuthorize()['access_token'];
        $card = static fn (string $name, string $links = ''): string => "format = 1\nname = \"$name\"\nmbid = \"m-$name\"\nlinks = [$links]\n";
        $this->api('POST', '/v1/changes', $token, ['files' => [
            ['path' => 'cards/portishead.toml', 'base' => 0, 'content' => $card('Portishead', '{ to = "massive-attack", type = "similar" }')],
            ['path' => 'cards/massive-attack.toml', 'base' => 0, 'content' => $card('Massive Attack')],
            ['path' => 'cards/king-hannah.toml', 'base' => 0, 'content' => $card('King Hannah')],
            ['path' => 'learned/artists/portishead.toml', 'base' => 0, 'content' => "added = true\n"],
            ['path' => 'learned/artists/massive-attack.toml', 'base' => 0, 'content' => "added = true\n\n[links.king-hannah]\nstrength = 3\nwhy = [\"the slow build\"]\n"],
            ['path' => 'learned/artists/king-hannah.toml', 'base' => 0, 'content' => "added = true\n"],
        ]]);
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);
        $this->client->request('GET', '/account');
        $form = $this->client->getCrawler()->filter('#visitors form')->form();
        $public ? $form['public']->tick() : $form['public']->untick();
        $form['parts[links]']->tick();
        $this->client->submit($form);
        $this->client->request('GET', '/sign-out');
    }
}
