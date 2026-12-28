<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** The one exception of the package. It holds the kind and the fields of the C error detail. */
final class CubicEosException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $argumentPosition = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $kind->value);
    }

    /** Make an exception for a PHP-side fault, with no C detail. */
    public static function of(ErrorKind $kind, string $message): self
    {
        return new self($kind, $message);
    }

    /** Make an exception from a return code and the C error detail struct. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $kind = ErrorKind::tryFrom($code & 255) ?? ErrorKind::UnknownError;
        $set = (int) $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $text = $kind->name . ($field !== '' ? " in {$field}" : '') . ($reason !== '' ? ": {$reason}" : '');

        return new self(
            $kind,
            $text,
            ($code >> 8) - 1,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }
}
