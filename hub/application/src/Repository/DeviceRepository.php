<?php

namespace App\Repository;

use App\Entity\Account;
use App\Entity\Device;
use Doctrine\Bundle\DoctrineBundle\Repository\ServiceEntityRepository;
use Doctrine\Persistence\ManagerRegistry;

/**
 * @extends ServiceEntityRepository<Device>
 */
class DeviceRepository extends ServiceEntityRepository
{
    public function __construct(ManagerRegistry $registry)
    {
        parent::__construct($registry, Device::class);
    }

    /** The computer that synced last, for "my data" (H2). */
    public function lastSynced(Account $account): ?Device
    {
        return $this->createQueryBuilder('d')
            ->where('d.account = :account')
            ->andWhere('d.lastSyncAt IS NOT NULL')
            ->setParameter('account', $account->getId(), 'uuid')
            ->orderBy('d.lastSyncAt', 'DESC')
            ->setMaxResults(1)
            ->getQuery()->getOneOrNullResult();
    }
}
