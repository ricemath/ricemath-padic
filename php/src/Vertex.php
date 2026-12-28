<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** A vertex of a Newton polygon. */
final readonly class Vertex
{
    public function __construct(
        public int $degree,
        public int $valuation,
    ) {
    }
}
