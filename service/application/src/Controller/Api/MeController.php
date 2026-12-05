<?php

namespace App\Controller\Api;

use App\Account\AccountDeletion;
use App\Account\AccountExport;
use App\Entity\Device;
use App\Repository\DeviceRepository;
use Doctrine\ORM\EntityManagerInterface;
use League\Bundle\OAuth2ServerBundle\Service\CredentialsRevokerInterface;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;
use Symfony\Component\Routing\Attribute\Route;
use Symfony\Component\Routing\Requirement\Requirement;
use Symfony\Component\Security\Http\Attribute\CurrentUser;
use Symfony\Component\Uid\Uuid;

/** The account and its machines (0040, 3). */
final class MeController
{
    public function __construct(
        private readonly DeviceRepository $devices,
        private readonly EntityManagerInterface $entities,
        private readonly CredentialsRevokerInterface $revoker,
    ) {
    }

    #[Route('/v1/me', methods: ['GET'])]
    public function show(#[CurrentUser] Device $device): JsonResponse
    {
        $account = $device->getAccount();
        $devices = $this->devices->findBy(['account' => $account, 'revokedAt' => null], ['createdAt' => 'ASC']);

        return new JsonResponse([
            'email' => $account->getEmail(),
            'email_verified' => null !== $account->getEmailVerifiedAt(),
            'created_at' => $account->getCreatedAt()->format(\DATE_ATOM),
            'revision' => $account->getRevision(),
            'devices' => array_map(static fn (Device $d): array => [
                'id' => $d->getId()->toRfc4122(),
                'name' => $d->getName(),
                'platform' => $d->getPlatform(),
                'app_version' => $d->getAppVersion(),
                'created_at' => $d->getCreatedAt()->format(\DATE_ATOM),
                'last_sync_at' => $d->getLastSyncAt()?->format(\DATE_ATOM),
                'this' => $d === $device,
            ], $devices),
        ]);
    }

    /** Signs one machine out: its tokens stop working. */
    #[Route('/v1/me/devices/{id}', methods: ['DELETE'], requirements: ['id' => Requirement::UUID])]
    public function signOut(string $id, #[CurrentUser] Device $device): Response
    {
        $target = $this->devices->find(Uuid::fromString($id));
        if (null === $target || $target->getAccount() !== $device->getAccount() || $target->isRevoked()) {
            throw new NotFoundHttpException('No such device on this account.');
        }
        $target->revoke(new \DateTimeImmutable());
        $this->revoker->revokeCredentialsForUser($target);
        $this->entities->flush();

        return new Response(status: 204);
    }

    #[Route('/v1/me', methods: ['DELETE'])]
    public function delete(#[CurrentUser] Device $device, AccountDeletion $deletion): Response
    {
        $deletion->delete($device->getAccount());

        return new Response(status: 204);
    }

    /** Everything the service holds about the account (0043): a zip of TOML. */
    #[Route('/v1/me/export', methods: ['GET'])]
    public function export(#[CurrentUser] Device $device, AccountExport $export): Response
    {
        return $export->response($device->getAccount());
    }
}
