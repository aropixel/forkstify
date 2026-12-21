<?php

namespace App\Tests\Catalog;

use Symfony\Component\HttpClient\Response\MockResponse;

/** A forge's archive of a repository, built from $files, recording every call. */
final class ForkMock
{
    /** @var array<string, string> the repository's files, by path */
    public array $files = [];

    public int $status = 200;

    /** @var list<string> */
    public array $calls = [];

    public function __invoke(string $method, string $url): MockResponse
    {
        $this->calls[] = $url;
        if (200 !== $this->status) {
            return new MockResponse('Not Found', ['http_code' => $this->status]);
        }

        return new MockResponse(self::archive($this->files));
    }

    /** @param array<string, string> $files */
    public static function archive(array $files): string
    {
        $dir = sys_get_temp_dir().'/fork-'.bin2hex(random_bytes(4));
        mkdir($dir);
        $tar = new \PharData($dir.'/catalog.tar');
        $tar->addFromString('catalog-HEAD/README.md', "# my catalog\n");
        foreach ($files as $path => $content) {
            $tar->addFromString('catalog-HEAD/'.$path, $content);
        }
        $tar->compress(\Phar::GZ);
        $bytes = (string) file_get_contents($dir.'/catalog.tar.gz');
        unset($tar);
        array_map(unlink(...), glob($dir.'/*') ?: []);
        rmdir($dir);

        return $bytes;
    }
}
