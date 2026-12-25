# Methods of src/roots.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## sqrt

What it calculates: A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

Equation: sqrt(p^v u) = p^(v/2) sqrt(u), v even.

Steps of the code: Newton's method on the unit, then halve the valuation.

Valid range: `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

Errors: it fails when `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## is_square

What it calculates: `true` or `false`. A zero gives `true`.

Equation: v even and u a square modulo p (p odd) or modulo 8 (p = 2).

Steps of the code: Check that the valuation is even and the unit is a square.

Valid range: `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

Errors: it fails when Prime 2 with an even valuation and fewer than 3 good digits.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## teichmuller

What it calculates: A p-adic number. Input 0 gives a zero.

Equation: omega(a) = lim a^(p^n).

Steps of the code: Raise `a` to the power `p` again and again until the digits stop changing.

Valid range: `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## hilbert_symbol

What it calculates: `1` or `-1`.

Equation: (a, b)_p, the Hilbert symbol, by the standard formula with Legendre symbols.

Steps of the code: Use the standard formula with Legendre symbols.

Valid range: `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

Errors: it fails when The primes differ, a number is zero, or prime 2 has too few digits.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## square_class

What it calculates: A small whole number that stands for the class.

Equation: the class of x modulo squares, from v and the unit mod 8 (p = 2) or the residue (p odd).

Steps of the code: Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

Valid range: `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

Errors: it fails when `x` is a zero, or prime 2 has too few digits.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## form_discriminant

What it calculates: A small whole number (the class).

Equation: d = product of the diagonal entries, as a square class.

Steps of the code: Multiply the entries and take the square class.

Valid range: `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

Errors: it fails when `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## hasse_invariant

What it calculates: `1` or `-1`.

Equation: c = product over i < j of (a_i, a_j)_p.

Steps of the code: Multiply the Hilbert symbols of all pairs of entries.

Valid range: `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

Errors: it fails when `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## is_isotropic

What it calculates: `true` or `false`.

Equation: a form is isotropic by its dimension, discriminant and Hasse invariant.

Steps of the code: Use the size of the form, the discriminant and the Hasse invariant.

Valid range: `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

Errors: it fails when `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
