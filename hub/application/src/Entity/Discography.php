<?php

namespace App\Entity;

use Doctrine\ORM\Mapping as ORM;

/** The version in force of an artist's shared discography (0042). */
#[ORM\Entity]
class Discography
{
    #[ORM\Id]
    #[ORM\Column(length: 200)]
    private string $slug;

    #[ORM\OneToOne]
    #[ORM\JoinColumn(nullable: false, unique: true)]
    private DiscographyVersion $current;

    public function __construct(string $slug, DiscographyVersion $current)
    {
        $this->slug = $slug;
        $this->current = $current;
    }

    public function getSlug(): string
    {
        return $this->slug;
    }

    public function getCurrent(): DiscographyVersion
    {
        return $this->current;
    }

    public function bringIntoForce(DiscographyVersion $version): void
    {
        if ($this->current !== $version) {
            $this->current->setStatus(DiscographyVersion::SUPERSEDED);
        }
        $version->setStatus(DiscographyVersion::CURRENT);
        $this->current = $version;
    }
}
