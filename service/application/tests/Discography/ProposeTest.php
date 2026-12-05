<?php

namespace App\Tests\Discography;

use App\Discography\SharedDiscographies;
use App\Entity\Account;
use App\Entity\DiscographyVersion;
use App\Entity\Proposal;
use App\Tests\ServiceTestCase;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Component\Console\Tester\CommandTester;

final class ProposeTest extends ServiceTestCase
{
    private EntityManagerInterface $entities;
    private Account $account;

    protected function setUp(): void
    {
        parent::setUp();
        $this->entities = static::getContainer()->get(EntityManagerInterface::class);
        $this->account = new Account('a@example.org');
        $this->entities->persist($this->account);
        $this->entities->flush();
    }

    public function testNothingIsProposedBelowFifty(): void
    {
        $this->send(49);
        self::assertStringContainsString('49 discographies wait', $this->propose());
        self::assertSame([], $this->github()->calls);
    }

    public function testFiftyMakeOnePullRequest(): void
    {
        $this->send(49);
        // a 50th held for the review
        $first = $this->send(1, 'zz')[0];
        $held = $this->entities->wrapInTransaction(fn () => static::getContainer()->get(SharedDiscographies::class)->submit('zz-0', $first->getId(), Files::renamed(), $this->account));
        self::assertSame('pending', $held['status']);

        self::assertStringContainsString('Pull request #7', $this->propose());

        $tree = $this->github()->to('/git/trees')[0]['body']['tree'];
        self::assertCount(50, $tree);
        self::assertContains('discography/zz-0.toml', array_column($tree, 'path'));
        self::assertSame(Files::renamed(), $tree[array_search('discography/zz-0.toml', array_column($tree, 'path'), true)]['content'], 'the latest version per artist');
        $commit = $this->github()->to('/git/commits')[0]['body'];
        self::assertSame(['base0000'], $commit['parents']);
        self::assertStringContainsString('Forkstify: discography service', $commit['message']);
        self::assertSame('refs/heads/service/discographies-abcdef1', $this->github()->to('/git/refs')[0]['body']['ref']);
        $pull = $this->github()->to('/pulls')[0]['body'];
        self::assertSame('service/discographies-abcdef1', $pull['head']);
        self::assertStringContainsString('`zz-0`', $pull['body']);
        self::assertStringNotContainsString('a@example.org', $pull['body'].json_encode($tree));

        // while it is open, nothing more
        $this->send(60, 'more');
        self::assertStringContainsString('still open', $this->propose());
        self::assertCount(1, $this->github()->to('/pulls'));
    }

    public function testAPullRequestClosedUnmergedRejectsWhatWasHeld(): void
    {
        $versions = $this->send(50);
        $held = $this->entities->wrapInTransaction(fn () => static::getContainer()->get(SharedDiscographies::class)->submit('a-0', $versions[0]->getId(), Files::renamed(), $this->account));
        $this->propose();

        $this->github()->pull = ['state' => 'closed', 'merged' => false];
        self::assertStringContainsString('was closed', $this->propose());

        $this->entities->clear();
        self::assertSame(DiscographyVersion::REJECTED, $this->entities->find(DiscographyVersion::class, $held['version']->getId())->getStatus());
        self::assertSame(Proposal::CLOSED, $this->entities->getRepository(Proposal::class)->findAll()[0]->getState());
    }

    public function testAMergedPullRequestLeavesTheRestToTheReferencesPull(): void
    {
        $this->send(50);
        $this->propose();
        $this->github()->pull = ['state' => 'closed', 'merged' => true];
        self::assertStringContainsString('was merged', $this->propose());
        self::assertStringContainsString('0 discographies wait', $this->propose());
    }

    public function testAForkPushesItsBranchAndProposesFromIt(): void
    {
        $_SERVER['REFERENCE_PROPOSE_FROM'] = $_ENV['REFERENCE_PROPOSE_FROM'] = 'someone/catalog';
        try {
            self::ensureKernelShutdown();
            $this->setUp();
            $this->send(50);
            $this->propose();

            self::assertCount(1, $this->github()->to('/repos/someone/catalog/merge-upstream'));
            self::assertCount(1, $this->github()->to('/repos/someone/catalog/git/refs'));
            $pull = $this->github()->to('/repos/example/catalog/pulls')[0]['body'];
            self::assertSame('someone:service/discographies-abcdef1', $pull['head']);
        } finally {
            $_SERVER['REFERENCE_PROPOSE_FROM'] = $_ENV['REFERENCE_PROPOSE_FROM'] = '';
        }
    }

    /** @return list<DiscographyVersion> */
    private function send(int $count, string $prefix = 'a'): array
    {
        $shared = static::getContainer()->get(SharedDiscographies::class);

        return $this->entities->wrapInTransaction(function () use ($shared, $count, $prefix): array {
            $sent = [];
            for ($i = 0; $i < $count; ++$i) {
                $sent[] = $shared->submit($prefix.'-'.$i, 0, Files::one(), $this->account)['version'];
            }

            return $sent;
        });
    }

    private function propose(): string
    {
        $tester = new CommandTester((new Application(self::$kernel))->find('app:reference:propose'));
        $tester->execute([]);

        return preg_replace('~\s+~', ' ', $tester->getDisplay());
    }

    private function github(): GitHubMock
    {
        return static::getContainer()->get(GitHubMock::class);
    }
}
