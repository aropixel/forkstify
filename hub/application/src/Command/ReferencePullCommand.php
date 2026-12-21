<?php

namespace App\Command;

use App\Catalog\ReferenceCards;
use App\Discography\InvalidDiscography;
use App\Discography\ReferenceArchive;
use App\Discography\SharedDiscographies;
use App\Entity\ReferenceState;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

/**
 * Follows the reference down (0041, 1; 0044, 4). Run it on a schedule:
 * it does nothing while the reference has not moved.
 */
// every hour, at :05 (the schedule: config/packages/scheduler.yaml)
#[AsPeriodicTask('1 hour', from: '00:05')]
#[AsCommand('app:reference:pull', "Take in the reference catalog's discographies and keep its cards, if it moved")]
final class ReferencePullCommand
{
    private const BATCH = 100;

    public function __construct(
        private readonly ReferenceArchive $reference,
        private readonly SharedDiscographies $shared,
        private readonly EntityManagerInterface $entities,
        private readonly ReferenceCards $cards,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        $commit = $this->reference->lastCommit();
        $state = $this->entities->find(ReferenceState::class, 1);
        if ($state?->getCommit() === $commit && $this->cards->commit() === $commit) {
            $io->note(\sprintf('The reference is still at %s.', substr($commit, 0, 7)));

            return 0;
        }

        // one download: the discographies taken in, the cards kept for the
        // profiles (0079, 1)
        $files = [];
        $read = $changed = 0;
        foreach ($this->reference->files($commit) as $path => $content) {
            if (!str_starts_with($path, 'discography/')) {
                $files[$path] = $content;
                continue;
            }
            $slug = substr($path, 12, -5);
            ++$read;
            try {
                $changed += (int) $this->shared->takeFromReference($slug, $content, $commit);
            } catch (InvalidDiscography $error) {
                // the catalog's CI should have caught it: leave the hub's as it is
                $io->warning(\sprintf('%s: %s', $slug, $error->getMessage()));
            }
            if (0 === $read % self::BATCH) {
                $this->entities->flush();
                $this->entities->clear();
            }
        }

        $cards = $this->cards->keep($commit, $files);

        $state = $this->entities->find(ReferenceState::class, 1);
        if (null === $state) {
            $this->entities->persist(new ReferenceState($commit));
        } else {
            $state->took($commit);
        }
        $this->entities->flush();
        $io->success(\sprintf('Reference at %s: %d discographies read, %d taken in; %d cards kept.', substr($commit, 0, 7), $read, $changed, $cards));

        return 0;
    }
}
