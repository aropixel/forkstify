<?php

namespace App\Tests;

use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Bundle\FrameworkBundle\Test\KernelTestCase;
use Symfony\Component\Console\Tester\CommandTester;

/** The hub's scheduled commands, all on the one schedule a worker runs (0082). */
final class ScheduleTest extends KernelTestCase
{
    public function testTheFiveCommandsAreScheduled(): void
    {
        $console = new Application(self::bootKernel());
        $tester = new CommandTester($console->find('debug:scheduler'));
        $tester->execute(['schedule' => ['default']]);
        $output = $tester->getDisplay();

        foreach ([
            'app:reference:pull' => 'every 1 hour',
            'app:reference:propose' => 'every 1 hour',
            'app:forks:read' => 'every 1 day',
            'app:accounts:inactive' => 'every 1 day',
            'app:mb:fetch' => 'every 6 hours',
        ] as $command => $trigger) {
            self::assertMatchesRegularExpression('/'.preg_quote($trigger, '/').'\s+\S+RunCommandMessage \('.preg_quote($command, '/').'\)/', $output);
        }
    }
}
