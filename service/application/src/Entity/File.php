<?php

namespace App\Entity;

use App\Repository\FileRepository;
use Doctrine\DBAL\Types\Types;
use Doctrine\ORM\Mapping as ORM;

/**
 * One synced file of a catalog, as the app has it on disk (0040): the
 * service keeps its text and does not read it.
 */
#[ORM\Entity(repositoryClass: FileRepository::class)]
#[ORM\UniqueConstraint(columns: ['account_id', 'path'])]
#[ORM\Index(columns: ['account_id', 'revision'])]
class File
{
    #[ORM\Id]
    #[ORM\GeneratedValue]
    #[ORM\Column(type: Types::BIGINT)]
    private ?int $id = null;

    #[ORM\ManyToOne]
    #[ORM\JoinColumn(nullable: false, onDelete: 'CASCADE')]
    private Account $account;

    #[ORM\Column(length: 255)]
    private string $path;

    #[ORM\Column(type: Types::TEXT, length: 16777215)]
    private string $content = '';

    #[ORM\Column(length: 64)]
    private string $sha256 = '';

    #[ORM\Column(type: Types::BIGINT)]
    private int $revision = 0;

    /** A card's reference commit: what the edit was made on. */
    #[ORM\Column(length: 64, nullable: true)]
    private ?string $basedOn = null;

    /** A deletion leaves a trace, so the feed can tell the other machines. */
    #[ORM\Column]
    private bool $deleted = false;

    #[ORM\Column]
    private \DateTimeImmutable $updatedAt;

    #[ORM\ManyToOne]
    #[ORM\JoinColumn(onDelete: 'SET NULL')]
    private ?Device $updatedBy = null;

    public function __construct(Account $account, string $path)
    {
        $this->account = $account;
        $this->path = $path;
        $this->updatedAt = new \DateTimeImmutable();
    }

    public function getPath(): string
    {
        return $this->path;
    }

    public function getContent(): ?string
    {
        return $this->deleted ? null : $this->content;
    }

    public function getRevision(): int
    {
        return (int) $this->revision;
    }

    public function getBasedOn(): ?string
    {
        return $this->basedOn;
    }

    public function isDeleted(): bool
    {
        return $this->deleted;
    }

    /** The same text, and deleted or not alike: writing it again changes nothing. */
    public function holds(?string $content, ?string $basedOn): bool
    {
        return null === $content
            ? $this->deleted
            : !$this->deleted && $this->content === $content && $this->basedOn === $basedOn;
    }

    /** @param ?string $content null deletes the file */
    public function write(?string $content, ?string $basedOn, int $revision, Device $device, \DateTimeImmutable $now): void
    {
        $this->deleted = null === $content;
        $this->content = $content ?? '';
        $this->sha256 = null === $content ? '' : hash('sha256', $content);
        $this->basedOn = null === $content ? null : $basedOn;
        $this->revision = $revision;
        $this->updatedBy = $device;
        $this->updatedAt = $now;
    }
}
