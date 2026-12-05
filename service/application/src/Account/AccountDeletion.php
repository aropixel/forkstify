<?php

namespace App\Account;

use App\Entity\Account;
use App\Repository\DeviceRepository;
use Doctrine\ORM\EntityManagerInterface;
use League\Bundle\OAuth2ServerBundle\Service\CredentialsRevokerInterface;

/**
 * Deletes an account and everything personal in it (0042, 0043): the
 * database cascades to its machines, its files and their history; its
 * shared discographies stay, without it.
 */
final class AccountDeletion
{
    public function __construct(
        private readonly DeviceRepository $devices,
        private readonly EntityManagerInterface $entities,
        private readonly CredentialsRevokerInterface $revoker,
    ) {
    }

    public function delete(Account $account): void
    {
        foreach ($this->devices->findBy(['account' => $account]) as $device) {
            $this->revoker->revokeCredentialsForUser($device);
        }
        $this->entities->remove($account);
        $this->entities->flush();
    }
}
