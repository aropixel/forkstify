<?php

namespace App\Command;

use App\Discography\InvalidDiscography;
use App\Discography\ReferenceArchive;
use App\Discography\SharedDiscographies;
use App\Entity\ReferenceState;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;

/**
 * Follows the reference down (0041, 1; 0044, 4). Run it on a schedule:
 * it does nothing while the reference has not moved.
 */
#[AsCommand('app:reference:pull', "Take in the reference catalog's discographies, if it moved")]
final class ReferencePullCommand
{
    private const BATCH = 100;

    public function __construct(
        private readonly ReferenceArchive $reference,
        private readonly SharedDiscographies $shared,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        $commit = $this->reference->lastCommit();
        $state = $this->entities->find(ReferenceState::class, 1);
        if ($state?->getCommit() === $commit) {
            $io->note(\sprintf('The reference is still at %s.', substr($commit, 0, 7)));

            return 0;
        }

        $read = $changed = 0;
        foreach ($this->reference->discographies($commit) as $slug => $content) {
            ++$read;
            try {
                $changed += (int) $this->shared->takeFromReference($slug, $content, $commit);
            } catch (InvalidDiscography $error) {
                // the catalog's CI should have caught it: leave the service's as it is
                $io->warning(\sprintf('%s: %s', $slug, $error->getMessage()));
            }
            if (0 === $read % self::BATCH) {
                $this->entities->flush();
                $this->entities->clear();
            }
        }

        $state = $this->entities->find(ReferenceState::class, 1);
        if (null === $state) {
            $this->entities->persist(new ReferenceState($commit));
        } else {
            $state->took($commit);
        }
        $this->entities->flush();
        $io->success(\sprintf('Reference at %s: %d discographies read, %d taken in.', substr($commit, 0, 7), $read, $changed));

        return 0;
    }
}
