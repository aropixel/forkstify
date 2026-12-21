<?php

namespace App\Command;

use App\Account\AccountDeletion;
use App\Mail\Mails;
use App\Repository\AccountRepository;
use Psr\Clock\ClockInterface;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

/**
 * 0043: an account none of whose computers has synced for a year is
 * deleted, after an email warning a month before. Run it once a day.
 */
// every day, at 04:40
#[AsPeriodicTask('1 day', from: '04:40')]
#[AsCommand('app:accounts:inactive', 'Warn the accounts left for eleven months, delete those left for a year')]
final class InactiveAccountsCommand
{
    public const WARN_AFTER = '-11 months';
    public const NOTICE = '+1 month';

    public function __construct(
        private readonly AccountRepository $accounts,
        private readonly AccountDeletion $deletion,
        private readonly Mails $mails,
        private readonly ClockInterface $clock,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        $now = \DateTimeImmutable::createFromInterface($this->clock->now());
        $warned = $deleted = 0;

        // deleted: warned a month ago at least, and still left alone since
        foreach ($this->accounts->warnedBefore($now->modify('-1 month')) as $account) {
            $this->deletion->delete($account);
            ++$deleted;
        }

        foreach ($this->accounts->leftSince($now->modify(self::WARN_AFTER)) as $account) {
            // a year after the last sync, and never less than a month after the email
            $deletion = max($account->lastActivity()->modify('+1 year'), $now->modify(self::NOTICE));
            $this->mails->inactivityWarning($account, $deletion);
            $account->warnedOfInactivity($now);
            $this->accounts->getEntityManager()->flush();
            ++$warned;
        }

        $io->success(\sprintf('%d warned, %d deleted.', $warned, $deleted));

        return 0;
    }
}
