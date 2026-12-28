<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Padic\ErrorKind;
use RiceMath\Padic\Int128;
use RiceMath\Padic\Padic;
use RiceMath\Padic\PadicException;
use RiceMath\Padic\Value;

/** Return the exception that a call throws, or fail when it throws nothing. */
function thrown(callable $call): PadicException
{
    try {
        $call();
    } catch (PadicException $error) {
        return $error;
    }
    check(false, 'no exception');
}

check(Padic::version() !== '', 'version is empty');
check(Padic::errorKind(2) === 2 && Padic::errorKind(2 + 256 * 3) === 2, 'errorKind');
check(Padic::errorKindName(2) === 'no_value', 'errorKindName: ' . Padic::errorKindName(2));

$error = thrown(static fn () => Padic::valuation(5, 0));
check($error->kind === ErrorKind::NoValue, 'kind of valuation(5, 0)');
check($error->getCode() !== 0 && $error->reason !== '', 'code and reason of valuation(5, 0)');
check(str_contains($error->getMessage(), $error->reason), 'the message holds the reason');

$error = thrown(static fn () => Padic::valuation(4, 12));
check($error->kind === ErrorKind::InvalidInput, 'kind of a prime that is not prime');
check($error->field === 'p' && $error->getCode() === 257, 'field and set bits: ' . $error->getMessage());

$error = thrown(static fn () => Padic::digits(Padic::fromInteger(5, 7, 4), -1));
check($error->kind === ErrorKind::InvalidInput && $error->field === 'capacity', 'negative capacity');
$error = thrown(static fn () => Padic::fromInteger(5, 7, -1));
check($error->field === 'prec', 'negative precision');
$error = thrown(static fn () => Padic::inverse(Padic::zero(5, 3)));
check($error->kind === ErrorKind::NoValue, 'inverse of zero');

check(ErrorKind::fromCode(99) === ErrorKind::UnknownError, 'an unknown kind');

$x = Padic::newPadic(5, 0, 2, 4);
check($x == new Value(5, 2, 0, 4), 'newPadic');
$zero = Padic::zero(5, 3);
check($zero->unit === 0 && $zero->prec === 0 && $zero->val === 3, 'zero');
check(Padic::add($x, $x)->unit === 4, 'add');
check(Padic::isSquare(Padic::fromInteger(5, 4, 4)), 'isSquare');
check(!Padic::isSquare(Padic::fromInteger(5, 2, 4)), 'not a square');

// Int128 text.
check((string) Int128::fromInt(-3) === '-3', 'Int128 -3');
check(Int128::fromInt(0)->toUnsignedString() === '0', 'Int128 0');
check((new Int128(0, 1))->toUnsignedString() === '18446744073709551616', 'Int128 2^64');
check((new Int128(-1, -1))->toUnsignedString() === '340282366920938463463374607431768211455', 'Int128 max unsigned');
check((string) (new Int128(0, PHP_INT_MIN)) === '-170141183460469231731687303715884105728', 'Int128 min');
check((string) Padic::toRational(Padic::fromRational(5, 1, 3, 4)) === '1/3', 'toRational');
check(Padic::valuation(5, new Int128(0, 1)) === 0, 'valuation of 2^64');
echo "PHP errors: PASS\n";
