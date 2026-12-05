<?php

namespace App\Tests\Api;

use App\Tests\ServiceTestCase;

final class AccountTest extends ServiceTestCase
{
    public function testEachMachineHasItsOwnTokenAndOneCanBeSignedOut(): void
    {
        $desk = $this->signUpAndAuthorize('listener@example.org', 'Desk')['access_token'];
        $laptop = $this->signUpAndAuthorize('listener@example.org', 'Laptop', signUp: false);

        $me = $this->api('GET', '/v1/me', $desk);
        self::assertSame('listener@example.org', $me['email']);
        self::assertSame(['Desk', 'Laptop'], array_column($me['devices'], 'name'));
        self::assertSame([true, false], array_column($me['devices'], 'this'));

        $this->api('DELETE', '/v1/me/devices/'.$me['devices'][1]['id'], $desk);
        self::assertResponseStatusCodeSame(204);

        $this->api('GET', '/v1/me', $laptop['access_token']);
        self::assertResponseStatusCodeSame(401);
        $this->client->request('POST', '/oauth/token', [
            'grant_type' => 'refresh_token',
            'client_id' => 'forkstify-app',
            'refresh_token' => $laptop['refresh_token'],
        ]);
        self::assertResponseStatusCodeSame(400);

        self::assertSame(['Desk'], array_column($this->api('GET', '/v1/me', $desk)['devices'], 'name'));
    }

    public function testARefreshTokenGivesANewAccessToken(): void
    {
        $tokens = $this->signUpAndAuthorize();
        $this->client->request('POST', '/oauth/token', [
            'grant_type' => 'refresh_token',
            'client_id' => 'forkstify-app',
            'refresh_token' => $tokens['refresh_token'],
        ]);
        self::assertResponseIsSuccessful();
        $fresh = json_decode((string) $this->client->getResponse()->getContent(), true);
        $this->api('GET', '/v1/me', $fresh['access_token']);
        self::assertResponseIsSuccessful();
    }

    public function testDeletingTheAccountTakesEverythingPersonal(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];
        $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'learned/artists/slowdive.toml', 'base' => 0, 'content' => "plays = 1.0\n"]]]);

        $this->api('DELETE', '/v1/me', $desk);
        self::assertResponseStatusCodeSame(204);

        $this->api('GET', '/v1/me', $desk);
        self::assertResponseStatusCodeSame(401);
        $db = static::getContainer()->get('doctrine.dbal.default_connection');
        foreach (['account', 'device', 'file', 'file_version'] as $table) {
            self::assertSame(0, (int) $db->fetchOne("SELECT COUNT(*) FROM $table"), $table);
        }
    }

    public function testSignUpNeedsTheSharingAccepted(): void
    {
        $this->client->request('GET', '/sign-up');
        $this->client->submitForm('Create the account', ['email' => 'a@example.org', 'password' => 'a long enough password', 'cc0' => false]);
        self::assertResponseStatusCodeSame(422);
        self::assertSelectorTextContains('.errors', 'discographies');
    }

    public function testThePrivacyPageNamesTheOperatorFromTheConfiguration(): void
    {
        $this->client->request('GET', '/privacy');
        self::assertResponseIsSuccessful();
        self::assertSelectorTextContains('main', 'the person who runs this service');
    }
}
