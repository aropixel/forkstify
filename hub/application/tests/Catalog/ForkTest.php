<?php

namespace App\Tests\Catalog;

use App\Catalog\Fork;
use App\Catalog\ForkUnreadable;
use App\Catalog\ReferenceCards;
use App\Entity\Account;
use PHPUnit\Framework\TestCase;
use Symfony\Component\Clock\MockClock;
use Symfony\Component\HttpClient\MockHttpClient;
use Symfony\Component\HttpClient\Response\MockResponse;

/** A light account's repository (0076, 1): its address, its archive, its files. */
final class ForkTest extends TestCase
{
    private string $dir;

    protected function setUp(): void
    {
        $this->dir = sys_get_temp_dir().'/forks-'.bin2hex(random_bytes(4));
        mkdir($this->dir);
    }

    protected function tearDown(): void
    {
        foreach (new \RecursiveIteratorIterator(new \RecursiveDirectoryIterator($this->dir, \FilesystemIterator::SKIP_DOTS), \RecursiveIteratorIterator::CHILD_FIRST) as $f) {
            $f->isDir() ? rmdir($f->getPathname()) : unlink($f->getPathname());
        }
        rmdir($this->dir);
    }

    public function testTheAddressesItReads(): void
    {
        foreach ([
            'https://github.com/kbyjoel/forkstify-catalog' => 'https://github.com/kbyjoel/forkstify-catalog',
            ' https://github.com/kbyjoel/forkstify-catalog.git/ ' => 'https://github.com/kbyjoel/forkstify-catalog',
            'git@github.com:kbyjoel/forkstify-catalog.git' => 'https://github.com/kbyjoel/forkstify-catalog',
            'https://gitlab.com/someone/my.catalog' => 'https://gitlab.com/someone/my.catalog',
            'https://codeberg.org/someone/catalog' => 'https://codeberg.org/someone/catalog',
        ] as $pasted => $kept) {
            self::assertSame($kept, Fork::address($pasted), $pasted);
        }
        foreach (['https://example.org/a/b', 'https://github.com/kbyjoel', 'https://github.com/a/b/tree/main', 'https://github.com/../b', 'github.com/a/b', ''] as $pasted) {
            self::assertNull(Fork::address($pasted), $pasted);
        }
        self::assertSame('https://codeload.github.com/a/b/tar.gz/HEAD', Fork::archive('https://github.com/a/b'));
        self::assertSame('https://gitlab.com/a/b/-/archive/HEAD/b-HEAD.tar.gz', Fork::archive('https://gitlab.com/a/b'));
        self::assertSame('https://codeberg.org/a/b/archive/HEAD.tar.gz', Fork::archive('https://codeberg.org/a/b'));
    }

    public function testItKeepsWhatIsTheFork(): void
    {
        $reference = new ReferenceCards($this->dir.'/reference.json');
        $air = "format = 1\nname = \"Air\"\nmbid = \"a-1\"\ntags = [\"french-touch\"]\n";
        $reference->keep('c0', ['cards/air.toml' => $air, 'cards/portishead.toml' => "format = 1\nname = \"Portishead\"\nmbid = \"p-1\"\n"]);
        $files = [
            'cards/air.toml' => $air, // the reference's, word for word: not its own
            'cards/portishead.toml' => "format = 1\nname = \"Portishead\"\nmbid = \"p-1\"\ntags = [\"trip-hop\"]\n", // changed
            'cards/odezenne.toml' => "format = 1\nname = \"Odezenne\"\nmbid = \"o-1\"\n", // made
            'learned/artists/air.toml' => "added = true\n",
            'learned/patches/bristol.toml' => "format = 1\nname = \"Bristol\"\n",
            'discography/air.toml' => "format = 1\n",
            'catalog.toml' => "format = 1\n",
        ];
        $account = new Account('git@example.org', 'git', 'Git');
        $account->followFork('https://github.com/someone/catalog');
        $clock = new MockClock('2026-12-21 10:00:00');
        $calls = [];
        $fork = new Fork(new MockHttpClient(static function (string $method, string $url) use (&$calls, $files): MockResponse {
            $calls[] = $url;

            return new MockResponse(ForkMock::archive($files));
        }), $reference, $clock, $this->dir.'/forks');

        self::assertSame(['cards' => 2, 'learned' => 1], $fork->read($account));
        self::assertSame(['https://codeload.github.com/someone/catalog/tar.gz/HEAD'], $calls);
        self::assertSame(['cards/odezenne.toml', 'cards/portishead.toml', 'learned/artists/air.toml', 'learned/patches/bristol.toml'], array_keys($fork->files($account)));
        // a repository that moved is a sign of life, one that did not is not
        self::assertEquals($clock->now(), $account->getLastSeenAt());
        $clock->modify('+1 day');
        $fork->read($account);
        self::assertEquals(new \DateTimeImmutable('2026-12-21 10:00:00'), $account->getLastSeenAt());
        self::assertEquals($clock->now(), $account->getForkReadAt());

        // another address: nothing read for it yet
        $account->followFork('https://github.com/someone/other');
        self::assertSame([], $fork->files($account));
        $fork->forget($account);
        self::assertSame([], glob($this->dir.'/forks/*.json'));
    }

    public function testWhatItCannotRead(): void
    {
        $reference = new ReferenceCards($this->dir.'/reference.json');
        $account = new Account('git@example.org', 'git', 'Git');
        $account->followFork('https://github.com/someone/catalog');
        foreach ([
            [new MockResponse('Not Found', ['http_code' => 404]), 'did not answer'],
            [new MockResponse(ForkMock::archive(['src/main.rs' => 'fn main() {}'])), 'no learned/artists/'],
            [new MockResponse('not gzip at all'), 'could not be opened'],
        ] as [$response, $words]) {
            $fork = new Fork(new MockHttpClient($response), $reference, new MockClock(), $this->dir.'/forks');
            try {
                $fork->read($account);
                self::fail('read');
            } catch (ForkUnreadable $problem) {
                self::assertStringContainsString($words, $problem->getMessage());
                self::assertSame($problem->getMessage(), $account->getForkProblem());
            }
        }
    }
}
