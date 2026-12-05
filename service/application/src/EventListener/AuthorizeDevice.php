<?php

namespace App\EventListener;

use App\Command\OAuthClientCommand;
use App\Entity\Account;
use App\Entity\Device;
use Doctrine\ORM\EntityManagerInterface;
use League\Bundle\OAuth2ServerBundle\Event\AuthorizationRequestResolveEvent;
use League\Bundle\OAuth2ServerBundle\OAuth2Events;
use Symfony\Bundle\SecurityBundle\Security;
use Symfony\Component\EventDispatcher\Attribute\AsEventListener;
use Symfony\Component\HttpFoundation\RequestStack;

/**
 * The account signed in on the page authorizes a new device: the app
 * names it in the authorize request (device_name, platform, app_version),
 * and the code, then the tokens, are issued to that device.
 *
 * No consent screen: the only client is the forkstify app, and the person
 * started the sign-in from it.
 */
#[AsEventListener(OAuth2Events::AUTHORIZATION_REQUEST_RESOLVE)]
final class AuthorizeDevice
{
    public function __construct(
        private readonly Security $security,
        private readonly RequestStack $requests,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    public function __invoke(AuthorizationRequestResolveEvent $event): void
    {
        $account = $this->security->getUser();
        if (!$account instanceof Account || OAuthClientCommand::IDENTIFIER !== $event->getClient()->getIdentifier()) {
            $event->resolveAuthorization(false);

            return;
        }

        $query = $this->requests->getCurrentRequest()?->query;
        $device = new Device(
            $account,
            trim((string) $query?->get('device_name', '')) ?: 'A computer',
            trim((string) $query?->get('platform', '')) ?: 'unknown',
            trim((string) $query?->get('app_version', '')) ?: '0.0.0',
        );
        $this->entities->persist($device);
        $this->entities->flush();

        $event->setUser($device);
        $event->resolveAuthorization(true);
    }
}
