<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** The kind of a failed call, as the C library names it. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;

    /** Return the kind for a C status code; a code that is not known gives UnknownError. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xFF) ?? self::UnknownError;
    }
}
