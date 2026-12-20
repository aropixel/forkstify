<?php

namespace App\Tests\Catalog;

use App\Catalog\Familiarity;
use Devium\Toml\Toml;
use PHPUnit\Framework\TestCase;

/** The core's cases, read by learned.rs as well (0079, 1). */
final class FamiliarityTest extends TestCase
{
    public function testTheCoresCases(): void
    {
        $cases = json_decode((string) file_get_contents(__DIR__.'/../fixtures/familiarity.json'), true, flags: \JSON_THROW_ON_ERROR)['cases'];
        self::assertNotEmpty($cases);
        foreach ($cases as $case) {
            $got = Familiarity::of(Toml::decode($case['learned'], asArray: true), new \DateTimeImmutable($case['today'].' 12:00', new \DateTimeZone('UTC')));
            self::assertEqualsWithDelta($case['familiarity'], $got, 1e-4, $case['case']);
            self::assertSame($case['of_5'], Familiarity::outOf5($got), $case['case']);
        }
    }
}
