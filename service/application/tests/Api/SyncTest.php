<?php

namespace App\Tests\Api;

use App\Tests\ServiceTestCase;

final class SyncTest extends ServiceTestCase
{
    private const CARD = "format = 1\nname = \"Slowdive\"\n";

    public function testAFileWrittenOnOneMachineReachesTheOther(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];

        $sent = $this->api('POST', '/v1/changes', $desk, ['files' => [
            ['path' => 'cards/slowdive.toml', 'base' => 0, 'content' => self::CARD, 'based_on' => 'abc1234'],
            ['path' => 'learned/artists/slowdive.toml', 'base' => 0, 'content' => "plays = 1.0\n"],
        ]]);
        self::assertResponseIsSuccessful();
        self::assertSame(['applied', 'applied'], array_column($sent['results'], 'status'));
        self::assertSame([1, 2], array_column($sent['results'], 'revision'));

        $feed = $this->api('GET', '/v1/changes?since=0', $desk);
        self::assertSame(2, $feed['cursor']);
        self::assertFalse($feed['more']);
        self::assertSame(self::CARD, $feed['files'][0]['content']);
        self::assertSame('abc1234', $feed['files'][0]['based_on']);

        self::assertSame([], $this->api('GET', '/v1/changes?since=2', $desk)['files']);
    }

    public function testAWriteOnAStaleBaseGetsTheCurrentVersionBack(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];
        $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'learned/artists/slowdive.toml', 'base' => 0, 'content' => "plays = 1.0\n"]]]);
        $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'learned/artists/slowdive.toml', 'base' => 1, 'content' => "plays = 2.0\n"]]]);

        // a second machine still on revision 1
        $late = $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'learned/artists/slowdive.toml', 'base' => 1, 'content' => "plays = 1.5\n"]]]);
        self::assertSame('stale', $late['results'][0]['status']);
        self::assertSame(2, $late['results'][0]['current']['revision']);
        self::assertSame("plays = 2.0\n", $late['results'][0]['current']['content']);

        // sending again what the service already holds changes nothing
        $again = $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'learned/artists/slowdive.toml', 'base' => 1, 'content' => "plays = 2.0\n"]]]);
        self::assertSame(['path' => 'learned/artists/slowdive.toml', 'status' => 'applied', 'revision' => 2], $again['results'][0]);
    }

    public function testADeletionReachesTheFeed(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];
        $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'cards/slowdive.toml', 'base' => 0, 'content' => self::CARD]]]);
        $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => 'cards/slowdive.toml', 'base' => 1, 'content' => null]]]);

        $feed = $this->api('GET', '/v1/changes?since=1', $desk);
        self::assertSame([['path' => 'cards/slowdive.toml', 'revision' => 2, 'content' => null, 'based_on' => null, 'deleted' => true]], $feed['files']);
    }

    public function testOnlyTheCatalogsFilesAreAccepted(): void
    {
        $desk = $this->signUpAndAuthorize()['access_token'];
        foreach (['learned/history.json', '../etc/passwd', 'cards/Slowdive.toml', 'discography/slowdive.toml'] as $path) {
            $problem = $this->api('POST', '/v1/changes', $desk, ['files' => [['path' => $path, 'base' => 0, 'content' => 'x']]]);
            self::assertResponseStatusCodeSame(422);
            self::assertResponseHeaderSame('Content-Type', 'application/problem+json');
            self::assertSame(422, $problem['status']);
        }
    }

    public function testAnAccountSeesOnlyItsOwnFiles(): void
    {
        $joel = $this->signUpAndAuthorize('a@example.org')['access_token'];
        $this->api('POST', '/v1/changes', $joel, ['files' => [['path' => 'cards/slowdive.toml', 'base' => 0, 'content' => self::CARD]]]);

        $other = $this->signUpAndAuthorize('b@example.org')['access_token'];
        self::assertSame([], $this->api('GET', '/v1/changes?since=0', $other)['files']);
        $write = $this->api('POST', '/v1/changes', $other, ['files' => [['path' => 'cards/slowdive.toml', 'base' => 0, 'content' => 'mine']]]);
        self::assertSame(1, $write['results'][0]['revision']);
    }

    public function testAnAppTooOldIsToldToUpdate(): void
    {
        $_SERVER['MIN_APP_VERSION'] = $_ENV['MIN_APP_VERSION'] = '1.0.0';
        try {
            self::ensureKernelShutdown();
            $this->setUp();
            $desk = $this->signUpAndAuthorize()['access_token'];
            $this->api('GET', '/v1/me', $desk, version: '0.9.0');
            self::assertResponseStatusCodeSame(426);
            $this->api('GET', '/v1/me', $desk, version: '1.0.0');
            self::assertResponseIsSuccessful();
        } finally {
            $_SERVER['MIN_APP_VERSION'] = $_ENV['MIN_APP_VERSION'] = '0.0.0';
        }
    }

    public function testNoTokenNoAccess(): void
    {
        $this->client->request('GET', '/v1/changes');
        self::assertResponseStatusCodeSame(401);
        self::assertResponseHeaderSame('Content-Type', 'application/problem+json');
        $this->api('GET', '/v1/changes', 'not a token');
        self::assertResponseStatusCodeSame(401);
        self::assertResponseHeaderSame('Content-Type', 'application/problem+json');
    }
}
