<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** The result of a propagate call: values, standard deviations, the slopes and the note. */
final readonly class Propagated
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<list<float>> $gradient one row for each result, one number for each input
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $gradient,
        public int $note,
        public string $noteText,
    ) {
    }
}
