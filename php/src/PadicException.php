<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** The one exception of this package. It holds the fields of the C error detail. */
final class PadicException extends \RuntimeException
{
    public const SET_EXPECTED = 1;
    public const SET_FOUND = 2;
    public const SET_INDEX = 4;
    public const SET_EXPECTED_VALUE = 8;
    public const SET_FOUND_VALUE = 16;

    /**
     * Hold the kind and the detail fields of a failed call.
     *
     * `expected`, `found` and `index` are raw 64-bit values: PHP shows them as signed integers.
     * `getCode()` returns the code of the C detail. The bits of `set` tell which of the optional fields the library wrote.
     */
    public function __construct(
        public readonly ErrorKind $kind,
        int $code = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        parent::__construct(
            sprintf('%s (code %d, field "%s"): %s', $kind->name, $code, $field, $reason),
            $code,
        );
    }

    /** Make the exception for an argument that PHP found wrong before the C call. */
    public static function invalid(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, ErrorKind::InvalidInput->value, 0, 0, 0, 0, 0.0, 0.0, $field, $reason);
    }
}
