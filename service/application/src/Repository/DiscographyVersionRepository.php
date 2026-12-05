<?php

namespace App\Repository;

use App\Entity\Account;
use App\Entity\DiscographyVersion;
use Doctrine\Bundle\DoctrineBundle\Repository\ServiceEntityRepository;
use Doctrine\Persistence\ManagerRegistry;

/**
 * @extends ServiceEntityRepository<DiscographyVersion>
 */
class DiscographyVersionRepository extends ServiceEntityRepository
{
    public function __construct(ManagerRegistry $registry)
    {
        parent::__construct($registry, DiscographyVersion::class);
    }

    /** The content the reference last had for this artist, as far as the service knows. */
    public function lastInReference(string $slug): ?DiscographyVersion
    {
        return $this->createQueryBuilder('v')
            ->where('v.slug = :slug AND v.referenceCommit IS NOT NULL')
            ->setParameter('slug', $slug)
            ->orderBy('v.id', 'DESC')
            ->setMaxResults(1)
            ->getQuery()->getOneOrNullResult();
    }

    public function findPending(string $slug, string $sha256, ?Account $account = null): ?DiscographyVersion
    {
        $criteria = ['slug' => $slug, 'sha256' => $sha256, 'status' => DiscographyVersion::PENDING];
        if (null !== $account) {
            $criteria['account'] = $account;
        }

        return $this->findOneBy($criteria);
    }

    /** @return list<DiscographyVersion> */
    public function allPending(string $slug, string $sha256): array
    {
        return $this->findBy(['slug' => $slug, 'sha256' => $sha256, 'status' => DiscographyVersion::PENDING]);
    }

    /**
     * What the service has to propose (0041, 5): versions sent by accounts,
     * in force or held, never proposed, that the reference does not hold —
     * the latest per artist.
     *
     * @return array<string, DiscographyVersion> by slug
     */
    public function toPropose(): array
    {
        $found = $this->createQueryBuilder('v')
            ->where('v.source = :account AND v.status IN (:statuses) AND v.proposal IS NULL AND v.referenceCommit IS NULL')
            ->setParameter('account', DiscographyVersion::FROM_ACCOUNT)
            ->setParameter('statuses', [DiscographyVersion::CURRENT, DiscographyVersion::PENDING])
            ->orderBy('v.id')
            ->getQuery()->getResult();

        $bySlug = [];
        foreach ($found as $version) {
            $bySlug[$version->getSlug()] = $version;
        }
        ksort($bySlug);

        return $bySlug;
    }
}
