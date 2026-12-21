<?php

namespace App\Command;

use App\Discography\GitHubProposals;
use App\Entity\DiscographyVersion;
use App\Entity\Proposal;
use App\Repository\DiscographyVersionRepository;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

/**
 * Proposes the hub's discographies up to the reference (0041, 2):
 * a pull request once 50 files wait, one open at a time. Run it on a
 * schedule, after app:reference:pull.
 */
// every hour, at :15, after the pull
#[AsPeriodicTask('1 hour', from: '00:15')]
#[AsCommand('app:reference:propose', 'Open a pull request on the reference once 50 discographies wait')]
final class ReferenceProposeCommand
{
    public const THRESHOLD = 50;

    public function __construct(
        private readonly GitHubProposals $github,
        private readonly DiscographyVersionRepository $versions,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        if (!$this->github->isEnabled()) {
            $io->note('No GITHUB_TOKEN: the hub proposes nothing.');

            return 0;
        }

        $open = $this->entities->getRepository(Proposal::class)->findOneBy(['state' => Proposal::OPEN]);
        if (null !== $open) {
            $state = $this->github->state($open->getPrNumber());
            if (!$state['closed']) {
                $io->note(\sprintf('Pull request #%d is still open: %s', $open->getPrNumber(), $open->getUrl()));

                return 0;
            }
            $open->close($state['merged']);
            if (!$state['merged']) {
                // the review said no: what was held stays out (0044, 3)
                foreach ($this->versions->findBy(['proposal' => $open, 'status' => DiscographyVersion::PENDING]) as $held) {
                    $held->setStatus(DiscographyVersion::REJECTED);
                }
            }
            $this->entities->flush();
            $io->writeln(\sprintf('Pull request #%d was %s.', $open->getPrNumber(), $state['merged'] ? 'merged' : 'closed'));
        }

        $waiting = $this->versions->toPropose();
        if (\count($waiting) < self::THRESHOLD) {
            $io->note(\sprintf('%d discographies wait; a pull request takes %d.', \count($waiting), self::THRESHOLD));

            return 0;
        }

        $batch = \array_slice($waiting, 0, self::THRESHOLD, true);
        $pull = $this->github->open($batch);
        $proposal = new Proposal($pull['number'], $pull['url']);
        $this->entities->persist($proposal);
        foreach ($batch as $version) {
            $version->proposedIn($proposal);
        }
        $this->entities->flush();
        $io->success(\sprintf('Pull request #%d: %s', $pull['number'], $pull['url']));

        return 0;
    }
}
