<?php

namespace App\Repository;

use App\Entity\Account;
use Doctrine\Bundle\DoctrineBundle\Repository\ServiceEntityRepository;
use Doctrine\Persistence\ManagerRegistry;

/**
 * @extends ServiceEntityRepository<Account>
 */
class AccountRepository extends ServiceEntityRepository
{
    public function __construct(ManagerRegistry $registry)
    {
        parent::__construct($registry, Account::class);
    }

    /** @return list<Account> left alone since $since, not warned yet */
    public function leftSince(\DateTimeImmutable $since): array
    {
        return $this->createQueryBuilder('a')
            ->where('a.inactivityWarnedAt IS NULL')
            ->andWhere('COALESCE(a.lastSeenAt, a.createdAt) < :since')
            ->setParameter('since', $since)
            ->getQuery()->getResult();
    }

    /** @return list<Account> warned before $before, and not seen since */
    public function warnedBefore(\DateTimeImmutable $before): array
    {
        return $this->createQueryBuilder('a')
            ->where('a.inactivityWarnedAt < :before')
            ->setParameter('before', $before)
            ->getQuery()->getResult();
    }

    public function getEntityManager(): \Doctrine\ORM\EntityManagerInterface
    {
        return parent::getEntityManager();
    }
}
