<?php

namespace App\Entity;

use Doctrine\DBAL\Types\Types;
use Doctrine\ORM\Mapping as ORM;

/**
 * A patch an account made on the hub (0075): 0069's file, kept whole, at
 * `/@handle/patches/<slug>.toml`. Private until published — its private
 * address carries a key —, a copy of the catalog it was picked from.
 */
#[ORM\Entity]
#[ORM\UniqueConstraint(name: 'patch_slug', columns: ['account_id', 'slug'])]
class HostedPatch
{
    /** 0069, 5: what a patch may be. */
    public const KINDS = ['label', 'scene', 'era', 'family-tree', 'style'];

    #[ORM\Id]
    #[ORM\GeneratedValue]
    #[ORM\Column]
    private ?int $id = null;

    #[ORM\ManyToOne]
    #[ORM\JoinColumn(nullable: false, onDelete: 'CASCADE')]
    private Account $account;

    #[ORM\Column(length: 60)]
    private string $slug;

    #[ORM\Column(length: 100)]
    private string $name;

    #[ORM\Column(length: 20)]
    private string $kind;

    #[ORM\Column]
    private int $version = 1;

    /** The file, as the app reads it. */
    #[ORM\Column(type: Types::TEXT)]
    private string $content;

    #[ORM\Column]
    private int $artists;

    #[ORM\Column]
    private int $links;

    /** The handle of the profile it was picked from, as it was then. */
    #[ORM\Column(length: 30, nullable: true)]
    private ?string $pickedFrom;

    /** What the private address carries. */
    #[ORM\Column(length: 32)]
    private string $secret;

    #[ORM\Column]
    private bool $published = false;

    #[ORM\Column]
    private \DateTimeImmutable $createdAt;

    public function __construct(Account $account, string $slug, string $name, string $kind, string $content, int $artists, int $links, ?string $pickedFrom)
    {
        $this->account = $account;
        $this->slug = $slug;
        $this->name = $name;
        $this->kind = $kind;
        $this->content = $content;
        $this->artists = $artists;
        $this->links = $links;
        $this->pickedFrom = $pickedFrom;
        $this->secret = bin2hex(random_bytes(16));
        $this->createdAt = new \DateTimeImmutable();
    }

    public function getId(): ?int
    {
        return $this->id;
    }

    public function getAccount(): Account
    {
        return $this->account;
    }

    public function getSlug(): string
    {
        return $this->slug;
    }

    public function getName(): string
    {
        return $this->name;
    }

    public function getKind(): string
    {
        return $this->kind;
    }

    public function getVersion(): int
    {
        return $this->version;
    }

    public function getContent(): string
    {
        return $this->content;
    }

    public function getArtists(): int
    {
        return $this->artists;
    }

    public function getLinks(): int
    {
        return $this->links;
    }

    public function getPickedFrom(): ?string
    {
        return $this->pickedFrom;
    }

    public function getSecret(): string
    {
        return $this->secret;
    }

    public function isPublished(): bool
    {
        return $this->published;
    }

    public function publish(bool $published): void
    {
        $this->published = $published;
    }

    public function getCreatedAt(): \DateTimeImmutable
    {
        return $this->createdAt;
    }
}
