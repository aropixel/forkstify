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
 * One profile's catalog (0040): what signs in on the hub's pages.
 */
#[ORM\Entity(repositoryClass: AccountRepository::class)]
class Account implements UserInterface, PasswordAuthenticatedUserInterface
{
    /** The profile's parts and whether each is shown at first (0074). */
    public const PARTS = [
        'tastes' => true,
        'map' => true,
        'links' => false,
        'albums' => true,
        'familiarity' => false,
        'plays' => false,
    ];

    #[ORM\Id]
    #[ORM\Column(type: UuidType::NAME)]
    private Uuid $id;

    #[ORM\Column(length: 180, unique: true)]
    private string $email;

    /** What makes the profile's address, `/@handle` (0079, 4). */
    #[ORM\Column(length: 30, unique: true)]
    private string $handle;

    /** The name shown, free (0079, 4). */
    #[ORM\Column(length: 60)]
    private string $name;

    /** A few words about oneself, shown on the profile. */
    #[ORM\Column(length: 160, options: ['default' => ''])]
    private string $about = '';

    /**
     * Each part of the profile page shown or not (0074): my links, the
     * familiarity and the recent plays off by default.
     *
     * @var array<string, bool>
     */
    #[ORM\Column(type: Types::JSON)]
    private array $parts = self::PARTS;

    /** The profile page answers to visitors (0074, 1): off until turned on. */
    #[ORM\Column(options: ['default' => false])]
    private bool $public = false;

    /**
     * The public git repository a light account's profile is read from
     * (0076, 1), as `https://<host>/<owner>/<name>`; null for an account
     * that syncs.
     */
    #[ORM\Column(length: 255, nullable: true)]
    private ?string $fork = null;

    /** The last time the repository was read whole. */
    #[ORM\Column(nullable: true)]
    private ?\DateTimeImmutable $forkReadAt = null;

    /** Why the last read failed, an English sentence; null when it did not. */
    #[ORM\Column(length: 255, nullable: true)]
    private ?string $forkProblem = null;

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

    public function __construct(string $email, string $handle, string $name, bool $public = false)
    {
        $this->id = Uuid::v7();
        $this->email = mb_strtolower(trim($email));
        $this->handle = $handle;
        $this->name = trim($name);
        $this->public = $public;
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

    public function getHandle(): string
    {
        return $this->handle;
    }

    public function getName(): string
    {
        return $this->name;
    }

    public function isPublic(): bool
    {
        return $this->public;
    }

    public function getAbout(): string
    {
        return $this->about;
    }

    public function rename(string $name): void
    {
        $this->name = trim($name);
    }

    public function describe(string $about): void
    {
        $this->about = trim($about);
    }

    /** The new handle; the caller keeps the old one as a FormerHandle. */
    public function changeHandle(string $handle): void
    {
        $this->handle = $handle;
    }

    public function publish(bool $public): void
    {
        $this->public = $public;
    }

    /** @param array<string, bool> $parts the switches, for the known parts only */
    public function showParts(array $parts): void
    {
        foreach (array_keys(self::PARTS) as $part) {
            $this->parts[$part] = (bool) ($parts[$part] ?? false);
        }
    }

    /** Whether a part of the profile is shown; a part added since takes its default. */
    public function shows(string $part): bool
    {
        return $this->parts[$part] ?? self::PARTS[$part] ?? false;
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

    public function getFork(): ?string
    {
        return $this->fork;
    }

    public function getForkReadAt(): ?\DateTimeImmutable
    {
        return $this->forkReadAt;
    }

    public function getForkProblem(): ?string
    {
        return $this->forkProblem;
    }

    /** Reads the profile from a repository from now on, or no longer (null). */
    public function followFork(?string $fork): void
    {
        $this->fork = $fork;
        $this->forkReadAt = null;
        $this->forkProblem = null;
    }

    /** Read whole; a repository that moved keeps the account alive, as a sync does (0043). */
    public function forkRead(\DateTimeImmutable $now, bool $moved): void
    {
        $this->forkReadAt = $now;
        $this->forkProblem = null;
        if ($moved) {
            $this->seen($now);
        }
    }

    public function forkFailed(string $problem): void
    {
        $this->forkProblem = $problem;
    }
}
