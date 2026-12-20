<?php

namespace App\Patch;

use App\Catalog\AccountCatalog;
use App\Catalog\Catalog;
use App\Entity\Account;
use App\Entity\HostedPatch;
use Devium\Toml\Toml;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\String\Slugger\AsciiSlugger;

/**
 * Makes a patch from a profile's catalog (0075; the mockup "Website ·
 * pick from a catalog, make a patch"): the artists ticked, the links
 * ticked between them as the profile shows them, in 0069's format, with
 * the cards the reference lacks (0069, 7) — a copy, kept in the account of
 * whoever picked.
 */
class PatchMaker
{
    /** 0069, 4: a patch's `how`, never `audience`. */
    private const HOWS = ['member', 'collab', 'similar', 'family', 'scene', 'influence'];
    public const NAME_MAX = 100;
    public const DESCRIPTION_MAX = 300;

    public function __construct(
        private readonly AccountCatalog $catalogs,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    /**
     * @param list<string>               $artists the slugs ticked
     * @param list<array{string, string}> $links   the pairs ticked
     *
     * @return HostedPatch|list<string> the patch made, or why not
     */
    public function make(Account $picker, Account $from, string $name, string $kind, string $description, array $artists, array $links): HostedPatch|array
    {
        $name = trim($name);
        $description = trim($description);
        $errors = [];
        if ('' === $name) {
            $errors[] = 'Give the patch a name.';
        } elseif (mb_strlen($name) > self::NAME_MAX) {
            $errors[] = 'A patch’s name has 100 characters at most.';
        }
        if (!\in_array($kind, HostedPatch::KINDS, true)) {
            $errors[] = 'Choose what the patch is.';
        }
        if (mb_strlen($description) > self::DESCRIPTION_MAX) {
            $errors[] = 'A description has 300 characters at most.';
        }
        $catalog = $this->catalogs->of($from);
        $artists = array_values(array_unique(array_filter($artists, static fn (string $s): bool => null !== ($catalog->artists[$s]['mbid'] ?? null))));
        if ([] === $artists) {
            $errors[] = 'Tick one artist at least.';
        }
        if ([] !== $errors) {
            return $errors;
        }

        $lacking = array_intersect_key($this->catalogs->cardsTheReferenceLacks($from), array_flip($artists));
        [$content, $count] = self::text($catalog, $name, $kind, $picker->getName(), $description, $artists, $links, $lacking, $from->shows('links'));
        $patch = new HostedPatch($picker, $this->slug($picker, $name), $name, $kind, $content, \count($artists), $count, $from->getHandle());
        $this->entities->persist($patch);
        $this->entities->flush();

        return $patch;
    }

    /**
     * 0069's text: the artists by MBID, the links between two of them, then
     * the cards the reference lacks.
     *
     * @param list<string>                        $artists
     * @param list<array{string, string}>          $links
     * @param array<string, array<string, mixed>> $cards
     *
     * @return array{string, int} the text and how many links it holds
     */
    public static function text(Catalog $catalog, string $name, string $kind, string $by, string $description, array $artists, array $links, array $cards, bool $words): array
    {
        $q = static fn (string $s): string => json_encode($s, \JSON_UNESCAPED_UNICODE | \JSON_UNESCAPED_SLASHES | \JSON_THROW_ON_ERROR);
        sort($artists);
        $text = \sprintf("format = 1\nname = %s\nkind = %s\nby = %s\nversion = 1\ndescription = %s\n\n[artists]\n", $q($name), $q($kind), $q($by), $q($description));
        foreach ($artists as $slug) {
            $text .= \sprintf("%s = %s\n", $slug, $q((string) $catalog->artists[$slug]['mbid']));
        }
        $inside = array_flip($artists);
        $wanted = [];
        foreach ($links as [$a, $b]) {
            $wanted[strcmp($a, $b) < 0 ? "$a $b" : "$b $a"] = true;
        }
        $count = 0;
        foreach ($catalog->links as $link) {
            if (!isset($wanted[$link['a'].' '.$link['b']], $inside[$link['a']], $inside[$link['b']]) || 'audience' === $link['how']) {
                continue;
            }
            ++$count;
            $text .= \sprintf("\n[[links]]\nfrom = %s\nto = %s\nstrength = %d\n", $q($link['a']), $q($link['b']), max(1, min(5, $link['strength'])));
            if (\in_array($link['how'], self::HOWS, true)) {
                $text .= \sprintf("how = %s\n", $q($link['how']));
            }
            // the owner's words travel only when the owner shows them (0074)
            $why = $link['mine'] && !$words ? [] : $link['why'];
            if ([] !== $why) {
                $text .= 'why = ['.implode(', ', array_map($q, $why))."]\n";
            }
        }
        if ([] !== $cards) {
            ksort($cards);
            $text .= "\n".Toml::encode(['cards' => $cards]);
        }

        return [$text, $count];
    }

    private function slug(Account $account, string $name): string
    {
        $base = substr(trim((string) preg_replace('/-+/', '-', (new AsciiSlugger())->slug($name)->lower()->toString()), '-'), 0, 50) ?: 'patch';
        $repository = $this->entities->getRepository(HostedPatch::class);
        for ($n = 1, $slug = $base; null !== $repository->findOneBy(['account' => $account, 'slug' => $slug]); $slug = $base.'-'.++$n) {
        }

        return $slug;
    }
}
