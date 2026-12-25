# Methods of src/convert.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## from_integer

What it calculates: A p-adic number. The number 0 gives a zero with the stated precision.

Equation: n = p^v * (n / p^v), with the unit reduced modulo p^prec.

Steps of the code: Reduce `n` modulo `p^prec` and store the digits.

Valid range: `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.

## from_rational

What it calculates: A p-adic number.

Equation: num/den = p^(a-b) * (num/p^a) * (den/p^b)^(-1) mod p^prec.

Steps of the code: Divide `num` by `den` using exact modular arithmetic.

Valid range: `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

Source: the formula is published in the works listed in docs/bibliography/functions.toml; none of them was read, so the locator is missing and the function stays in docs/missing-citations.txt. No derivation is given here.
