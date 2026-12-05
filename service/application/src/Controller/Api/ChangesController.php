<?php

namespace App\Controller\Api;

use App\Entity\Account;
use App\Entity\Device;
use App\Entity\File;
use App\Entity\FileVersion;
use App\Repository\FileRepository;
use App\Sync\SyncPath;
use Doctrine\DBAL\LockMode;
use Doctrine\ORM\EntityManagerInterface;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;
use Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Security\Http\Attribute\CurrentUser;

/**
 * The whole sync, two calls (0040). The service keeps files and their
 * revision; merging is the app's.
 */
final class ChangesController
{
    public const PAGE = 200;
    public const MAX_FILES = 100;
    public const MAX_BYTES = 262144;

    public function __construct(
        private readonly EntityManagerInterface $entities,
        private readonly FileRepository $files,
    ) {
    }

    #[Route('/v1/changes', methods: ['GET'])]
    public function feed(Request $request, #[CurrentUser] Device $device): JsonResponse
    {
        $since = $request->query->getInt('since');
        $found = $this->files->createQueryBuilder('f')
            ->where('f.account = :account AND f.revision > :since')
            ->setParameter('account', $device->getAccount()->getId(), 'uuid')
            ->setParameter('since', $since)
            ->orderBy('f.revision')
            ->setMaxResults(self::PAGE + 1)
            ->getQuery()->getResult();

        $more = \count($found) > self::PAGE;
        $page = \array_slice($found, 0, self::PAGE);
        $cursor = [] === $page ? $since : end($page)->getRevision();

        return new JsonResponse([
            'files' => array_map(self::describe(...), $page),
            'cursor' => $cursor,
            'more' => $more,
        ]);
    }

    #[Route('/v1/changes', methods: ['POST'])]
    public function apply(Request $request, #[CurrentUser] Device $device): JsonResponse
    {
        $sent = self::read($request);
        $now = new \DateTimeImmutable();

        $results = $this->entities->wrapInTransaction(function () use ($sent, $device, $now): array {
            // one write at a time per account: its counter gives every write its own revision
            $account = $this->entities->find(Account::class, $device->getAccount()->getId(), LockMode::PESSIMISTIC_WRITE);
            \assert($account instanceof Account);

            $results = [];
            foreach ($sent as $change) {
                $file = $this->files->findOneBy(['account' => $account, 'path' => $change['path']]);
                $current = $file?->getRevision() ?? 0;

                if (null !== $file && $file->holds($change['content'], $change['based_on'])) {
                    $results[] = ['path' => $change['path'], 'status' => 'applied', 'revision' => $current];
                    continue;
                }
                if ($current !== $change['base']) {
                    $results[] = ['path' => $change['path'], 'status' => 'stale', 'current' => null === $file ? null : self::describe($file)];
                    continue;
                }
                if (null === $file && null === $change['content']) {
                    // deleting what the service never had
                    $results[] = ['path' => $change['path'], 'status' => 'applied', 'revision' => 0];
                    continue;
                }

                $revision = $account->nextRevision();
                if (null === $file) {
                    $file = new File($account, $change['path']);
                    $this->entities->persist($file);
                }
                $file->write($change['content'], $change['based_on'], $revision, $device, $now);
                $this->entities->persist(new FileVersion($account, $change['path'], $revision, $change['content'], $change['based_on'], $device, $now));
                $results[] = ['path' => $change['path'], 'status' => 'applied', 'revision' => $revision];
            }
            $device->synced($now);
            $account->seen($now);

            return $results;
        });

        return new JsonResponse(['results' => $results]);
    }

    /** @return array{path: string, revision: int, content: ?string, based_on: ?string, deleted: bool} */
    private static function describe(File $file): array
    {
        return [
            'path' => $file->getPath(),
            'revision' => $file->getRevision(),
            'content' => $file->getContent(),
            'based_on' => $file->getBasedOn(),
            'deleted' => $file->isDeleted(),
        ];
    }

    /** @return list<array{path: string, base: int, content: ?string, based_on: ?string}> */
    private static function read(Request $request): array
    {
        try {
            $body = $request->toArray();
        } catch (\Throwable) {
            throw new BadRequestHttpException('The body is not a JSON object.');
        }
        $files = $body['files'] ?? null;
        if (!\is_array($files) || !array_is_list($files) || [] === $files || \count($files) > self::MAX_FILES) {
            throw new UnprocessableEntityHttpException(\sprintf('"files" must be a list of 1 to %d files.', self::MAX_FILES));
        }

        $sent = [];
        $seen = [];
        foreach ($files as $i => $file) {
            $path = $file['path'] ?? null;
            $base = $file['base'] ?? null;
            $content = $file['content'] ?? null;
            $basedOn = $file['based_on'] ?? null;
            if (!\is_string($path) || !SyncPath::isValid($path)) {
                throw new UnprocessableEntityHttpException(\sprintf('files[%d]: this path is not synced.', $i));
            }
            if (isset($seen[$path])) {
                throw new UnprocessableEntityHttpException(\sprintf('files[%d]: "%s" is sent twice.', $i, $path));
            }
            if (!\is_int($base) || $base < 0) {
                throw new UnprocessableEntityHttpException(\sprintf('files[%d]: "base" must be the revision the app holds, 0 for none.', $i));
            }
            if (null !== $content && (!\is_string($content) || \strlen($content) > self::MAX_BYTES || !mb_check_encoding($content, 'UTF-8'))) {
                throw new UnprocessableEntityHttpException(\sprintf('files[%d]: "content" must be UTF-8 text of %d bytes at most, or null to delete.', $i, self::MAX_BYTES));
            }
            if (null !== $basedOn && (!\is_string($basedOn) || 1 !== preg_match('~\A[0-9a-f]{7,64}\z~', $basedOn))) {
                throw new UnprocessableEntityHttpException(\sprintf('files[%d]: "based_on" must be a commit of the reference.', $i));
            }
            $seen[$path] = true;
            $sent[] = ['path' => $path, 'base' => $base, 'content' => $content, 'based_on' => $basedOn];
        }

        return $sent;
    }
}
