<?php

namespace App\Tests;

use App\Entity\Account;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Console\Application;
use Symfony\Component\Clock\Test\ClockSensitiveTrait;
use Symfony\Component\Console\Tester\CommandTester;

final class AccountLifeTest extends ServiceTestCase
{
    use ClockSensitiveTrait;

    public function testAnAccountLeftElevenMonthsIsWarnedThenDeletedAMonthLater(): void
    {
        $start = new \DateTimeImmutable();
        $token = $this->signUpAndAuthorize()['access_token'];
        $this->api('GET', '/v1/me', $token);
        $sent = \count(self::getMailerMessages());

        static::mockTime($start->modify('+10 months'));
        $this->inactive();
        self::assertCount($sent, self::getMailerMessages(), 'too early');

        static::mockTime($start->modify('+11 months +1 day'));
        $this->inactive();
        $messages = self::getMailerMessages();
        self::assertCount($sent + 1, $messages);
        self::assertStringStartsWith('Your forkstify account will be deleted on', (string) end($messages)->getSubject());
        $this->inactive();
        self::assertCount($sent + 1, self::getMailerMessages(), 'warned once');

        static::mockTime($start->modify('+12 months +2 days'));
        $this->inactive();
        self::assertNull($this->account());
    }

    public function testASyncAfterTheWarningKeepsTheAccount(): void
    {
        $start = new \DateTimeImmutable();
        $token = $this->signUpAndAuthorize()['access_token'];

        static::mockTime($start->modify('+11 months +1 day'));
        $this->inactive();
        self::assertNotNull($this->account()->getInactivityWarnedAt());

        // the machine comes back: a refresh token lasts a quarter, so the app signs in again
        $token = $this->signUpAndAuthorize('listener@example.org', 'Desk', signUp: false)['access_token'];
        $this->api('GET', '/v1/me', $token);
        self::assertResponseIsSuccessful();
        self::assertNull($this->account()->getInactivityWarnedAt());

        static::mockTime($start->modify('+12 months +2 days'));
        $this->inactive();
        self::assertNotNull($this->account());
    }

    private function inactive(): void
    {
        $tester = new CommandTester((new Application(self::$kernel))->find('app:accounts:inactive'));
        self::assertSame(0, $tester->execute([]));
    }

    private function account(): ?Account
    {
        $entities = static::getContainer()->get(EntityManagerInterface::class);
        $entities->clear();

        return $entities->getRepository(Account::class)->findOneBy(['email' => 'listener@example.org']);
    }
}
