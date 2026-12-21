<?php

namespace mysql;

use Castor\Attribute\AsArgsAfterOptionEnd;
use Castor\Attribute\AsTask;

use function Castor\context;
use function Castor\io;
use function docker\docker_compose;
use function docker\docker_compose_exec;

/**
 * Same idea as "castor builder -- <command>": proxies anything after "--" to
 * the mariadb client inside the mariadb container, in a non-interactive way with
 * the exit code propagated.
 *
 * castor mysql                       # interactive client
 * castor mysql -- "SELECT now();"    # one-shot query
 * castor mysql -- -e "SHOW TABLES"   # raw client arguments
 *
 * @param list<string> $params
 */
#[AsTask(description: 'Connect to the MariaDB database', aliases: ['mysql', 'db'])]
function client(#[AsArgsAfterOptionEnd] array $params = []): int
{
    $command = ['mariadb', '-uapp', '-papp', 'app'];

    if (!$params) {
        io()->title('Connecting to the MariaDB database');

        docker_compose(['exec', 'mariadb', ...$command], context()->toInteractive());

        return 0;
    }

    // Rebuild the query as a single argument, as the shell splits it into
    // multiple words ("castor mysql -- SELECT 1;" gives ['SELECT', '1;'])
    if (!str_starts_with((string) reset($params), '-')) {
        $params = ['-e', implode(' ', $params)];
    }

    return (int) docker_compose_exec([...$command, ...$params], context()->withInput(STDIN)->withAllowFailure(), service: 'mariadb')->getExitCode();
}
