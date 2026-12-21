<?php

namespace App\Account;

use App\Catalog\Fork;
use App\Entity\Account;
use App\Repository\DeviceRepository;
use Doctrine\ORM\EntityManagerInterface;
use League\Bundle\OAuth2ServerBundle\Service\CredentialsRevokerInterface;

/**
 * Deletes an account and everything personal in it (0042, 0043): the
 * database cascades to its machines, its files and their history; its
 * shared discographies stay, without it; what was read of its
 * repository goes too.
 */
final class AccountDeletion
{
    public function __construct(
        private readonly DeviceRepository $devices,
        private readonly EntityManagerInterface $entities,
        private readonly CredentialsRevokerInterface $revoker,
        private readonly Fork $fork,
    ) {
    }

    public function delete(Account $account): void
    {
        foreach ($this->devices->findBy(['account' => $account]) as $device) {
            $this->revoker->revokeCredentialsForUser($device);
        }
        $this->fork->forget($account);
        $this->entities->remove($account);
        $this->entities->flush();
    }
}
