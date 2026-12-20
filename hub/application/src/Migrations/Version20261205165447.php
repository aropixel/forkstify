<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/**
 * Auto-generated Migration: Please modify to your needs!
 */
final class Version20261205165447 extends AbstractMigration
{
    public function getDescription(): string
    {
        return '';
    }

    public function up(Schema $schema): void
    {
        // this up() migration is auto-generated, please modify it to your needs
        $this->addSql('CREATE TABLE proposal (id INT AUTO_INCREMENT NOT NULL, pr_number INT NOT NULL, url VARCHAR(255) NOT NULL, state VARCHAR(10) NOT NULL, created_at DATETIME NOT NULL, closed_at DATETIME DEFAULT NULL, PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('ALTER TABLE discography_version ADD proposal_id INT DEFAULT NULL');
        $this->addSql('ALTER TABLE discography_version ADD CONSTRAINT FK_381EE69FF4792058 FOREIGN KEY (proposal_id) REFERENCES proposal (id) ON DELETE SET NULL');
        $this->addSql('CREATE INDEX IDX_381EE69FF4792058 ON discography_version (proposal_id)');
    }

    public function down(Schema $schema): void
    {
        // this down() migration is auto-generated, please modify it to your needs
        $this->addSql('DROP TABLE proposal');
        $this->addSql('ALTER TABLE discography_version DROP FOREIGN KEY FK_381EE69FF4792058');
        $this->addSql('DROP INDEX IDX_381EE69FF4792058 ON discography_version');
        $this->addSql('ALTER TABLE discography_version DROP proposal_id');
    }
}
