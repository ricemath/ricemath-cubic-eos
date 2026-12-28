<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** One substance: critical temperature (K), critical pressure (Pa) and acentric factor. */
final readonly class Component
{
    public function __construct(public float $tc, public float $pc, public float $omega)
    {
    }
}
