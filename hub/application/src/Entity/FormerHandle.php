<?php

namespace App\Entity;

use Doctrine\ORM\Mapping as ORM;

/**
 * A handle an account left (0079, 4): its old address keeps leading to the
 * account, and nobody else takes it, until `until` — so that patches shared
 * by address keep working. The account may take it back.
 */
#[ORM\Entity]
class FormerHandle
{
    /** How long a handle left stays the account's. */
    public const KEPT = '+1 year';

    #[ORM\Id]
    #[ORM\Column(length: 30)]
    private string $handle;

    #[ORM\ManyToOne]
    #[ORM\JoinColumn(nullable: false, onDelete: 'CASCADE')]
    private Account $account;

    #[ORM\Column]
    private \DateTimeImmutable $until;

    public function __construct(string $handle, Account $account, \DateTimeImmutable $now)
    {
        $this->handle = $handle;
        $this->account = $account;
        $this->until = $now->modify(self::KEPT);
    }

    public function getHandle(): string
    {
        return $this->handle;
    }

    public function getAccount(): Account
    {
        return $this->account;
    }

    public function getUntil(): \DateTimeImmutable
    {
        return $this->until;
    }
}
