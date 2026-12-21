<?php

declare(strict_types=1);

namespace App\Migrations;

use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

final class Version20261221140000 extends AbstractMigration
{
    public function getDescription(): string
    {
        return 'Light accounts (0076, 1): the public repository a profile is read from.';
    }

    public function up(Schema $schema): void
    {
        $this->addSql('ALTER TABLE account ADD fork VARCHAR(255) DEFAULT NULL, ADD fork_read_at DATETIME DEFAULT NULL, ADD fork_problem VARCHAR(255) DEFAULT NULL');
    }

    public function down(Schema $schema): void
    {
        $this->addSql('ALTER TABLE account DROP fork, DROP fork_read_at, DROP fork_problem');
    }
}
