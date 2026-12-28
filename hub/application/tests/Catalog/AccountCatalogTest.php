<?php

namespace App\Tests\Catalog;

use App\Catalog\AccountCatalog;
use App\Catalog\Card;
use App\Catalog\ReferenceCards;
use App\Discography\ReferenceArchive;
use PHPUnit\Framework\TestCase;

/** An account's catalog composed as the core composes it (0079, 1). */
final class AccountCatalogTest extends TestCase
{
    private const TODAY = '2026-12-20';

    private static function card(string $name, array $tags = [], array $links = []): array
    {
        $text = "format = 1\nname = \"$name\"\nmbid = \"x\"\ntags = [".implode(', ', array_map(static fn ($t) => "\"$t\"", $tags))."]\nlinks = [\n";
        foreach ($links as [$to, $type]) {
            $text .= "  { to = \"$to\", type = \"$type\" },\n";
        }

        return Card::parse($text."]\n");
    }

    /** @return array<string, array<string, mixed>> */
    private static function reference(): array
    {
        return [
            'portishead' => self::card('Portishead', ['trip-hop', 'uk', '90s'], [['massive-attack', 'similar'], ['beth-gibbons', 'member'], ['tricky', 'scene']]),
            'massive-attack' => self::card('Massive Attack', ['trip-hop', 'uk'], [['portishead', 'similar'], ['tricky', 'member']]),
            'beth-gibbons' => self::card('Beth Gibbons', ['folk']),
            'tricky' => self::card('Tricky', ['trip-hop']),
            'air' => self::card('Air', ['electronic', 'fr']),
        ];
    }

    private static function compose(array $files): \App\Catalog\Catalog
    {
        return AccountCatalog::compose(self::reference(), ReferenceCards::PROXIMITIES, $files, new \DateTimeImmutable(self::TODAY));
    }

    public function testOnlyTheArtistsAddedAndNotExcluded(): void
    {
        $catalog = self::compose([
            'learned/artists/portishead.toml' => "plays = 5.0\nlast = \"2026-12-20\"\nadded = true\n",
            'learned/artists/massive-attack.toml' => "plays = 0.0\nadded = true\n",
            'learned/artists/tricky.toml' => "plays = 3.0\nadded = true\nblacklisted = true\n",
            'learned/artists/air.toml' => "plays = 9.0\n",
            'learned/artists/nobody.toml' => "added = true\n",
        ]);
        self::assertSame(['massive-attack', 'portishead'], array_keys($catalog->artists));
        self::assertSame(0.5, $catalog->artists['portishead']['familiarity']);
        self::assertSame(3, $catalog->artists['portishead']['of5']);
        // one link per pair, the excluded artist's gone
        self::assertSame([['massive-attack', 'portishead', 4, 'similar']], array_map(static fn ($l) => [$l['a'], $l['b'], $l['strength'], $l['how']], $catalog->links));
        self::assertSame(['artists' => 2, 'links' => 1, 'mine' => 0], $catalog->counts());
        // countries and decades are not tastes
        self::assertSame(['trip-hop' => 2], $catalog->tags());
    }

    public function testMyLinksWinOverThePatchesWhichWinOverTheCards(): void
    {
        $added = "added = true\n";
        $catalog = self::compose([
            'learned/artists/portishead.toml' => $added."\n[links.massive-attack]\nstrength = 2\nwhy = [\"the same smoke\"]\n\n[links.beth-gibbons]\nremoved = true\n",
            'learned/artists/massive-attack.toml' => $added,
            'learned/artists/beth-gibbons.toml' => $added,
            'learned/artists/tricky.toml' => $added,
            'learned/artists/air.toml' => $added."\n[connections]\ntricky = 3\n",
            'learned/patches/bristol.toml' => "format = 1\nname = \"Bristol\"\nkind = \"scene\"\nby = \"someone\"\nversion = 1\n\n[artists]\nportishead = \"a\"\ntricky = \"b\"\nmassive-attack = \"c\"\n\n"
                ."[[links]]\nfrom = \"tricky\"\nto = \"portishead\"\nstrength = 5\nhow = \"scene\"\n\n[[links]]\nfrom = \"massive-attack\"\nto = \"tricky\"\nremoved = true\n\n[applied]\norder = 1\nfollow = true\nsource = \"reference\"\n",
        ]);
        $pairs = [];
        foreach ($catalog->links as $l) {
            $pairs[$l['a'].' '.$l['b']] = [$l['strength'], $l['how'], $l['mine'], $l['patch']];
        }
        self::assertSame([
            'air tricky' => [3, 'mine', true, null],                   // a connection of before
            'massive-attack portishead' => [2, 'mine', true, null],    // mine over the cards
            'portishead tricky' => [5, 'scene', false, 'Bristol'],     // the patch over the card
        ], $pairs);
        self::assertSame(['the same smoke'], $catalog->linksOf('massive-attack')[0]['why']);
        self::assertSame(['artists' => 5, 'links' => 3, 'mine' => 2], $catalog->counts());
    }

    public function testACardChangedOrMadeHere(): void
    {
        $catalog = self::compose([
            'cards/air.toml' => "format = 1\nname = \"AIR\"\nmbid = \"x\"\nlinks = [{ to = \"portishead\", type = \"influence\" }]\n",
            'cards/odezenne.toml' => "format = 1\nname = \"Odezenne\"\nmbid = \"y\"\n",
            'cards/broken.toml' => 'not = [toml',
            'learned/artists/air.toml' => "added = true\n",
            'learned/artists/odezenne.toml' => "added = true\n",
            'learned/artists/portishead.toml' => "added = true\n",
        ]);
        self::assertSame('changed', $catalog->artists['air']['card']);
        self::assertSame('AIR', $catalog->artists['air']['name']);
        self::assertSame('made', $catalog->artists['odezenne']['card']);
        self::assertSame('reference', $catalog->artists['portishead']['card']);
        self::assertSame(2, $catalog->links[0]['strength'], 'influence, from the grid');
    }

    public function testTheReferenceKeptFromItsArchive(): void
    {
        $dir = sys_get_temp_dir().'/reference-'.bin2hex(random_bytes(4));
        mkdir($dir);
        $tar = new \PharData($dir.'/r.tar');
        $tar->addFromString('catalog-abc/catalog.toml', "format = 1\n[proximity]\nsimilar = 5\n");
        $tar->addFromString('catalog-abc/cards/air.toml', "format = 1\nname = \"Air\"\nmbid = \"x\"\n");
        $tar->addFromString('catalog-abc/patches/bristol.toml', 'a patch');
        $tar->addFromString('catalog-abc/vectors/vectors.jsonl', '{}');
        $tar->compress(\Phar::GZ);

        $cards = new ReferenceCards($dir.'/catalog.json');
        self::assertSame(1, $cards->keep('abc', ReferenceArchive::readAll($dir.'/r.tar.gz')));
        $again = new ReferenceCards($dir.'/catalog.json');
        self::assertSame('abc', $again->commit());
        self::assertSame('Air', $again->cards()['air']['name']);
        self::assertSame(5, $again->proximities()['similar']);
        self::assertSame(2, $again->proximities()['influence']);
        self::assertSame(['bristol' => 'a patch'], $again->patches());
    }

    public function testTheLastLikedAndTheDayOfALink(): void
    {
        $catalog = self::compose([
            'learned/artists/air.toml' => "added = true\n\n[albums.Old]\nliked = true\n\n[albums.First]\nliked = true\nliked_on = \"2026-11-01\"\n\n[links.tricky]\nstrength = 3\nadded_on = \"2026-12-01\"\n",
            'learned/artists/tricky.toml' => "added = true\n\n[albums.Last]\nliked = true\nliked_on = \"2026-12-02\"\n",
        ]);
        self::assertSame(['Last', 'First', 'Old'], array_column($catalog->albums, 'title'));
        self::assertSame(['2026-12-01'], array_column($catalog->links, 'on'));
    }
}
