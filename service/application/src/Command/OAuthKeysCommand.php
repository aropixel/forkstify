<?php

namespace App\Command;

use App\OAuth\KeyPair;
use Symfony\Component\Console\Attribute\AsCommand;
use Symfony\Component\Console\Style\SymfonyStyle;
use Symfony\Component\DependencyInjection\Attribute\Autowire;

#[AsCommand('app:oauth:keys', 'Make the key pair that signs the OAuth tokens, if it is missing')]
final class OAuthKeysCommand
{
    public function __construct(
        #[Autowire('%env(resolve:OAUTH_PRIVATE_KEY)%')] private readonly string $privateKey,
        #[Autowire('%env(resolve:OAUTH_PUBLIC_KEY)%')] private readonly string $publicKey,
    ) {
    }

    public function __invoke(SymfonyStyle $io): int
    {
        if (KeyPair::ensure($this->privateKey, $this->publicKey)) {
            $io->success('Key pair written.');
        } else {
            $io->note('The key pair is already there.');
        }

        return 0;
    }
}
