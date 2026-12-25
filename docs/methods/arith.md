# Methods of src/arith.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## neg

What it calculates: The negative of `x`, with the same precision.

Equation: -(p^v u) = p^v (p^prec - u) for u != 0; the zero stays zero.

Steps of the code: Subtract the unit from `p^precision` and keep the valuation.

Valid range: `x`: a p-adic number.

Errors: it fails when It never fails.

Derivation: The unit is known modulo p^prec, so -u is the residue p^prec - u in [1, p^prec - 1] when u != 0. It has the same valuation and precision because p does not divide it when p does not divide u. Zero has the unit 0 and is unchanged.

## add

What it calculates: The sum. It keeps the smaller absolute precision.

Equation: (p^a u) + (p^b w), known to the smaller absolute precision.

Steps of the code: Add the aligned digits and cut to the smaller precision.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range (beyond 2^30).

Derivation: Let A and B be the absolute precisions. The operands are known modulo p^A and p^B, so the sum is known modulo p^min(A,B). The code writes both integers on the scale p^min(a,b), adds them, cuts the sum modulo p^min(A,B), and moves the factors of p of the sum into the valuation. The error terms add to a multiple of p^min(A,B), so no digit beyond this bound is claimed.

## sub

What it calculates: The difference. It keeps the smaller absolute precision.

Equation: a - b = a + (-b).

Steps of the code: Add `a` and the negation of `b`.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range.

Derivation: Subtraction is defined as the sum of a and the negation of b. The derivation of add and neg applies, and the precision rule is the same as for the sum.

## mul

What it calculates: The product. It keeps the smaller relative precision (number of good digits).

Equation: (p^a u)(p^b w) = p^(a+b) (u w); relative precision is the smaller of the two.

Steps of the code: Multiply the units, add the valuations and cut to the smaller precision.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range.

Derivation: Let u = u0 + p^r s and w = w0 + p^t q with r <= t. Then u w = u0 w0 + p^r (s w0 + ...) so u w = u0 w0 modulo p^r because every other term has a factor p^r. So the product unit is known to r = min of the two relative precisions. The code multiplies the units in u128, reduces modulo p^r, and adds the valuations.

## div

What it calculates: The quotient. It keeps the smaller relative precision.

Equation: a / b = a * b^(-1).

Steps of the code: Multiply `a` by the inverse of the unit of `b`.

Valid range: `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

Errors: it fails when The primes differ, `b` is a zero, or the result power is out of range.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## inverse

What it calculates: The inverse, with the same relative precision.

Equation: (p^v u)^(-1) = p^(-v) u^(-1), with u u^(-1) = 1 mod p^prec.

Steps of the code: Invert the unit modulo `p^precision` and negate the valuation.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## pow

What it calculates: `x` to the power `e`, with the same relative precision.

Equation: x^e, with e a signed whole number.

Steps of the code: Repeated squaring modulo `p^precision`.

Valid range: `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

Errors: it fails when `x` is a zero and `e` is 0 or less, or the result power is out of range.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
