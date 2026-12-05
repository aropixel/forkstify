<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/**
 * Auto-generated Migration: Please modify to your needs!
 */
final class Version20261205161034 extends AbstractMigration
{
    public function getDescription(): string
    {
        return '';
    }

    public function up(Schema $schema): void
    {
        // this up() migration is auto-generated, please modify it to your needs
        $this->addSql('CREATE TABLE account (id BINARY(16) NOT NULL, email VARCHAR(180) NOT NULL, password VARCHAR(255) NOT NULL, email_verified_at DATETIME DEFAULT NULL, revision BIGINT NOT NULL, created_at DATETIME NOT NULL, last_seen_at DATETIME DEFAULT NULL, UNIQUE INDEX UNIQ_7D3656A4E7927C74 (email), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE device (id BINARY(16) NOT NULL, name VARCHAR(100) NOT NULL, platform VARCHAR(40) NOT NULL, app_version VARCHAR(40) NOT NULL, created_at DATETIME NOT NULL, last_sync_at DATETIME DEFAULT NULL, revoked_at DATETIME DEFAULT NULL, account_id BINARY(16) NOT NULL, INDEX IDX_92FB68E9B6B5FBA (account_id), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE file (id BIGINT AUTO_INCREMENT NOT NULL, path VARCHAR(255) NOT NULL, content MEDIUMTEXT NOT NULL, sha256 VARCHAR(64) NOT NULL, revision BIGINT NOT NULL, based_on VARCHAR(64) DEFAULT NULL, deleted TINYINT NOT NULL, updated_at DATETIME NOT NULL, account_id BINARY(16) NOT NULL, updated_by_id BINARY(16) DEFAULT NULL, INDEX IDX_8C9F36109B6B5FBA6D6315CC (account_id, revision), UNIQUE INDEX UNIQ_8C9F36109B6B5FBAB548B0F (account_id, path), INDEX IDX_8C9F36109B6B5FBA (account_id), INDEX IDX_8C9F3610896DBBDE (updated_by_id), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE file_version (id BIGINT AUTO_INCREMENT NOT NULL, path VARCHAR(255) NOT NULL, revision BIGINT NOT NULL, content MEDIUMTEXT DEFAULT NULL, sha256 VARCHAR(64) DEFAULT NULL, based_on VARCHAR(64) DEFAULT NULL, deleted TINYINT NOT NULL, created_at DATETIME NOT NULL, account_id BINARY(16) NOT NULL, device_id BINARY(16) DEFAULT NULL, INDEX IDX_E47A6AF89B6B5FBAB548B0F6D6315CC (account_id, path, revision), INDEX IDX_E47A6AF89B6B5FBA (account_id), INDEX IDX_E47A6AF894A4C7D4 (device_id), PRIMARY KEY (id)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE oauth2_access_token (identifier CHAR(80) NOT NULL, expiry DATETIME NOT NULL, user_identifier VARCHAR(128) DEFAULT NULL, scopes TEXT DEFAULT NULL, revoked TINYINT NOT NULL, client VARCHAR(32) NOT NULL, INDEX IDX_454D9673C7440455 (client), PRIMARY KEY (identifier)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE oauth2_authorization_code (identifier CHAR(80) NOT NULL, expiry DATETIME NOT NULL, user_identifier VARCHAR(128) DEFAULT NULL, scopes TEXT DEFAULT NULL, revoked TINYINT NOT NULL, client VARCHAR(32) NOT NULL, INDEX IDX_509FEF5FC7440455 (client), PRIMARY KEY (identifier)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE oauth2_client (name VARCHAR(128) NOT NULL, secret VARCHAR(128) DEFAULT NULL, redirect_uris TEXT DEFAULT NULL, grants TEXT DEFAULT NULL, scopes TEXT DEFAULT NULL, active TINYINT NOT NULL, allow_plain_text_pkce TINYINT DEFAULT 0 NOT NULL, identifier VARCHAR(32) NOT NULL, PRIMARY KEY (identifier)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('CREATE TABLE oauth2_refresh_token (identifier CHAR(80) NOT NULL, expiry DATETIME NOT NULL, revoked TINYINT NOT NULL, access_token CHAR(80) DEFAULT NULL, INDEX IDX_4DD90732B6A2DD68 (access_token), PRIMARY KEY (identifier)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('ALTER TABLE device ADD CONSTRAINT FK_92FB68E9B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE');
        $this->addSql('ALTER TABLE file ADD CONSTRAINT FK_8C9F36109B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE');
        $this->addSql('ALTER TABLE file ADD CONSTRAINT FK_8C9F3610896DBBDE FOREIGN KEY (updated_by_id) REFERENCES device (id) ON DELETE SET NULL');
        $this->addSql('ALTER TABLE file_version ADD CONSTRAINT FK_E47A6AF89B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE');
        $this->addSql('ALTER TABLE file_version ADD CONSTRAINT FK_E47A6AF894A4C7D4 FOREIGN KEY (device_id) REFERENCES device (id) ON DELETE SET NULL');
        $this->addSql('ALTER TABLE oauth2_access_token ADD CONSTRAINT FK_454D9673C7440455 FOREIGN KEY (client) REFERENCES oauth2_client (identifier) ON DELETE CASCADE');
        $this->addSql('ALTER TABLE oauth2_authorization_code ADD CONSTRAINT FK_509FEF5FC7440455 FOREIGN KEY (client) REFERENCES oauth2_client (identifier) ON DELETE CASCADE');
        $this->addSql('ALTER TABLE oauth2_refresh_token ADD CONSTRAINT FK_4DD90732B6A2DD68 FOREIGN KEY (access_token) REFERENCES oauth2_access_token (identifier) ON DELETE SET NULL');
    }

    public function down(Schema $schema): void
    {
        // this down() migration is auto-generated, please modify it to your needs
        $this->addSql('ALTER TABLE device DROP FOREIGN KEY FK_92FB68E9B6B5FBA');
        $this->addSql('ALTER TABLE file DROP FOREIGN KEY FK_8C9F36109B6B5FBA');
        $this->addSql('ALTER TABLE file DROP FOREIGN KEY FK_8C9F3610896DBBDE');
        $this->addSql('ALTER TABLE file_version DROP FOREIGN KEY FK_E47A6AF89B6B5FBA');
        $this->addSql('ALTER TABLE file_version DROP FOREIGN KEY FK_E47A6AF894A4C7D4');
        $this->addSql('ALTER TABLE oauth2_access_token DROP FOREIGN KEY FK_454D9673C7440455');
        $this->addSql('ALTER TABLE oauth2_authorization_code DROP FOREIGN KEY FK_509FEF5FC7440455');
        $this->addSql('ALTER TABLE oauth2_refresh_token DROP FOREIGN KEY FK_4DD90732B6A2DD68');
        $this->addSql('DROP TABLE account');
        $this->addSql('DROP TABLE device');
        $this->addSql('DROP TABLE file');
        $this->addSql('DROP TABLE file_version');
        $this->addSql('DROP TABLE oauth2_access_token');
        $this->addSql('DROP TABLE oauth2_authorization_code');
        $this->addSql('DROP TABLE oauth2_client');
        $this->addSql('DROP TABLE oauth2_refresh_token');
    }
}
