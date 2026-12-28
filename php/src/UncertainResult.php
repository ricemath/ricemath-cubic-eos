<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** A value with its standard deviation and a note. Note 0 is normal; read `noteText` for the others. */
final readonly class UncertainResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
