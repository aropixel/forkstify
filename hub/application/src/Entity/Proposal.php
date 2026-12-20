<?php

namespace App\Entity;

use Doctrine\ORM\Mapping as ORM;

/** A pull request towards the reference (0041, 0042). */
#[ORM\Entity]
class Proposal
{
    public const OPEN = 'open';
    public const MERGED = 'merged';
    public const CLOSED = 'closed';

    #[ORM\Id]
    #[ORM\GeneratedValue]
    #[ORM\Column]
    private ?int $id = null;

    #[ORM\Column]
    private int $prNumber;

    #[ORM\Column(length: 255)]
    private string $url;

    #[ORM\Column(length: 10)]
    private string $state = self::OPEN;

    #[ORM\Column]
    private \DateTimeImmutable $createdAt;

    #[ORM\Column(nullable: true)]
    private ?\DateTimeImmutable $closedAt = null;

    public function __construct(int $prNumber, string $url)
    {
        $this->prNumber = $prNumber;
        $this->url = $url;
        $this->createdAt = new \DateTimeImmutable();
    }

    public function getPrNumber(): int
    {
        return $this->prNumber;
    }

    public function getUrl(): string
    {
        return $this->url;
    }

    public function getState(): string
    {
        return $this->state;
    }

    public function close(bool $merged): void
    {
        $this->state = $merged ? self::MERGED : self::CLOSED;
        $this->closedAt = new \DateTimeImmutable();
    }
}
