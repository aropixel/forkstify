<?php

namespace App\Repository;

use App\Entity\Account;
use App\Entity\FormerHandle;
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

    /**
     * Whether a handle is someone else's: an account's now, or one it left
     * less than a year ago (0079, 4). An account's own former handles are
     * free to it.
     */
    public function handleTaken(string $handle, ?Account $asker = null): bool
    {
        $owner = $this->findOneBy(['handle' => $handle]);
        if (null !== $owner) {
            return $owner !== $asker;
        }
        $former = $this->getEntityManager()->find(FormerHandle::class, $handle);

        return null !== $former && $former->getUntil() > new \DateTimeImmutable() && $former->getAccount() !== $asker;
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
