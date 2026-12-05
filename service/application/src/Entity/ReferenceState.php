<?php

namespace App\Entity;

use Doctrine\ORM\Mapping as ORM;

/** One row: the reference's last commit taken in, and when (0042). */
#[ORM\Entity]
class ReferenceState
{
    #[ORM\Id]
    #[ORM\Column]
    private int $id = 1;

    #[ORM\Column(length: 40)]
    private string $commit;

    #[ORM\Column]
    private \DateTimeImmutable $takenAt;

    public function __construct(string $commit)
    {
        $this->commit = $commit;
        $this->takenAt = new \DateTimeImmutable();
    }

    public function getCommit(): string
    {
        return $this->commit;
    }

    public function took(string $commit): void
    {
        $this->commit = $commit;
        $this->takenAt = new \DateTimeImmutable();
    }
}
