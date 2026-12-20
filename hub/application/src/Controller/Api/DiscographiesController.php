<?php

namespace App\Controller\Api;

use App\Discography\InvalidDiscography;
use App\Discography\SharedDiscographies;
use App\Entity\Device;
use App\Entity\Discography;
use App\Entity\DiscographyVersion;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;
use Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Attribute\CurrentUser;

/** The shared discographies (0040, 5; 0044), read and sent with an account. */
final class DiscographiesController
{
    public const PAGE = 100;

    public function __construct(private readonly EntityManagerInterface $entities)
    {
    }

    #[Route('/v1/discographies', methods: ['GET'])]
    public function feed(Request $request): JsonResponse
    {
        $since = $request->query->getInt('since');
        $found = $this->entities->createQueryBuilder()
            ->select('v')
            ->from(Discography::class, 'd')
            ->join(DiscographyVersion::class, 'v', 'WITH', 'd.current = v')
            ->where('v.id > :since')
            ->setParameter('since', $since)
            ->orderBy('v.id')
            ->setMaxResults(self::PAGE + 1)
            ->getQuery()->getResult();

        $more = \count($found) > self::PAGE;
        $page = \array_slice($found, 0, self::PAGE);

        return new JsonResponse([
            'discographies' => array_map(self::describe(...), $page),
            'cursor' => [] === $page ? $since : end($page)->getId(),
            'more' => $more,
        ]);
    }

    #[Route('/v1/discographies/{slug}', methods: ['PUT'], requirements: ['slug' => '[a-z0-9][a-z0-9-]{0,199}'])]
    public function put(string $slug, Request $request, #[CurrentUser] Device $device, SharedDiscographies $shared): JsonResponse
    {
        try {
            $body = $request->toArray();
        } catch (\Throwable) {
            throw new BadRequestHttpException('The body is not a JSON object.');
        }
        $base = $body['base'] ?? null;
        $content = $body['content'] ?? null;
        if (!\is_int($base) || $base < 0) {
            throw new UnprocessableEntityHttpException('"base" must be the revision the app holds, 0 for none.');
        }
        if (!\is_string($content)) {
            throw new UnprocessableEntityHttpException('"content" must be the file\'s text.');
        }

        try {
            $result = $this->entities->wrapInTransaction(
                static fn () => $shared->submit($slug, $base, $content, $device->getAccount()),
            );
        } catch (InvalidDiscography $error) {
            throw new UnprocessableEntityHttpException($error->getMessage(), $error);
        }

        $version = $result['version'];

        return new JsonResponse(match ($result['status']) {
            'stale' => ['status' => 'stale', 'current' => null === $version ? null : self::describe($version)],
            default => ['status' => $result['status'], 'revision' => $version->getId()],
        });
    }

    /** @return array{slug: string, revision: int, content: string} */
    private static function describe(DiscographyVersion $version): array
    {
        return ['slug' => $version->getSlug(), 'revision' => $version->getId(), 'content' => $version->getContent()];
    }
}
