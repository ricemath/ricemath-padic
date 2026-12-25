# Methods of src/gamma.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## morita_gamma

What it calculates: A unit (valuation 0). Its precision is capped near 2^20 residues.

Equation: Gamma_p(n) = (-1)^n prod of j for 1 <= j < n, p not dividing j; extended by continuity.

Steps of the code: Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

Valid range: `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

Errors: it fails when The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## factorial_unit

What it calculates: A p-adic number with valuation 0 and precision `prec`.

Equation: unit part of n! = n! / p^v_p(n!), modulo p^prec.

Steps of the code: Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

Valid range: `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` is not prime or is above 2^20, or `prec` is out of range.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## factorial_padic

What it calculates: A p-adic number with precision `prec`.

Equation: n! = p^v_p(n!) * (unit part of n!).

Steps of the code: Use Legendre's formula for the power and `factorial_unit` for the digits.

Valid range: `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## binomial_padic

What it calculates: A p-adic number with precision `prec`.

Equation: C(n,k) = n! / (k! (n-k)!).

Steps of the code: Divide the factorial units and use the binomial valuation.

Valid range: `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
