<?php

namespace App\Discography;

use App\Entity\Account;
use App\Entity\Discography;
use App\Entity\DiscographyVersion;
use App\Repository\DiscographyVersionRepository;
use Doctrine\DBAL\LockMode;
use Doctrine\ORM\EntityManagerInterface;

/** 0044's rule: what comes in force, what waits for the reference. */
final class SharedDiscographies
{
    public function __construct(
        private readonly EntityManagerInterface $entities,
        private readonly DiscographyVersionRepository $versions,
    ) {
    }

    /**
     * A version sent by an account, on the version in force it was based
     * on (its id, 0 for none). Runs in the caller's transaction.
     *
     * @return array{status: 'applied'|'pending'|'stale', version: ?DiscographyVersion}
     */
    public function submit(string $slug, int $base, string $content, Account $account): array
    {
        $file = DiscographyFile::read($content);
        $discography = $this->entities->find(Discography::class, $slug, LockMode::PESSIMISTIC_WRITE);
        $current = $discography?->getCurrent();

        if (null !== $current && hash('sha256', $content) === $current->getSha256()) {
            return ['status' => 'applied', 'version' => $current];
        }
        if (($current?->getId() ?? 0) !== $base) {
            return ['status' => 'stale', 'version' => $current];
        }

        if (null === $current || DiscographyFile::read($current->getContent())->isKeptWhole($file)) {
            $version = DiscographyVersion::fromAccount($slug, $content, $account, DiscographyVersion::CURRENT);
            $this->entities->persist($version);
            if (null === $discography) {
                $this->entities->persist(new Discography($slug, $version));
            } else {
                $discography->bringIntoForce($version);
            }
            $this->entities->flush();

            return ['status' => 'applied', 'version' => $version];
        }

        $pending = $this->versions->findPending($slug, hash('sha256', $content), $account);
        if (null === $pending) {
            $pending = DiscographyVersion::fromAccount($slug, $content, $account, DiscographyVersion::PENDING);
            $this->entities->persist($pending);
            $this->entities->flush();
        }

        return ['status' => 'pending', 'version' => $pending];
    }

    /**
     * A file of the reference at a commit (0044, 4): it comes into force
     * when it changed in the reference since the service last took it.
     *
     * @return bool whether anything changed
     */
    public function takeFromReference(string $slug, string $content, string $commit): bool
    {
        $sha = hash('sha256', $content);
        if ($this->versions->lastInReference($slug)?->getSha256() === $sha) {
            return false;
        }
        DiscographyFile::read($content);

        $discography = $this->entities->find(Discography::class, $slug);
        $current = $discography?->getCurrent();
        if (null !== $current && $current->getSha256() === $sha) {
            // what the service had came back from the reference's review
            $current->inReference($commit);
        } else {
            $version = DiscographyVersion::fromReference($slug, $content, $commit);
            $this->entities->persist($version);
            if (null === $discography) {
                $this->entities->persist(new Discography($slug, $version));
            } else {
                $discography->bringIntoForce($version);
            }
        }
        foreach ($this->versions->allPending($slug, $sha) as $merged) {
            $merged->setStatus(DiscographyVersion::SUPERSEDED);
            $merged->inReference($commit);
        }

        return true;
    }
}
