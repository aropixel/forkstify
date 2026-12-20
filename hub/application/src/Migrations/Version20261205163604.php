<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/**
 * Auto-generated Migration: Please modify to your needs!
 */
final class Version20261205163604 extends AbstractMigration
{
    public function getDescription(): string
    {
        return '';
    }

    public function up(Schema $schema): void
    {
        // this up() migration is auto-generated, please modify it to your needs
        $this->addSql('CREATE TABLE discography (slug VARCHAR(200) NOT NULL, current_id BIGINT NOT NULL, UNIQUE INDEX UNIQ_89B943E4F58A7A5C (current_id), PRIMARY KEY (slug)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE discography_version (id BIGINT AUTO_INCREMENT NOT NULL, slug VARCHAR(200) NOT NULL, content MEDIUMTEXT NOT NULL, sha256 VARCHAR(64) NOT NULL, source VARCHAR(10) NOT NULL, reference_commit VARCHAR(40) DEFAULT NULL, status VARCHAR(12) NOT NULL, created_at DATETIME NOT NULL, account_id BINARY(16) DEFAULT NULL, INDEX IDX_381EE69F989D9B627B00651C (slug, status), INDEX IDX_381EE69F9B6B5FBA (account_id), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE reference_state (id INT NOT NULL, commit VARCHAR(40) NOT NULL, taken_at DATETIME NOT NULL, PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('ALTER TABLE discography ADD CONSTRAINT FK_89B943E4F58A7A5C FOREIGN KEY (current_id) REFERENCES discography_version (id)');
        $this->addSql('ALTER TABLE discography_version ADD CONSTRAINT FK_381EE69F9B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE SET NULL');
    }

    public function down(Schema $schema): void
    {
        // this down() migration is auto-generated, please modify it to your needs
        $this->addSql('ALTER TABLE discography DROP FOREIGN KEY FK_89B943E4F58A7A5C');
        $this->addSql('ALTER TABLE discography_version DROP FOREIGN KEY FK_381EE69F9B6B5FBA');
        $this->addSql('DROP TABLE discography');
        $this->addSql('DROP TABLE discography_version');
        $this->addSql('DROP TABLE reference_state');
    }
}
