# Methods of src/valuation.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## valuation

What it calculates: A count of factors, 0 or more.

Equation: v_p(n) = max k such that p^k divides n, for n != 0.

Steps of the code: Divide `n` by `p` again and again and count the divisions.

Valid range: `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

Errors: it fails when `p` is not prime, or `n` is 0 (a count would never end).

Definition: v_p(n) is defined as the largest k with p^k | n. The set of such k is not empty (k = 0) and has an upper bound |n|, so the maximum exists. The loop counts the divisions of n by p until p no longer divides it, which is this k.

## rational_valuation

What it calculates: A whole number, positive, zero or negative.

Equation: v_p(a/b) = v_p(a) - v_p(b), for a, b != 0.

Steps of the code: Count the factors of `p` in `num` and subtract the count for `den`.

Valid range: `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

Errors: it fails when `p` is not prime, `den` is 0, or `num` is 0.

Definition: v_p of a fraction is defined by this equation. It does not depend on the form a/b: if a/b = c/d then ad = bc, so v_p(a) + v_p(d) = v_p(b) + v_p(c) because v_p(xy) = v_p(x) + v_p(y) (add the exponents of p in the two factorisations).

## factorial_valuation

What it calculates: A count of factors, 0 or more.

Equation: v_p(n!) = sum over i >= 1 of floor(n / p^i).

Steps of the code: Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

Valid range: `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

Errors: it fails when `p` is not prime.

Derivation: Start from n! = 1 * 2 * ... * n and v_p(xy) = v_p(x) + v_p(y). Then v_p(n!) = sum over j <= n of v_p(j). Write v_p(j) = number of i >= 1 with p^i | j. Swap the two sums: v_p(n!) = sum over i >= 1 of the number of j <= n with p^i | j. That number is floor(n / p^i), and it is 0 once p^i > n, so the sum is finite. The code adds the terms while p^i <= n and stops when p^(i+1) would overflow u64.

## binomial_valuation

What it calculates: A count of factors, 0 or more.

Equation: v_p(C(n,k)) = v_p(n!) - v_p(k!) - v_p((n-k)!), for 0 <= k <= n.

Steps of the code: Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

Valid range: `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

Errors: it fails when `p` is not prime, or `k` is larger than `n`.

Derivation: Start from C(n,k) = n! / (k! (n-k)!), an integer, and apply v_p(xy) = v_p(x) + v_p(y) to n! = C(n,k) k! (n-k)!. This gives the equation. Each term is computed by the Legendre sum of factorial_valuation.

## padic_abs

What it calculates: An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

Equation: |x|_p = p^(-v_p(x)) for x = a/b != 0, as the exact fraction (num, den).

Steps of the code: Find the valuation `v` and return `p` to the power `-v` as a fraction.

Valid range: `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

Errors: it fails when `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

Definition: The p-adic absolute value is defined as p^(-v_p(x)). For v >= 0 the result is 1/p^v, for v < 0 it is p^(-v)/1. The code makes the valuation with rational_valuation and returns the pair; the value 0 gives (0, 1), and an overflow of u128 is Error::NoValue.
