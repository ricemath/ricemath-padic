<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/**
 * A p-adic number: p^val * unit + O(p^(val + prec)).
 *
 * `p` and `unit` are raw unsigned 64-bit values, `prec` is an unsigned 32-bit value.
 * A zero has `unit` = `prec` = 0, and `val` is then its absolute precision.
 * The constructor does not check the number; the operations do.
 */
final readonly class Value
{
    public function __construct(
        public int $p,
        public int $unit,
        public int $val,
        public int $prec,
    ) {
    }
}
