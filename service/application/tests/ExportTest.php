<?php

namespace App\Tests;

use App\Tests\Discography\Files;
use Devium\Toml\Toml;

final class ExportTest extends ServiceTestCase
{
    public function testTheExportHoldsTheCatalogItsHistoryAndTheAccount(): void
    {
        $token = $this->signUpAndAuthorize()['access_token'];
        $this->api('POST', '/v1/changes', $token, ['files' => [
            ['path' => 'cards/arno.toml', 'base' => 0, 'content' => "format = 1\n", 'based_on' => 'abc1234'],
            ['path' => 'learned/artists/arno.toml', 'base' => 0, 'content' => "plays = 1.0\n"],
        ]]);
        $this->api('POST', '/v1/changes', $token, ['files' => [['path' => 'learned/artists/arno.toml', 'base' => 2, 'content' => "plays = 2.0\n"]]]);
        $this->api('POST', '/v1/changes', $token, ['files' => [['path' => 'cards/arno.toml', 'base' => 1, 'content' => null]]]);
        $this->api('PUT', '/v1/discographies/arno', $token, ['base' => 0, 'content' => Files::one()]);

        $zip = $this->download('/v1/me/export', $token);

        // the catalog as a git catalog has it
        self::assertSame("plays = 2.0\n", $zip->getFromName('learned/artists/arno.toml'));
        self::assertFalse($zip->getFromName('cards/arno.toml'), 'deleted');
        self::assertSame("plays = 1.0\n", $zip->getFromName('history/2/learned/artists/arno.toml'));
        self::assertSame("format = 1\n", $zip->getFromName('history/1/cards/arno.toml'));

        $account = Toml::decode((string) $zip->getFromName('account.toml'), asArray: true);
        self::assertSame('listener@example.org', $account['email']);
        self::assertSame('Desk', $account['computer'][0]['name']);
        self::assertSame([1, 2, 3, 4], array_column($account['history'], 'revision'));
        self::assertTrue($account['history'][3]['deleted']);
        self::assertSame('abc1234', $account['history'][0]['based_on']);
        self::assertSame([['slug' => 'arno', 'revision' => 1, 'status' => 'current']], $account['discography_sent']);
    }

    public function testTheAccountPageGivesTheSameAndDeletesTheAccount(): void
    {
        $this->signUpAndAuthorize();
        $this->client->request('GET', '/sign-in');
        $this->client->submitForm('Sign in', ['email' => 'listener@example.org', 'password' => 'a long enough password']);

        $this->client->request('GET', '/account/export');
        self::assertResponseIsSuccessful();
        self::assertResponseHeaderSame('Content-Type', 'application/zip');

        $this->client->request('GET', '/account/delete');
        $this->client->submitForm('Delete my account', ['password' => 'not it']);
        self::assertResponseStatusCodeSame(422);
        $this->client->submitForm('Delete my account', ['password' => 'a long enough password']);
        self::assertSelectorTextContains('h1', 'Account deleted');

        $this->client->request('GET', '/account');
        self::assertResponseRedirects('/sign-in');
        $db = static::getContainer()->get('doctrine.dbal.default_connection');
        self::assertSame(0, (int) $db->fetchOne('SELECT COUNT(*) FROM account'));
    }

    private function download(string $uri, string $token): \ZipArchive
    {
        ob_start();
        $this->client->request('GET', $uri, server: ['HTTP_AUTHORIZATION' => 'Bearer '.$token, 'HTTP_FORKSTIFY_VERSION' => '0.9.0']);
        $bytes = ob_get_clean();
        self::assertResponseIsSuccessful();
        $path = tempnam(sys_get_temp_dir(), 'zip');
        file_put_contents($path, $bytes ?: $this->client->getInternalResponse()->getContent());
        $zip = new \ZipArchive();
        self::assertTrue($zip->open($path));

        return $zip;
    }
}
