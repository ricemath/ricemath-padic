# Methods of src/hensel.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## roots_mod_p

What it calculates: The count of roots, listed once each in rising order.

Equation: the residues r in [0, p) with f(r) = 0 mod p.

Steps of the code: Test every residue.

Valid range: `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

Errors: it fails when `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

Definition: The roots modulo p are defined as the residues r with f(r) = 0 mod p. The code tests every residue from 0 to p-1 and writes the roots in increasing order, so it needs p up to 2^20.

## hensel_lift

What it calculates: A p-adic number with absolute precision `prec`.

Equation: t <- t - f(t)/f'(t) mod p^prec, from a root a0 mod p with f'(a0) != 0 mod p.

Steps of the code: Newton's method modulo `p^prec`.

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## hensel_lift_general

What it calculates: A p-adic number with absolute precision `prec`.

Equation: Newton step with the power of p of f'(t) divided out.

Steps of the code: Newton's method after dividing out the power of `p` of the derivative.

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

Errors: it fails when An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## simple_roots

What it calculates: The count of roots, in order modulo `p`. Double roots are skipped.

Equation: the roots modulo p with f' != 0 mod p, each lifted.

Steps of the code: Find roots modulo `p` and lift each with Newton's method.

Valid range: `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

Errors: it fails when An input is out of range, or every coefficient is divisible by `p`.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## newton_polygon

What it calculates: The count of corner points written. Each is a pair (index, valuation).

Equation: the lower convex hull of the points (i, v_p(c_i)).

Steps of the code: Take the lower convex hull of the points (index, valuation of the coefficient).

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

Errors: it fails when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## root_valuations

What it calculates: The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

Equation: the valuations of the roots are the negatives of the slopes of the Newton polygon.

Steps of the code: Read the slopes of the Newton polygon.

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

Errors: it fails when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## roots_in_zp

What it calculates: The count of roots found.

Equation: all the roots of f in Z_p to the given precision.

Steps of the code: Search digit by digit and lift each branch.

Valid range: `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

Errors: it fails when An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
