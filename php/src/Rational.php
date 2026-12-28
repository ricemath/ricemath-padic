<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** An exact fraction of two 128-bit integers. */
final readonly class Rational
{
    public function __construct(
        public Int128 $numerator,
        public Int128 $denominator,
    ) {
    }

    /** Return the fraction with signed parts, for example "1/3". */
    public function __toString(): string
    {
        return $this->numerator->toSignedString() . '/' . $this->denominator->toSignedString();
    }
}
