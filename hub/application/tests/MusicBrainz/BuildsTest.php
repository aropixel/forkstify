<?php

namespace App\Tests\MusicBrainz;

use App\MusicBrainz\Builds;
use PHPUnit\Framework\TestCase;
use Symfony\Component\HttpClient\MockHttpClient;
use Symfony\Component\HttpClient\Response\MockResponse;

/** The MusicBrainz files fetched from the workflow's releases (0091, 0093). */
final class BuildsTest extends TestCase
{
    private string $root;
    /** @var array<string, string> the files GitHub serves, by address */
    private array $served = [];
    private array $releases = [];

    protected function setUp(): void
    {
        $this->root = sys_get_temp_dir().'/mb-'.bin2hex(random_bytes(4));
        mkdir($this->root);
    }

    protected function tearDown(): void
    {
        exec('rm -rf '.escapeshellarg($this->root));
    }

    public function testTheNewestBuildIsFoundAmongTheReleases(): void
    {
        $this->publish('20261209');
        $this->publish('20261216');
        $this->releases[] = ['tag_name' => 'v0.3.0', 'assets' => []];

        self::assertSame('20261216', $this->builds()->published()['build']);
    }

    public function testABuildIsUnpackedThenAnnounced(): void
    {
        $assets = $this->publish('20261216', changes: true);
        $builds = $this->builds();
        $builds->install('20261216', $assets);

        $dir = $this->root.'/public/mb';
        self::assertSame('{"id":"abcd"}', gzdecode(file_get_contents("$dir/20261216/artist/abcd.json.gz")));
        self::assertFileExists("$dir/20261216/discography/abcd.json.gz");
        self::assertFileExists("$dir/20261216/manifest.tsv.gz");
        self::assertFileExists("$dir/changes/20261216.json");
        self::assertSame(['build' => '20261216', 'builds' => ['20261216'], 'changes' => ['20261216']], json_decode(file_get_contents("$dir/latest.json"), true));
        self::assertSame('20261216', $builds->current());
        self::assertSame([], glob($this->root.'/var/mb/*'), 'nothing left behind');
    }

    public function testABadChecksumInstallsNothing(): void
    {
        $assets = $this->publish('20261216');
        $this->served[$assets['name.tar']] = 'tampered';
        try {
            $this->builds()->install('20261216', $assets);
            self::fail('a tampered asset was taken');
        } catch (\RuntimeException $error) {
            self::assertStringContainsString('name.tar', $error->getMessage());
        }
        self::assertDirectoryDoesNotExist($this->root.'/public/mb/20261216');
        self::assertFileDoesNotExist($this->root.'/public/mb/latest.json');
    }

    public function testABuildPublishedAgainUnderItsNameIsFetchedAgain(): void
    {
        $builds = $this->builds();
        $published = ['build' => '20261216', 'assets' => $this->publish('20261216')];
        self::assertFalse($builds->served($published));
        $builds->install('20261216', $published['assets']);
        self::assertTrue($builds->served($published));

        // the workflow's force: the same name, other files
        $this->served[$published['assets']['SHA256SUMS']] = 'other sums';
        self::assertFalse($builds->served($published));
        self::assertTrue($builds->served(['build' => '20261209', 'assets' => []]), 'an older build is never taken');
    }

    public function testTwoBuildsAreKept(): void
    {
        $builds = $this->builds();
        foreach (['20261202', '20261209', '20261216'] as $build) {
            $builds->install($build, $this->publish($build));
        }
        $dir = $this->root.'/public/mb';
        self::assertDirectoryDoesNotExist("$dir/20261202");
        self::assertDirectoryExists("$dir/20261209");
        self::assertSame(['20261216', '20261209'], json_decode(file_get_contents("$dir/latest.json"), true)['builds']);
    }

    private function builds(): Builds
    {
        $http = new MockHttpClient(function (string $method, string $url): MockResponse {
            if (str_contains($url, 'api.github.com')) {
                return new MockResponse(json_encode($this->releases));
            }

            return new MockResponse($this->served[$url] ?? throw new \LogicException("Unexpected $url"));
        });

        return new Builds($http, 'example/forkstify', $this->root.'/public/mb', $this->root.'/var/mb');
    }

    /** @return array<string, string> the build's assets, by name */
    private function publish(string $build, bool $changes = false): array
    {
        $work = $this->root."/work-$build";
        mkdir($work);
        $files = [];
        foreach (['artist', 'name', 'spotify', 'discography'] as $kind) {
            $tar = new \PharData("$work/$kind.tar");
            $tar->addFromString("$kind/abcd.json.gz", gzencode('{"id":"abcd"}'));
            $files["$kind.tar"] = file_get_contents("$work/$kind.tar");
        }
        $files['manifest.tsv.gz'] = gzencode("# forkstify mb $build\n");
        if ($changes) {
            $files['changes.json'] = '{"from":"20261209","to":"'.$build.'"}';
        }
        $sums = '';
        foreach ($files as $name => $content) {
            $sums .= hash('sha256', $content)."  $name\n";
        }
        $files['SHA256SUMS'] = $sums;

        $assets = [];
        foreach ($files as $name => $content) {
            $url = "https://github.com/example/forkstify/releases/download/mb-$build/$name";
            $this->served[$url] = $content;
            $assets[$name] = $url;
        }
        $this->releases[] = [
            'tag_name' => "mb-$build",
            'assets' => array_map(static fn (string $n, string $u): array => ['name' => $n, 'browser_download_url' => $u], array_keys($assets), $assets),
        ];

        return $assets;
    }
}
