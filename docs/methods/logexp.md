# Methods of src/logexp.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## log

What it calculates: A p-adic number known to the relative precision of `x`.

Equation: log(1 + t) = sum (-1)^(k+1) t^k / k; log(u) = log(u^(p-1)) / (p - 1).

Steps of the code: Use the series on the unit part. The factors `p` and `-1` give 0.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## exp

What it calculates: A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

Equation: exp(x) = sum x^k / k!, for v(x) >= 1 (p odd) or v(x) >= 2 (p = 2).

Steps of the code: Sum the series `x^k / k!`.

Valid range: `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

Errors: it fails when `x` is outside the range where the series converges.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## principal_unit

What it calculates: A number that is 1 modulo `p` (modulo 4 for prime 2).

Equation: u / omega(u), with omega the Teichmuller factor.

Steps of the code: Divide by the Teichmuller factor of the unit.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## unit_power

What it calculates: A p-adic number.

Equation: x^a = lim x^(a_n) for whole numbers a_n that tend to a.

Steps of the code: Raise `x` to a whole power that agrees with `a` to the needed digits.

Valid range: `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

Errors: it fails when `x` is not close to 1, `a` has a negative valuation, or the primes differ.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## principal_root

What it calculates: The one root that is also close to 1.

Equation: x^(1/n) = x^(n^(-1) mod p^prec) for a principal unit x.

Steps of the code: Raise `x` to the inverse of `n` modulo `p^precision`.

Valid range: `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

Errors: it fails when `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## nth_root_count

What it calculates: A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

Equation: the number of n-th roots of 1 in Z_p: gcd(n, p - 1) (p odd).

Steps of the code: Compute the greatest common divisor.

Valid range: `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

Errors: it fails when `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## is_nth_power

What it calculates: `true` or `false`.

Equation: n divides v(x) and the residue of the unit is an n-th power.

Steps of the code: Check that `n` divides the valuation and that the residue is an n-th power.

Valid range: `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

Errors: it fails when `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## nth_root

What it calculates: A root with the relative precision of `x`.

Equation: root of the residue lifted by Newton's method.

Steps of the code: Take the root of the residue, then lift it with Newton's method.

Valid range: `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

Errors: it fails when `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
