<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/** The patches accounts make on the hub (0075). */
final class Version20261221100000 extends AbstractMigration
{
    public function getDescription(): string
    {
        return 'Hosted patches';
    }

    public function up(Schema $schema): void
    {
        $this->addSql('CREATE TABLE hosted_patch (id INT AUTO_INCREMENT NOT NULL, slug VARCHAR(60) NOT NULL, name VARCHAR(100) NOT NULL, kind VARCHAR(20) NOT NULL, version INT NOT NULL, content LONGTEXT NOT NULL, artists INT NOT NULL, links INT NOT NULL, picked_from VARCHAR(30) DEFAULT NULL, secret VARCHAR(32) NOT NULL, published TINYINT NOT NULL, created_at DATETIME NOT NULL, account_id BINARY(16) NOT NULL, INDEX IDX_18B50F059B6B5FBA (account_id), UNIQUE INDEX patch_slug (account_id, slug), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('ALTER TABLE hosted_patch ADD CONSTRAINT FK_18B50F059B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE');
    }

    public function down(Schema $schema): void
    {
        $this->addSql('DROP TABLE hosted_patch');
    }
}
