<?php

namespace App\Controller;

use App\Catalog\AccountCatalog;
use App\Catalog\Catalog;
use App\Entity\Account;
use App\Entity\FormerHandle;
use App\Repository\AccountRepository;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

/**
 * A public profile, `/@handle` (0074; H4, after the mockup "Website · a
 * public profile, the map first"): off until its owner turns it on, each
 * part behind its own switch. Its owner sees it as visitors do, with a
 * word on top. A handle left leads to the new one for a year (0079, 4).
 */
final class ProfileController extends AbstractController
{
    private const HANDLE = '[A-Za-z0-9-]{1,40}';

    public function __construct(
        private readonly AccountRepository $accounts,
        private readonly EntityManagerInterface $entities,
        private readonly AccountCatalog $catalogs,
    ) {
    }

    #[Route('/@{handle}', name: 'profile', requirements: ['handle' => self::HANDLE], methods: ['GET'])]
    public function show(string $handle): Response
    {
        return $this->page($handle, '', function (Account $account, Catalog $catalog): Response {
            $tags = $account->shows('tastes') ? \array_slice($catalog->tags(), 0, 8, true) : [];
            $mine = $account->shows('links') ? array_values(array_filter($catalog->links, static fn (array $l): bool => $l['mine'])) : [];
            $played = $account->shows('plays') ? \array_slice($catalog->played, 0, 10, true) : [];

            return $this->render('pages/profile.html.twig', $this->common($account, $catalog) + [
                'tags' => $tags,
                'tags_max' => max([1, ...array_values($tags)]),
                'mine' => \array_slice($mine, 0, 3),
                'played' => $played,
                'albums' => $account->shows('albums') ? \array_slice($catalog->albums, 0, 12) : [],
                'map' => $account->shows('map') ? $this->map($account, $catalog) : null,
            ]);
        });
    }

    #[Route('/@{handle}/catalog', name: 'profile_catalog', requirements: ['handle' => self::HANDLE], methods: ['GET'])]
    public function catalog(string $handle): Response
    {
        return $this->page($handle, '/catalog', function (Account $account, Catalog $catalog): Response {
            if (!$account->shows('map')) {
                throw $this->createNotFoundException();
            }
            $artists = $catalog->artists;
            // the most familiar first when the familiarity is shown, else a to z
            if ($account->shows('familiarity')) {
                uasort($artists, static fn (array $x, array $y): int => $y['familiarity'] <=> $x['familiarity']);
            }

            return $this->render('pages/profile_catalog.html.twig', $this->common($account, $catalog) + ['artists' => $artists]);
        });
    }

    #[Route('/@{handle}/links', name: 'profile_links', requirements: ['handle' => self::HANDLE], methods: ['GET'])]
    public function links(string $handle): Response
    {
        return $this->page($handle, '/links', function (Account $account, Catalog $catalog): Response {
            if (!$account->shows('links')) {
                throw $this->createNotFoundException();
            }
            $mine = array_values(array_filter($catalog->links, static fn (array $l): bool => $l['mine']));
            $name = static fn (string $slug): string => mb_strtolower($catalog->artists[$slug]['name'] ?? $slug);
            usort($mine, static fn (array $x, array $y): int => [$name($x['a']), $name($x['b'])] <=> [$name($y['a']), $name($y['b'])]);

            return $this->render('pages/profile_links.html.twig', $this->common($account, $catalog) + ['mine' => $mine]);
        });
    }

    /**
     * Finds the account behind a handle and answers for it: the page, a
     * redirect from a handle left or in capitals, or why there is none.
     *
     * @param callable(Account, Catalog): Response $answer
     */
    private function page(string $handle, string $rest, callable $answer): Response
    {
        $lower = strtolower($handle);
        $account = $this->accounts->findOneBy(['handle' => $lower]);
        if (null === $account) {
            $former = $this->entities->find(FormerHandle::class, $lower);
            if (null !== $former && $former->getUntil() > new \DateTimeImmutable()) {
                return $this->redirect('/@'.$former->getAccount()->getHandle().$rest, Response::HTTP_MOVED_PERMANENTLY);
            }

            return $this->render('pages/message.html.twig', [
                'title' => 'No profile here',
                'message' => 'No account uses this address on this hub.',
            ], new Response(status: Response::HTTP_NOT_FOUND));
        }
        if ($lower !== $handle) {
            return $this->redirect('/@'.$lower.$rest, Response::HTTP_MOVED_PERMANENTLY);
        }
        $user = $this->getUser();
        $owner = $user instanceof Account && $user->getId()->equals($account->getId());
        if (!$account->isPublic() && !$owner) {
            // nothing of the account: not even its name (0074, 1)
            return $this->render('pages/message.html.twig', [
                'title' => 'This page is private',
                'message' => 'Its owner has not made it public.',
                'noindex' => true,
            ], new Response(status: Response::HTTP_NOT_FOUND));
        }

        $response = $answer($account, $this->catalogs->of($account));
        if ($owner) {
            $response->setPrivate();
        }

        return $response;
    }

    /** @return array<string, mixed> what every page of a profile shows */
    private function common(Account $account, Catalog $catalog): array
    {
        $user = $this->getUser();

        return [
            'profile' => $account,
            'catalog' => $catalog,
            'counts' => $catalog->counts(),
            'owner' => $user instanceof Account && $user->getId()->equals($account->getId()),
        ];
    }

    /**
     * What the map draws (H4, after the app's): the artists, their
     * familiarity only when it is shown, the links — "mine" only when my
     * links are shown, with their words.
     *
     * @return array<string, mixed>
     */
    private function map(Account $account, Catalog $catalog): array
    {
        $familiar = $account->shows('familiarity');
        $mine = $account->shows('links');
        $artists = [];
        foreach ($catalog->artists as $slug => $artist) {
            $artists[] = ['slug' => $slug, 'name' => $artist['name'], 'tags' => \array_slice($artist['tags'], 0, 3)] + ($familiar ? ['of5' => $artist['of5']] : []);
        }
        $links = [];
        foreach ($catalog->links as $link) {
            $links[] = ['a' => $link['a'], 'b' => $link['b'], 'strength' => $link['strength']]
                + ($mine && $link['mine'] ? ['mine' => true, 'why' => $link['why']] : []);
        }

        return ['artists' => $artists, 'links' => $links, 'familiar' => $familiar, 'mine' => $mine, 'name' => $account->getName()];
    }
}
