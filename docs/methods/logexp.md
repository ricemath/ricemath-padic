# Methods of src/logexp.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## log

What it calculates: A p-adic number known to the relative precision of `x`.

Equation: log(1 + t) = sum (-1)^(k+1) t^k / k; log(u) = log(u^(p-1)) / (p - 1).

Steps of the code: Use the series on the unit part. The factors `p` and `-1` give 0.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Derivation: For x = p^v u with u = w (1 + t), w the Teichmuller factor and 1 + t a principal unit (v(t) >= 1), the series log(1 + t) = sum (-1)^(k+1) t^k / k converges: v(t^k/k) >= k v(t) - log_p(k) (since v(k) <= log_p(k)), and this tends to infinity because k v(t) grows linearly and log_p(k) only slowly. The terms are known to the stored precision, so the code sums k = 1, 2, ... until k v(t) - floor(log_p(k)) is at least the precision; both bounds give this number of terms. The functional equation log(ab) = log(a) + log(b) holds as an equality of formal power series in two variables, and the series converge for principal units, so it holds for them. For another unit u, u^(p-1) is principal (u^(p-1) = 1 mod p, because a^(p-1) = 1 mod p), and log(u) = log(u^(p-1))/(p - 1) by the equation just stated; for p = 2 the principal part is taken modulo 4 as in principal_unit. The factors p^v and -1 are of finite order up to the choice of log(p) = 0, so they add 0. Test: tests/citation_values.rs, `log_of_exp_is_identity`.

## exp

What it calculates: A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

Equation: exp(x) = sum x^k / k!, for v(x) >= 1 (p odd) or v(x) >= 2 (p = 2).

Steps of the code: Sum the series `x^k / k!`.

Valid range: `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

Errors: it fails when `x` is outside the range where the series converges.

Derivation: By Legendre, v(k!) = (k - s(k))/(p - 1) <= (k - 1)/(p - 1), with s(k) the sum of the base-p digits of k. So v(x^k/k!) >= k v(x) - (k - 1)/(p - 1) = k (v(x) - 1/(p - 1)) + 1/(p - 1). This tends to infinity if v(x) > 1/(p - 1), which for whole valuations means v(x) >= 1 for p odd (1/(p - 1) <= 1/2) and v(x) >= 2 for p = 2 (1/(p - 1) = 1). Then the terms tend to 0 and the series converges, and the result is a unit: the term k = 0 is 1 and every other term has valuation at least 1. The functional equation exp(a + b) = exp(a) exp(b) is the equality of the formal power series in two variables, and both sides converge in this range. The number of terms is the least K with K (v(x) - 1/(p - 1)) + 1/(p - 1) at least the precision. Test: tests/citation_values.rs, `log_of_exp_is_identity`.

## principal_unit

What it calculates: A number that is 1 modulo `p` (modulo 4 for prime 2).

Equation: u / omega(u), with omega the Teichmuller factor.

Steps of the code: Divide by the Teichmuller factor of the unit.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Derivation: Let u be the unit of x, and w = omega(u) the Teichmuller factor of its residue (see teichmuller): w^p = w and w = u mod p. Then u/w = 1 mod p, so u = w times a principal unit (1 + p t). The code divides u by w, which is well defined because w is a unit with an inverse modulo p^prec, and the result is 1 mod p. For p = 2 the Teichmuller factor of an odd residue is 1, so the result is u, and the code keeps the part modulo 4 as the principal part (the sign is split off). Relative precision does not change, because the division is by a unit.

## unit_power

What it calculates: A p-adic number.

Equation: x^a = lim x^(a_n) for whole numbers a_n that tend to a.

Steps of the code: Raise `x` to a whole power that agrees with `a` to the needed digits.

Valid range: `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

Errors: it fails when `x` is not close to 1, `a` has a negative valuation, or the primes differ.

Derivation: For a principal unit x and whole numbers, binomial expansion shows: if y = z mod p^k then y^p = z^p mod p^(k+1). Apply it to y = x and z = 1 (x = 1 mod p): x^p = 1 mod p^2, and by induction x^(p^k) = 1 mod p^(k+1). So if a = b mod p^k, with a - b = p^k m and m whole, then x^a = x^b (x^(p^k))^m = x^b mod p^(k+1): x^a depends only on a modulo p^k for the first k + 1 digits, and so the limit over whole numbers a_n that tend to a exists. The code takes a_n = the digits of a below the needed precision as a whole number, and raises x to it by repeated squaring modulo p^prec. For p = 2 the same argument starts at x = 1 mod 4.

## principal_root

What it calculates: The one root that is also close to 1.

Equation: x^(1/n) = x^(n^(-1) mod p^prec) for a principal unit x.

Steps of the code: Raise `x` to the inverse of `n` modulo `p^precision`.

Valid range: `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

Errors: it fails when `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

Derivation: Let x be a principal unit and n not divisible by p, and put m = n^(-1) mod p^prec (it exists because gcd(n, p) = 1). Then n m = 1 + p^prec c for a whole number c. By unit_power, x^(p^k) tends to 1, so x^(p^prec c) = 1 to the stored precision, and (x^m)^n = x^(n m) = x^(1 + p^prec c) = x to the stored precision. So y = x^m is an n-th root of x, and it is a principal unit as a power of one. It is the only n-th root that is 1 mod p, because two such roots y, y' have (y/y')^n = 1 with y/y' principal, and a principal unit of finite order prime to p is 1 (apply the same power m).

## nth_root_count

What it calculates: A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

Equation: the number of n-th roots of 1 in Z_p: gcd(n, p - 1) (p odd).

Steps of the code: Compute the greatest common divisor.

Valid range: `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

Errors: it fails when `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

Derivation: For p odd, the units of Z_p are the product of the group of Teichmuller values (the roots of t^(p-1) = 1, which map one to one onto the nonzero residues mod p, a cyclic group of order p - 1) and the principal units. An n-th root of 1 with p not dividing n has a principal part that is an n-th root of 1 and so is 1 (see principal_root). So the roots of 1 are in the cyclic group of order p - 1, and in a cyclic group of order N the equation y^n = 1 has exactly gcd(n, N) solutions. The count is gcd(n, p - 1). For p = 2 the group of the roots of 1 in Z_2 prime to 2 is trivial, so the count is 1 for n odd; the code returns gcd(n, 1) = 1. Test: tests/citation_values.rs, `root_of_unity_count_is_gcd`.

## is_nth_power

What it calculates: `true` or `false`.

Equation: n divides v(x) and the residue of the unit is an n-th power.

Steps of the code: Check that `n` divides the valuation and that the residue is an n-th power.

Valid range: `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

Errors: it fails when `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

Derivation: If x = y^n then v(x) = n v(y), so n dividing v(x) is necessary. Write x = p^(n s) u. For p not dividing n, f(t) = t^n - u has f'(t) = n t^(n-1), a unit at every unit t. If the residue of u is an n-th power mod p, say a^n = u mod p, then f(a) = 0 mod p and f'(a) != 0 mod p, so by Hensel's lemma (see hensel_lift) a lifts to a root of f in Z_p, and x = (p^s t)^n. If the residue is not an n-th power, no y has y^n = u, since reducing mod p would give one. So the condition of the equation is also sufficient.

## nth_root

What it calculates: A root with the relative precision of `x`.

Equation: root of the residue lifted by Newton's method.

Steps of the code: Take the root of the residue, then lift it with Newton's method.

Valid range: `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

Errors: it fails when `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

Derivation: The valuation must satisfy v(x) = n v(y), so the result has valuation v(x)/n. For the unit u, f(t) = t^n - u has f'(t) = n t^(n-1), a unit when t is a unit and p does not divide n. The code finds a root a of f mod p (the residue of u is an n-th power, see is_nth_power), and a is a simple root. Newton's step t <- t - f(t)/f'(t) doubles the number of right digits, as in hensel_lift (Hensel's lemma), so the code reaches the precision of x after about log_2(prec) steps; the relative precision does not change because f' is a unit. The root is not unique when gcd(n, p - 1) > 1: it is the root that is a mod p, and the other roots are this one times the roots of 1 (see nth_root_count).
