<?php

namespace App\Security;

use App\Entity\Device;
use App\Repository\DeviceRepository;
use Symfony\Component\Security\Core\Exception\UnsupportedUserException;
use Symfony\Component\Security\Core\Exception\UserNotFoundException;
use Symfony\Component\Security\Core\User\UserInterface;
use Symfony\Component\Security\Core\User\UserProviderInterface;
use Symfony\Component\Uid\Uuid;

/**
 * @implements UserProviderInterface<Device>
 */
final class DeviceProvider implements UserProviderInterface
{
    public function __construct(private readonly DeviceRepository $devices)
    {
    }

    public function loadUserByIdentifier(string $identifier): Device
    {
        $device = Uuid::isValid($identifier) ? $this->devices->find(Uuid::fromString($identifier)) : null;
        if (null === $device) {
            throw new UserNotFoundException();
        }

        return $device;
    }

    public function refreshUser(UserInterface $user): UserInterface
    {
        throw new UnsupportedUserException('The API is stateless.');
    }

    public function supportsClass(string $class): bool
    {
        return Device::class === $class;
    }
}
