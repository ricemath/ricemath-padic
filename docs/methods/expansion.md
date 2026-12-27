# Methods of src/expansion.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## digits

What it calculates: The count of digits written. A zero writes none.

Equation: unit = sum d_i p^i with 0 <= d_i < p.

Steps of the code: Read the unit in base `p`.

Valid range: `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

Errors: it fails when `out` is too short.

Definition: The base-p digits of the unit, least significant first, are the d_i of the equation: the code takes unit mod p, then divides by p, and repeats precision times. It writes the digits into the output slice and returns the count; it fails when the slice is shorter than the precision.

## from_digits

What it calculates: A p-adic number.

Equation: x = p^val * sum d_i p^i.

Steps of the code: Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

Valid range: `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

Errors: it fails when `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

Definition: The value is defined by the equation, with the digit count as the precision. The code checks that each digit is below p and stores the result in normal form.

## to_rational

What it calculates: A pair `(top, bottom)` with the bottom above 0.

Equation: the unique a/b with a = u b mod p^r and |a|, b <= floor(sqrt((p^r - 1)/2)), times p^v.

Steps of the code: Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

Valid range: `x`: a p-adic number with enough digits to hold the fraction.

Errors: it fails when No small enough fraction fits the digits, or the numbers do not fit 128 bits.

Derivation: Let m = p^r and u the unit mod m. Uniqueness: suppose a/b = a'/b' = u mod m, with |a|, |a'|, b, b' <= B = floor(sqrt((m - 1)/2)). Then a b' = a' b mod m (both equal u b b'), and |a b' - a' b| <= 2 B^2 <= m - 1, and m divides it, so it is 0: a/b = a'/b'. At most one fraction in lowest terms is the answer. Search: the extended Euclid algorithm on (m, u) gives the pairs (r_k, t_k) with r_k = u t_k mod m, and the products |r_k t_(k+1)| <= m; the first remainder r_k below the bound B gives the candidate a = r_k, b = t_k (sign changed so that b > 0). If the candidate has b <= B and gcd(a, b) = 1, it is the answer; if no remainder gives it, the function fails. The result is multiplied by p^v. Test: tests/citation_values.rs, `rational_reconstruction_round_trip`.

## mahler_coefficients

What it calculates: The count written (same as the input length).

Equation: a_k = sum over j of (-1)^(k-j) C(k,j) f(j): the forward differences of the values.

Steps of the code: Take repeated forward differences.

Valid range: `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

Errors: it fails when `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

Derivation: Let f(n) = sum over k of a_k C(n, k) (the Mahler series). The forward difference (D f)(n) = f(n + 1) - f(n) acts on the binomials by Pascal's rule C(n + 1, k) - C(n, k) = C(n, k - 1), so D C(n, k) = C(n, k - 1) and D C(n, 0) = 0. Applying D k times and evaluating at n = 0, C(0, j) = 0 for j > 0 and C(0, 0) = 1, so (D^k f)(0) = a_k. Since D = E - 1 with E the shift, D^k = sum over j of (-1)^(k-j) C(k, j) E^j, which gives a_k = sum over j of (-1)^(k-j) C(k, j) f(j). The code builds the forward differences by repeated subtraction, which gives the same numbers, and for each k stops at j = k. Test: tests/citation_values.rs, `mahler_coefficients_of_squares` (f(n) = n^2 has a_0 = 0, a_1 = 1, a_2 = 2, a_3 = 0).

## mahler_values

What it calculates: The count written.

Equation: f(n) = sum over k <= n of C(n,k) a_k.

Steps of the code: Sum with binomial weights, in place.

Valid range: `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

Errors: it fails when `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

Definition: The Mahler series of f is sum a_k C(x, k). For a whole number n the terms with k > n vanish, so f(n) is the finite sum of the equation. The code evaluates it in place with the binomial weights.
