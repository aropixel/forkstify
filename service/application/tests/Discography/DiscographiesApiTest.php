<?php

namespace App\Tests\Discography;

use App\Entity\DiscographyVersion;
use App\Tests\ServiceTestCase;
use Doctrine\ORM\EntityManagerInterface;

final class DiscographiesApiTest extends ServiceTestCase
{
    public function testANewDiscographyReachesEveryAccount(): void
    {
        $a = $this->signUpAndAuthorize('a@example.org')['access_token'];
        $sent = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()]);
        self::assertSame('applied', $sent['status']);

        $b = $this->signUpAndAuthorize('b@example.org')['access_token'];
        $feed = $this->api('GET', '/v1/discographies?since=0', $b);
        self::assertSame([['slug' => 'arno', 'revision' => $sent['revision'], 'content' => Files::one()]], $feed['discographies']);
        self::assertSame($sent['revision'], $feed['cursor']);
        self::assertSame([], $this->api('GET', '/v1/discographies?since='.$feed['cursor'], $b)['discographies']);
    }

    public function testAPureAdditionComesIntoForce(): void
    {
        $a = $this->signUpAndAuthorize()['access_token'];
        $first = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()])['revision'];
        $added = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => $first, 'content' => Files::two()]);
        self::assertSame('applied', $added['status']);

        $feed = $this->api('GET', '/v1/discographies?since='.$first, $a);
        self::assertSame(Files::two(), $feed['discographies'][0]['content']);
    }

    public function testAChangeWaitsForTheReference(): void
    {
        $a = $this->signUpAndAuthorize()['access_token'];
        $first = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()])['revision'];

        $held = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => $first, 'content' => Files::renamed()]);
        self::assertSame('pending', $held['status']);
        // sent again, the same one
        self::assertSame($held['revision'], $this->api('PUT', '/v1/discographies/arno', $a, ['base' => $first, 'content' => Files::renamed()])['revision']);

        self::assertSame([], $this->api('GET', '/v1/discographies?since='.$first, $a)['discographies']);
        self::assertSame(Files::one(), $this->api('GET', '/v1/discographies?since=0', $a)['discographies'][0]['content']);
    }

    public function testAStaleBaseGetsTheVersionInForce(): void
    {
        $a = $this->signUpAndAuthorize()['access_token'];
        $first = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()])['revision'];

        $late = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::two()]);
        self::assertSame(['status' => 'stale', 'current' => ['slug' => 'arno', 'revision' => $first, 'content' => Files::one()]], $late);

        // what the service already has is no conflict
        self::assertSame(['status' => 'applied', 'revision' => $first], $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()]));
    }

    public function testABrokenFileIsRefused(): void
    {
        $a = $this->signUpAndAuthorize()['access_token'];
        $problem = $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => "format = 2\n"]);
        self::assertResponseStatusCodeSame(422);
        self::assertStringContainsString('format', $problem['detail']);
    }

    public function testReadingTakesAnAccount(): void
    {
        $this->client->request('GET', '/v1/discographies');
        self::assertResponseStatusCodeSame(401);
    }

    public function testDeletingAnAccountKeepsItsDiscographiesWithoutIt(): void
    {
        $a = $this->signUpAndAuthorize()['access_token'];
        $this->api('PUT', '/v1/discographies/arno', $a, ['base' => 0, 'content' => Files::one()]);
        $this->api('DELETE', '/v1/me', $a);
        self::assertResponseStatusCodeSame(204);

        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $entities->clear();
        $kept = $entities->getRepository(DiscographyVersion::class)->findAll();
        self::assertCount(1, $kept);
        self::assertNull($kept[0]->getAccount());
    }
}
