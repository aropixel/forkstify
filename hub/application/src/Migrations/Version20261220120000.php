<?php

declare(strict_types=1);

namespace App\Migrations;

use App\Account\Handle;
use App\Entity\Account;
use Doctrine\DBAL\Schema\Schema;
use Doctrine\Migrations\AbstractMigration;

/**
 * An account gains a handle, a name shown, a few words, a public flag
 * and the switch of each part of its profile (0079, 4; 0074). The accounts already there take their address's first part
 * as their name and a handle proposed from it.
 */
final class Version20261220120000 extends AbstractMigration
{
    public function getDescription(): string
    {
        return 'Accounts: handle, name, about, public, parts';
    }

    public function up(Schema $schema): void
    {
        $this->addSql('ALTER TABLE account ADD handle VARCHAR(30) DEFAULT NULL, ADD name VARCHAR(60) DEFAULT NULL, ADD public TINYINT(1) DEFAULT 0 NOT NULL, ADD about VARCHAR(160) DEFAULT \'\' NOT NULL, ADD parts JSON DEFAULT NULL');
    }

    public function postUp(Schema $schema): void
    {
        $taken = [];
        foreach ($this->connection->fetchAllAssociative('SELECT id, email FROM account ORDER BY created_at') as $row) {
            $name = substr(explode('@', (string) $row['email'])[0], 0, 60);
            $handle = Handle::propose($name, static fn (string $h): bool => isset($taken[$h]));
            $taken[$handle] = true;
            $this->connection->update('account', ['handle' => $handle, 'name' => $name, 'parts' => json_encode(Account::PARTS)], ['id' => $row['id']]);
        }
        $this->connection->executeStatement('ALTER TABLE account MODIFY handle VARCHAR(30) NOT NULL, MODIFY name VARCHAR(60) NOT NULL, MODIFY parts JSON NOT NULL');
        $this->connection->executeStatement('CREATE UNIQUE INDEX UNIQ_7D3656A4918020D9 ON account (handle)');
    }

    public function down(Schema $schema): void
    {
        $this->addSql('DROP INDEX UNIQ_7D3656A4918020D9 ON account');
        $this->addSql('ALTER TABLE account DROP handle, DROP name, DROP public, DROP about, DROP parts');
    }
}
