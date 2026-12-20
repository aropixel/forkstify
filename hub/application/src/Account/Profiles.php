<?php

namespace App\Account;

use App\Entity\Account;
use App\Entity\FormerHandle;
use App\Repository\AccountRepository;
use Doctrine\ORM\EntityManagerInterface;

/** Who a handle in an address is (0079, 4): an account, or the handle to go to instead. */
final class Profiles
{
    public function __construct(
        private readonly AccountRepository $accounts,
        private readonly EntityManagerInterface $entities,
    ) {
    }

    /** @return Account|string|null the account; the handle to redirect to (left, or in capitals); nobody */
    public function find(string $handle): Account|string|null
    {
        $lower = strtolower($handle);
        $account = $this->accounts->findOneBy(['handle' => $lower]);
        if (null !== $account) {
            return $lower === $handle ? $account : $lower;
        }
        $former = $this->entities->find(FormerHandle::class, $lower);

        return null !== $former && $former->getUntil() > new \DateTimeImmutable() ? $former->getAccount()->getHandle() : null;
    }
}
