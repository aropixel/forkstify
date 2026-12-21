<?php

namespace App\Command;

use App\Catalog\Fork;
use App\Catalog\ForkUnreadable;
use App\Repository\AccountRepository;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

/**
 * Reads every light account's repository again (0076, 1): run once a
 * day. A repository that moved keeps its account alive (0043).
 */
// every day, at 04:10
#[AsPeriodicTask('1 day', from: '04:10')]
#[AsCommand(name: 'app:forks:read', description: 'Read the light accounts’ public repositories again.')]
final class ForksReadCommand
{
    public function __construct(
        private readonly AccountRepository $accounts,
        private readonly Fork $fork,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        $read = $failed = 0;
        foreach ($this->accounts->createQueryBuilder('a')->where('a.fork IS NOT NULL')->getQuery()->toIterable() as $account) {
            try {
                $this->fork->read($account);
                ++$read;
            } catch (ForkUnreadable $problem) {
                $io->warning(\sprintf('%s: %s', $account->getFork(), $problem->getMessage()));
                ++$failed;
            }
            $this->accounts->getEntityManager()->flush();
        }
        $io->success(\sprintf('%d read, %d not.', $read, $failed));

        return 0;
    }
}
