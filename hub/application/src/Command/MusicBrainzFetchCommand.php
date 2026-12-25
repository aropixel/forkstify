<?php

namespace App\Command;

use App\MusicBrainz\Builds;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\Scheduler\Attribute\AsPeriodicTask;

/**
 * Follows the MusicBrainz files the workflow publishes (0091, 4; 0093):
 * does nothing while no newer build is out.
 */
// every 6 hours, at :35
#[AsPeriodicTask('6 hours', from: '00:35')]
#[AsCommand('app:mb:fetch', 'Fetch the newest build of the MusicBrainz files, if it is not served yet')]
final class MusicBrainzFetchCommand
{
    public function __construct(private readonly Builds $builds)
    {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        $published = $this->builds->published();
        if (null === $published) {
            $io->note('No build of the MusicBrainz files is published.');

            return 0;
        }
        $current = $this->builds->current();
        if (null !== $current && $current >= $published['build']) {
            $io->note(\sprintf('The MusicBrainz files are at %s already.', $current));

            return 0;
        }
        $this->builds->install($published['build'], $published['assets']);
        $io->success(\sprintf('The MusicBrainz files are at %s.', $published['build']));

        return 0;
    }
}
