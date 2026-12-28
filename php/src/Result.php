<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** A result with several named parts. The names are lowerCamelCase, for example `zLiquid`. */
final readonly class Result
{
    /** @param array<string, mixed> $values */
    public function __construct(public array $values)
    {
    }

    /** Read one part by name. */
    public function get(string $name): mixed
    {
        if (!array_key_exists($name, $this->values)) {
            throw CubicEosException::of(ErrorKind::BadArgument, "the result has no part named {$name}");
        }

        return $this->values[$name];
    }
}
