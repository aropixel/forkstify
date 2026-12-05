<?php

namespace App\Entity;

use App\Repository\FileVersionRepository;
use Doctrine\DBAL\Types\Types;
use Doctrine\ORM\Mapping as ORM;

/**
 * Every write of a file, kept (0042): the service store's history, in
 * place of git's.
 */
#[ORM\Entity(repositoryClass: FileVersionRepository::class)]
#[ORM\Index(columns: ['account_id', 'path', 'revision'])]
class FileVersion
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

    #[ORM\Column(type: Types::BIGINT)]
    private int $revision;

    #[ORM\Column(type: Types::TEXT, length: 16777215, nullable: true)]
    private ?string $content;

    #[ORM\Column(length: 64, nullable: true)]
    private ?string $sha256;

    #[ORM\Column(length: 64, nullable: true)]
    private ?string $basedOn;

    #[ORM\Column]
    private bool $deleted;

    #[ORM\ManyToOne]
    #[ORM\JoinColumn(onDelete: 'SET NULL')]
    private ?Device $device;

    #[ORM\Column]
    private \DateTimeImmutable $createdAt;

    public function __construct(Account $account, string $path, int $revision, ?string $content, ?string $basedOn, Device $device, \DateTimeImmutable $now)
    {
        $this->account = $account;
        $this->path = $path;
        $this->revision = $revision;
        $this->content = $content;
        $this->sha256 = null === $content ? null : hash('sha256', $content);
        $this->basedOn = null === $content ? null : $basedOn;
        $this->deleted = null === $content;
        $this->device = $device;
        $this->createdAt = $now;
    }

    public function getPath(): string
    {
        return $this->path;
    }

    public function getRevision(): int
    {
        return (int) $this->revision;
    }

    public function getContent(): ?string
    {
        return $this->content;
    }

    public function getBasedOn(): ?string
    {
        return $this->basedOn;
    }

    public function getDevice(): ?Device
    {
        return $this->device;
    }

    public function getCreatedAt(): \DateTimeImmutable
    {
        return $this->createdAt;
    }
}
