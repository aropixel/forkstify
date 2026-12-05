<?php

namespace App\Command;

use League\Bundle\OAuth2ServerBundle\Manager\ClientManagerInterface;
use League\Bundle\OAuth2ServerBundle\Model\Client;
use League\Bundle\OAuth2ServerBundle\ValueObject\Grant;
use League\Bundle\OAuth2ServerBundle\ValueObject\RedirectUri;
use League\Bundle\OAuth2ServerBundle\ValueObject\Scope;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;

/**
 * The forkstify app is a public client (no secret: it runs on the
 * listener's machine) that signs in through the browser with PKCE and
 * gets the code back on a loopback address, whatever its port (RFC 8252).
 */
#[AsCommand('app:oauth:client', "Create the forkstify app's OAuth client, if it is missing")]
final class OAuthClientCommand
{
    public const IDENTIFIER = 'forkstify-app';
    public const REDIRECT_URI = 'http://127.0.0.1/callback';
    public const SCOPE = 'sync';

    public function __construct(private readonly ClientManagerInterface $clients)
    {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        if (null !== $this->clients->find(self::IDENTIFIER)) {
            $io->note('The client is already there.');

            return 0;
        }

        $client = new Client('forkstify', self::IDENTIFIER, null);
        $client
            ->setRedirectUris(new RedirectUri(self::REDIRECT_URI))
            ->setGrants(new Grant('authorization_code'), new Grant('refresh_token'))
            ->setScopes(new Scope(self::SCOPE));
        $this->clients->save($client);
        $io->success('Client created.');

        return 0;
    }
}
