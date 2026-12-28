<?php

namespace App\Tests\Discography;

use App\Discography\DiscographyFile;
use App\Discography\InvalidDiscography;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class DiscographyFileTest extends TestCase
{
    public function testAFileOfTheFormatReads(): void
    {
        $file = DiscographyFile::read(Files::two());
        self::assertSame([Files::ARTIST], $file->artists);
        self::assertCount(2, $file->releases);
    }

    /** @return iterable<string, array{string}> */
    public static function broken(): iterable
    {
        yield 'not TOML' => ['format = = 1'];
        yield 'another format' => ["format = 2\n"];
        yield 'by_hand that is no boolean' => [str_replace('type = "album"', "type = \"album\"\nby_hand = \"yes\"", Files::one())];
        yield 'a field the format does not have' => [str_replace('type = "album"', "type = \"album\"\nlabel = \"PIAS\"", Files::one())];
        yield 'an MBID that is not one' => [str_replace('f12faeb2-4971-357e-bf29-70b1ca374caf', 'nope', Files::one())];
        yield 'a type the format does not have' => [str_replace('"album"', '"live"', Files::one())];
        yield 'a date that is not one' => [str_replace('"1986"', '"spring 1986"', Files::one())];
        yield 'a date that is not text' => [str_replace('"1986"', '1986-01-01', Files::one())];
        yield 'an empty title' => [str_replace('title = "Arno"', 'title = " "', Files::one())];
        yield 'a release twice' => [Files::one().Files::release('f12faeb2-4971-357e-bf29-70b1ca374caf')];
        yield 'a track numbered 0' => [str_replace('n = 1,', 'n = 0,', Files::one())];
        yield 'a spotify id that is not one' => [str_replace('date = "1986"', "date = \"1986\"\nspotify = \"x\"", Files::one())];
    }

    #[DataProvider('broken')]
    public function testWhatTheFormatDoesNotSayIsRefused(string $content): void
    {
        $this->expectException(InvalidDiscography::class);
        DiscographyFile::read($content);
    }

    public function testAddingAReleaseOrAProjectKeepsTheFileWhole(): void
    {
        $one = DiscographyFile::read(Files::one());
        self::assertTrue($one->isKeptWhole(DiscographyFile::read(Files::two())));
        self::assertTrue($one->isKeptWhole(DiscographyFile::read(str_replace('"'.Files::ARTIST.'"', '"'.Files::ARTIST.'", "'.Files::PROJECT.'"', Files::one()))));
        // the same data written otherwise
        self::assertTrue($one->isKeptWhole(DiscographyFile::read("# harvested again\n".Files::one())));
    }

    public function testChangingOrRemovingDoesNot(): void
    {
        $two = DiscographyFile::read(Files::two());
        self::assertFalse($two->isKeptWhole(DiscographyFile::read(Files::one())));
        self::assertFalse(DiscographyFile::read(Files::one())->isKeptWhole(DiscographyFile::read(Files::renamed())));
        self::assertFalse(DiscographyFile::read(Files::one())->isKeptWhole(DiscographyFile::read(str_replace('"'.Files::ARTIST.'"', '"'.Files::PROJECT.'"', Files::one()))));
    }
}
