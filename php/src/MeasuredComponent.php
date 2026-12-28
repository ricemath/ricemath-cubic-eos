<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** One substance whose three numbers each have a standard deviation. */
final readonly class MeasuredComponent
{
    public function __construct(public Measured $tc, public Measured $pc, public Measured $omega)
    {
    }
}
