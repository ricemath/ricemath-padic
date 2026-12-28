<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** The valuation of some roots of a polynomial, as a fraction, with the number of such roots. */
final readonly class RootValuation
{
    public function __construct(
        public int $numerator,
        public int $denominator,
        public int $multiplicity,
    ) {
    }
}
