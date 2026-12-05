<?php

namespace App\Entity;

use App\Repository\AccountRepository;
use Doctrine\DBAL\Types\Types;
use Doctrine\ORM\Mapping as ORM;
use Symfony\Bridge\Doctrine\Types\UuidType;
use Symfony\Component\Security\Core\User\PasswordAuthenticatedUserInterface;
use Symfony\Component\Security\Core\User\UserInterface;
use Symfony\Component\Uid\Uuid;

/**
 * One profile's catalog (0040): what signs in on the service's pages.
 */
#[ORM\Entity(repositoryClass: AccountRepository::class)]
class Account implements UserInterface, PasswordAuthenticatedUserInterface
{
    #[ORM\Id]
    #[ORM\Column(type: UuidType::NAME)]
    private Uuid $id;

    #[ORM\Column(length: 180, unique: true)]
    private string $email;

    #[ORM\Column]
    private string $password = '';

    #[ORM\Column(nullable: true)]
    private ?\DateTimeImmutable $emailVerifiedAt = null;

    /** The account's counter: every write of a file moves it on (0042). */
    #[ORM\Column(type: Types::BIGINT)]
    private int $revision = 0;

    #[ORM\Column]
    private \DateTimeImmutable $createdAt;

    /** The last call of one of its machines: what keeps the account alive (0043). */
    #[ORM\Column(nullable: true)]
    private ?\DateTimeImmutable $lastSeenAt = null;

    /** When it was told it would be deleted for inactivity. */
    #[ORM\Column(nullable: true)]
    private ?\DateTimeImmutable $inactivityWarnedAt = null;

    public function __construct(string $email)
    {
        $this->id = Uuid::v7();
        $this->email = mb_strtolower(trim($email));
        $this->createdAt = new \DateTimeImmutable();
    }

    public function getId(): Uuid
    {
        return $this->id;
    }

    public function getEmail(): string
    {
        return $this->email;
    }

    public function getUserIdentifier(): string
    {
        return $this->email;
    }

    public function getRoles(): array
    {
        return ['ROLE_ACCOUNT'];
    }

    public function getPassword(): string
    {
        return $this->password;
    }

    public function setPassword(string $hashed): void
    {
        $this->password = $hashed;
    }

    public function getEmailVerifiedAt(): ?\DateTimeImmutable
    {
        return $this->emailVerifiedAt;
    }

    public function verifyEmail(\DateTimeImmutable $now): void
    {
        $this->emailVerifiedAt ??= $now;
    }

    public function getRevision(): int
    {
        return (int) $this->revision;
    }

    /** The next revision of the account, taken by one write. */
    public function nextRevision(): int
    {
        $this->revision = (int) $this->revision + 1;

        return $this->revision;
    }

    public function getCreatedAt(): \DateTimeImmutable
    {
        return $this->createdAt;
    }

    public function seen(\DateTimeImmutable $now): void
    {
        $this->lastSeenAt = $now;
        $this->inactivityWarnedAt = null;
    }

    public function getLastSeenAt(): ?\DateTimeImmutable
    {
        return $this->lastSeenAt;
    }

    public function lastActivity(): \DateTimeImmutable
    {
        return $this->lastSeenAt ?? $this->createdAt;
    }

    public function getInactivityWarnedAt(): ?\DateTimeImmutable
    {
        return $this->inactivityWarnedAt;
    }

    public function warnedOfInactivity(\DateTimeImmutable $now): void
    {
        $this->inactivityWarnedAt = $now;
    }
}
