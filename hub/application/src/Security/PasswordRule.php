<?php

namespace App\Security;

use Symfony\Component\Validator\Constraint;
use Symfony\Component\Validator\Constraints as Assert;

/** What a password must be, at sign-up as at a reset. */
final class PasswordRule
{
    /** @return list<Constraint> */
    public static function constraints(): array
    {
        return [
            new Assert\Length(min: 10, max: 4096, minMessage: 'The password needs 10 characters at least.'),
            new Assert\NotCompromisedPassword(message: 'This password appeared in a data breach. Choose another.', skipOnError: true),
        ];
    }
}
