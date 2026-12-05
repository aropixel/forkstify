<?php

namespace App\Tests\Discography;

use App\Discography\ReferenceArchive;
use App\Discography\SharedDiscographies;
use App\Entity\Account;
use App\Entity\Discography;
use App\Entity\DiscographyVersion;
use App\Tests\ServiceTestCase;
use Doctrine\ORM\EntityManagerInterface;

final class ReferenceTest extends ServiceTestCase
{
    private const C1 = '1111111111111111111111111111111111111111';
    private const C2 = '2222222222222222222222222222222222222222';

    private SharedDiscographies $shared;
    private EntityManagerInterface $entities;
    private Account $account;

    protected function setUp(): void
    {
        parent::setUp();
        $this->shared = static::getContainer()->get(SharedDiscographies::class);
        $this->entities = static::getContainer()->get(EntityManagerInterface::class);
        $this->account = new Account('a@example.org');
        $this->entities->persist($this->account);
        $this->entities->flush();
    }

    public function testTheArchiveGivesTheDiscographiesOnly(): void
    {
        $dir = sys_get_temp_dir().'/reference-'.bin2hex(random_bytes(4));
        mkdir($dir);
        $tar = new \PharData($dir.'/r.tar');
        $tar->addFromString('forkstify-catalog-abc/discography/arno.toml', Files::one());
        $tar->addFromString('forkstify-catalog-abc/cards/arno.toml', 'a card');
        $tar->addFromString('forkstify-catalog-abc/discography/deeper/x.toml', 'deeper');
        $tar->compress(\Phar::GZ);

        self::assertSame(['arno' => Files::one()], iterator_to_array(ReferenceArchive::read($dir.'/r.tar.gz')));
    }

    public function testTheReferenceBringsANewDiscography(): void
    {
        self::assertTrue($this->take(Files::one(), self::C1));
        self::assertSame(Files::one(), $this->current()->getContent());
        self::assertSame(DiscographyVersion::FROM_REFERENCE, $this->current()->getSource());
        self::assertFalse($this->take(Files::one(), self::C2), 'unchanged in the reference');
    }

    public function testAFileTheReferenceDidNotTouchKeepsTheServicesAdditions(): void
    {
        $this->take(Files::one(), self::C1);
        $this->submit(Files::two(), $this->current()->getId());

        self::assertFalse($this->take(Files::one(), self::C2));
        self::assertSame(Files::two(), $this->current()->getContent());
    }

    public function testAFileChangedInTheReferenceWins(): void
    {
        $this->take(Files::one(), self::C1);
        $this->submit(Files::two(), $this->current()->getId());
        $held = $this->submit(Files::renamed(), $this->current()->getId());
        self::assertSame('pending', $held['status']);

        // the reference merged the correction
        self::assertTrue($this->take(Files::renamed(), self::C2));
        self::assertSame(Files::renamed(), $this->current()->getContent());
        $this->entities->refresh($held['version']);
        self::assertSame(DiscographyVersion::SUPERSEDED, $held['version']->getStatus());
    }

    public function testWhatTheServiceProposedComesBackIdentical(): void
    {
        $this->submit(Files::one(), 0);
        $sent = $this->current();

        self::assertTrue($this->take(Files::one(), self::C1));
        self::assertSame($sent->getId(), $this->current()->getId(), 'nothing new in the feed');
        self::assertSame(self::C1, $this->current()->getReferenceCommit());
    }

    private function take(string $content, string $commit): bool
    {
        $changed = $this->shared->takeFromReference('arno', $content, $commit);
        $this->entities->flush();

        return $changed;
    }

    /** @return array{status: string, version: ?DiscographyVersion} */
    private function submit(string $content, int $base): array
    {
        return $this->entities->wrapInTransaction(fn () => $this->shared->submit('arno', $base, $content, $this->account));
    }

    private function current(): DiscographyVersion
    {
        return $this->entities->find(Discography::class, 'arno')->getCurrent();
    }
}
