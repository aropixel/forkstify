<?php

namespace App\Entity;

use App\Repository\DiscographyVersionRepository;
use Doctrine\DBAL\Types\Types;
use Doctrine\ORM\Mapping as ORM;

/**
 * Every version of a shared discography received (0042), with its status
 * (0044). Its id is the feed's cursor, common to every account.
 */
#[ORM\Entity(repositoryClass: DiscographyVersionRepository::class)]
#[ORM\Index(columns: ['slug', 'status'])]
class DiscographyVersion
{
    public const CURRENT = 'current';
    public const SUPERSEDED = 'superseded';
    public const REJECTED = 'rejected';
    public const PENDING = 'pending';

    public const FROM_REFERENCE = 'reference';
    public const FROM_ACCOUNT = 'account';

    #[ORM\Id]
    #[ORM\GeneratedValue]
    #[ORM\Column(type: Types::BIGINT)]
    private ?int $id = null;

    #[ORM\Column(length: 200)]
    private string $slug;

    #[ORM\Column(type: Types::TEXT, length: 16777215)]
    private string $content;

    #[ORM\Column(length: 64)]
    private string $sha256;

    #[ORM\Column(length: 10)]
    private string $source;

    /** The reference's commit that holds this very content, once it does. */
    #[ORM\Column(length: 40, nullable: true)]
    private ?string $referenceCommit = null;

    /** Who sent it: emptied when the account is deleted, the MusicBrainz data stays (0042). */
    #[ORM\ManyToOne]
    #[ORM\JoinColumn(onDelete: 'SET NULL')]
    private ?Account $account;

    #[ORM\Column(length: 12)]
    private string $status;

    /** The pull request it went into (0041, 2). */
    #[ORM\ManyToOne]
    #[ORM\JoinColumn(onDelete: 'SET NULL')]
    private ?Proposal $proposal = null;

    #[ORM\Column]
    private \DateTimeImmutable $createdAt;

    private function __construct(string $slug, string $content, string $source, ?Account $account, string $status)
    {
        $this->slug = $slug;
        $this->content = $content;
        $this->sha256 = hash('sha256', $content);
        $this->source = $source;
        $this->account = $account;
        $this->status = $status;
        $this->createdAt = new \DateTimeImmutable();
    }

    public static function fromAccount(string $slug, string $content, Account $account, string $status): self
    {
        return new self($slug, $content, self::FROM_ACCOUNT, $account, $status);
    }

    public static function fromReference(string $slug, string $content, string $commit): self
    {
        $version = new self($slug, $content, self::FROM_REFERENCE, null, self::CURRENT);
        $version->referenceCommit = $commit;

        return $version;
    }

    public function getId(): int
    {
        return (int) $this->id;
    }

    public function getSlug(): string
    {
        return $this->slug;
    }

    public function getContent(): string
    {
        return $this->content;
    }

    public function getSha256(): string
    {
        return $this->sha256;
    }

    public function getSource(): string
    {
        return $this->source;
    }

    public function getAccount(): ?Account
    {
        return $this->account;
    }

    public function getStatus(): string
    {
        return $this->status;
    }

    public function setStatus(string $status): void
    {
        $this->status = $status;
    }

    public function getReferenceCommit(): ?string
    {
        return $this->referenceCommit;
    }

    public function getProposal(): ?Proposal
    {
        return $this->proposal;
    }

    public function proposedIn(Proposal $proposal): void
    {
        $this->proposal = $proposal;
    }

    /** The reference now holds this content. */
    public function inReference(string $commit): void
    {
        $this->referenceCommit = $commit;
    }
}
