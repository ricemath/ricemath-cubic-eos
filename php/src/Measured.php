<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** A number with a standard deviation. A standard deviation of 0 means an exact number. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}
