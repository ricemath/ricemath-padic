<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** A 128-bit integer as two raw 64-bit halves, low half first. */
final readonly class Int128
{
    public function __construct(
        public int $lo,
        public int $hi,
    ) {
    }

    /** Make the 128-bit integer of a PHP integer, with sign extension. */
    public static function fromInt(int $value): self
    {
        return new self($value, $value < 0 ? -1 : 0);
    }

    /** Make the 128-bit integer of a raw unsigned 64-bit value. */
    public static function fromU64(int $bits): self
    {
        return new self($bits, 0);
    }

    /** Return the value as a signed decimal string. */
    public function toSignedString(): string
    {
        if ($this->hi >= 0) {
            return $this->toUnsignedString();
        }
        $lo = ~$this->lo;
        $hi = ~$this->hi;
        $lo += 1;
        if ($lo === 0) {
            $hi = $hi === PHP_INT_MAX ? PHP_INT_MIN : $hi + 1;
        }
        return '-' . (new self($lo, $hi))->toUnsignedString();
    }

    /** Return the value as an unsigned decimal string. */
    public function toUnsignedString(): string
    {
        $limbs = [
            ($this->hi >> 32) & 0xFFFFFFFF,
            $this->hi & 0xFFFFFFFF,
            ($this->lo >> 32) & 0xFFFFFFFF,
            $this->lo & 0xFFFFFFFF,
        ];
        $digits = '';
        while ($limbs !== [0, 0, 0, 0]) {
            $rest = 0;
            foreach ($limbs as $i => $limb) {
                $current = ($rest << 32) | $limb;
                $limbs[$i] = intdiv($current, 1000000000);
                $rest = $current % 1000000000;
            }
            $digits = sprintf($limbs === [0, 0, 0, 0] ? '%d' : '%09d', $rest) . $digits;
        }
        return $digits === '' ? '0' : $digits;
    }

    /** Return the signed decimal string. */
    public function __toString(): string
    {
        return $this->toSignedString();
    }
}
