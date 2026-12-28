<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** A mixture: a family code, the components, and the n by n interaction numbers (row by row) or null. */
final readonly class Mixture
{
    /**
     * @param list<Component> $components
     * @param list<float>|null $kij
     */
    public function __construct(public int $family, public array $components, public ?array $kij = null)
    {
    }
}
