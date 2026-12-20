<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/** The handles an account left, kept a year as its own (0079, 4). */
final class Version20261220150000 extends AbstractMigration
{
    public function getDescription(): string
    {
        return 'Former handles';
    }

    public function up(Schema $schema): void
    {
        $this->addSql('CREATE TABLE former_handle (handle VARCHAR(30) NOT NULL, until DATETIME NOT NULL, account_id BINARY(16) NOT NULL, INDEX IDX_74AD9EA89B6B5FBA (account_id), PRIMARY KEY (handle)) DEFAULT CHARACTER SET utf8mb4');
        $this->addSql('ALTER TABLE former_handle ADD CONSTRAINT FK_74AD9EA89B6B5FBA FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE');
    }

    public function down(Schema $schema): void
    {
        $this->addSql('DROP TABLE former_handle');
    }
}
