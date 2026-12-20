<?php

namespace App\Controller;

use App\Account\Profiles;
use App\Catalog\AccountCatalog;
use App\Catalog\ReferenceCards;
use App\Entity\Account;
use App\Entity\HostedPatch;
use App\Patch\PatchMaker;
use Devium\Toml\Toml;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

/**
 * The patches accounts make and host (0075): the file at its address,
 * looking inside, publishing — and picking from a catalog to make one.
 * Unpublished, a patch answers only to its owner and to its private
 * address, the one with its key.
 */
final class PatchController extends AbstractController
{
    private const HANDLE = '[A-Za-z0-9-]{1,40}';
    private const SLUG = '[a-z0-9][a-z0-9-]{0,59}';

    public function __construct(
        private readonly Profiles $profiles,
        private readonly EntityManagerInterface $entities,
        private readonly AccountCatalog $catalogs,
        private readonly ReferenceCards $reference,
    ) {
    }

    #[Route('/@{handle}/patches/{slug}.toml', name: 'patch_file', requirements: ['handle' => self::HANDLE, 'slug' => self::SLUG], methods: ['GET'])]
    public function toml(string $handle, string $slug, Request $request): Response
    {
        $patch = $this->patch($handle, $slug, '.toml'.($request->getQueryString() ? '?'.$request->getQueryString() : ''));
        if ($patch instanceof Response) {
            return $patch;
        }
        if (!$patch->isPublished() && !hash_equals($patch->getSecret(), $request->query->getString('key'))) {
            throw $this->createNotFoundException();
        }
        $response = new Response($patch->getContent(), 200, ['Content-Type' => 'text/plain; charset=utf-8']);
        if (!$patch->isPublished()) {
            $response->setPrivate();
            $response->headers->set('X-Robots-Tag', 'noindex');
        }

        return $response;
    }

    #[Route('/@{handle}/patches/{slug}', name: 'patch', requirements: ['handle' => self::HANDLE, 'slug' => self::SLUG], methods: ['GET'])]
    public function inside(string $handle, string $slug, Request $request): Response
    {
        $patch = $this->patch($handle, $slug);
        if ($patch instanceof Response) {
            return $patch;
        }
        $owner = $this->owns($patch);
        if (!$patch->isPublished() && !$owner && !hash_equals($patch->getSecret(), $request->query->getString('key'))) {
            throw $this->createNotFoundException();
        }

        $data = Toml::decode($patch->getContent(), asArray: true);
        $cards = \is_array($data['cards'] ?? null) ? $data['cards'] : [];
        $known = $this->reference->cards();
        $name = static fn (string $slug): string => (string) ($cards[$slug]['name'] ?? $known[$slug]['name'] ?? ucwords(str_replace('-', ' ', $slug)));
        $artists = [];
        foreach (array_keys($data['artists'] ?? []) as $slug) {
            $artists[$slug] = ['name' => $name($slug), 'card' => isset($cards[$slug])];
        }
        uasort($artists, static fn (array $x, array $y): int => strcoll(mb_strtolower($x['name']), mb_strtolower($y['name'])));
        $links = [];
        foreach ($data['links'] ?? [] as $link) {
            $links[] = ['a' => $name($link['from']), 'b' => $name($link['to']), 'strength' => $link['strength'] ?? null, 'how' => $link['how'] ?? null, 'why' => $link['why'] ?? [], 'removed' => $link['removed'] ?? false];
        }
        $address = $this->generateUrl('patch_file', ['handle' => $patch->getAccount()->getHandle(), 'slug' => $patch->getSlug()], 0);

        return $this->render('pages/patch.html.twig', [
            'patch' => $patch,
            'description' => (string) ($data['description'] ?? ''),
            'by' => (string) ($data['by'] ?? ''),
            'artists' => $artists,
            'links' => $links,
            'owner' => $owner,
            'address' => $address,
            'private_address' => $address.'?key='.$patch->getSecret(),
        ]);
    }

    #[Route('/@{handle}/patches/{slug}/publish', name: 'patch_publish', requirements: ['handle' => self::HANDLE, 'slug' => self::SLUG], methods: ['POST'])]
    public function publish(string $handle, string $slug, Request $request): Response
    {
        $patch = $this->mine($handle, $slug, $request, 'patch_publish');
        $patch->publish($request->request->getBoolean('published'));
        $this->entities->flush();
        $this->addFlash('notice', $patch->isPublished() ? 'Published: it shows on your profile.' : 'No longer published: its public address answers “not found”.');

        return $this->redirectToRoute('patch', ['handle' => $handle, 'slug' => $slug]);
    }

    #[Route('/@{handle}/patches/{slug}/delete', name: 'patch_delete', requirements: ['handle' => self::HANDLE, 'slug' => self::SLUG], methods: ['POST'])]
    public function delete(string $handle, string $slug, Request $request): Response
    {
        $patch = $this->mine($handle, $slug, $request, 'patch_delete');
        $this->entities->remove($patch);
        $this->entities->flush();
        $this->addFlash('notice', 'The patch is deleted. The computers that applied it keep their copy.');

        return $this->redirect($this->generateUrl('account').'#patches');
    }

    #[Route('/@{handle}/pick', name: 'pick', requirements: ['handle' => self::HANDLE], methods: ['GET', 'POST'])]
    public function pick(string $handle, Request $request, PatchMaker $maker): Response
    {
        $from = $this->profiles->find($handle);
        if (\is_string($from)) {
            return $this->redirect('/@'.$from.'/pick', Response::HTTP_MOVED_PERMANENTLY);
        }
        if (null === $from) {
            throw $this->createNotFoundException();
        }
        // picking needs an account (0075, 2): the patch goes into it
        $this->denyAccessUnlessGranted('ROLE_ACCOUNT');
        /** @var Account $picker */
        $picker = $this->getUser();
        $self = $picker->getId()->equals($from->getId());
        if (!$self && (!$from->isPublic() || !$from->shows('map'))) {
            throw $this->createNotFoundException();
        }

        $errors = [];
        if ($request->isMethod('POST')) {
            if (!$this->isCsrfTokenValid('pick', (string) $request->request->get('_csrf_token'))) {
                $errors[] = 'The form expired. Try again.';
            } else {
                $links = [];
                foreach ($request->request->all('links') as $pair) {
                    if (\is_string($pair) && 1 === substr_count($pair, ' ')) {
                        $links[] = explode(' ', $pair);
                    }
                }
                $made = $maker->make($picker, $from, (string) $request->request->get('name', ''), (string) $request->request->get('kind', ''),
                    (string) $request->request->get('description', ''), array_values(array_filter($request->request->all('artists'), \is_string(...))), $links);
                if ($made instanceof HostedPatch) {
                    $this->addFlash('notice', 'Your patch is made. It is private until you publish it.');

                    return $this->redirectToRoute('patch', ['handle' => $picker->getHandle(), 'slug' => $made->getSlug()]);
                }
                $errors = $made;
            }
        }

        $catalog = $this->catalogs->of($from);
        $mine = $self ? $catalog : $this->catalogs->of($picker);
        $words = $from->shows('links');
        $artists = [];
        foreach ($catalog->artists as $slug => $artist) {
            $artists[] = ['slug' => $slug, 'name' => $artist['name'], 'tags' => \array_slice($artist['tags'], 0, 2), 'mine' => $mine->has($slug)];
        }
        $links = [];
        foreach ($catalog->links as $link) {
            $links[] = ['a' => $link['a'], 'b' => $link['b'], 'strength' => $link['strength'], 'how' => $link['how']]
                + ($words && $link['mine'] ? ['by' => true, 'why' => $link['why']] : ['why' => $link['mine'] ? [] : $link['why']]);
        }

        return $this->render('pages/pick.html.twig', [
            'from' => $from,
            'data' => ['artists' => $artists, 'links' => $links, 'name' => $from->getName(), 'words' => $words],
            'errors' => $errors,
            'kinds' => HostedPatch::KINDS,
        ], new Response(status: [] === $errors ? 200 : 422));
    }

    private function patch(string $handle, string $slug, string $rest = ''): HostedPatch|Response
    {
        $account = $this->profiles->find($handle);
        if (\is_string($account)) {
            return $this->redirect('/@'.$account.'/patches/'.$slug.$rest, Response::HTTP_MOVED_PERMANENTLY);
        }
        $patch = null === $account ? null : $this->entities->getRepository(HostedPatch::class)->findOneBy(['account' => $account, 'slug' => $slug]);

        return $patch ?? throw $this->createNotFoundException();
    }

    private function owns(HostedPatch $patch): bool
    {
        $user = $this->getUser();

        return $user instanceof Account && $user->getId()->equals($patch->getAccount()->getId());
    }

    private function mine(string $handle, string $slug, Request $request, string $csrf): HostedPatch
    {
        $patch = $this->patch($handle, $slug);
        if (!$patch instanceof HostedPatch || !$this->owns($patch)) {
            throw $this->createNotFoundException();
        }
        if (!$this->isCsrfTokenValid($csrf, (string) $request->request->get('_csrf_token'))) {
            throw $this->createAccessDeniedException('The form expired.');
        }

        return $patch;
    }
}
