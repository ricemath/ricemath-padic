# Methods of src/gamma.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## morita_gamma

What it calculates: A unit (valuation 0). Its precision is capped near 2^20 residues.

Equation: Gamma_p(n) = (-1)^n prod of j for 1 <= j < n, p not dividing j; extended by continuity.

Steps of the code: Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

Valid range: `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

Errors: it fails when The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

Derivation: Define G(n) = (-1)^n times the product of the j with 1 <= j < n and p not dividing j. The whole numbers j in a block of p^k consecutive numbers that p does not divide are the units mod p^k, each once, and their product is the same for every block mod p^k. The product of the j below n + p^k that p does not divide is the product below n times the product P of the units of one block, so G(n + p^k) = (-1)^(p^k) P G(n) mod p^k. The product P of all units mod p^k is -1 for p odd and +1 for p = 2 with k >= 3 (see factorial_unit), and the sign (-1)^(p^k) is -1 for p odd and +1 for p = 2; in each case the two factors multiply to 1, and G(n + p^k) = G(n) mod p^k (for p = 2, for k >= 3, which is enough for arbitrarily large k). Thus G is uniformly continuous on the whole numbers for the p-adic metric, and has exactly one continuous extension to Z_p. The code, for x with absolute precision A, takes a whole number n that agrees with x modulo p^A and evaluates G(n) with the block rule. Test: tests/citation_values.rs, `morita_gamma_from_definition`.

## factorial_unit

What it calculates: A p-adic number with valuation 0 and precision `prec`.

Equation: unit part of n! = n! / p^v_p(n!), modulo p^prec.

Steps of the code: Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

Valid range: `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` is not prime or is above 2^20, or `prec` is out of range.

Derivation: Let M = p^prec. Legendre: v(n!) = sum over k >= 1 of floor(n/p^k). Split the numbers 1 .. n into those that p does not divide and the multiples of p. The multiples are p, 2 p, ..., floor(n/p) p, with product p^floor(n/p) floor(n/p)!, and the unit part of n! is (product of the numbers up to n that p does not divide) times the unit part of floor(n/p)!: this is the recursion on n/p. The numbers that p does not divide are taken in complete blocks of M consecutive numbers and a last partial block. In a complete block they are the units mod M, each once. Their product is -1 mod M for p odd or M = 2, 4, and +1 for p = 2 with prec >= 3, because each unit pairs with its inverse, and the units that are their own inverses are the roots of t^2 = 1 mod M: +-1 for p odd or M = 2, 4, and also M/2 +- 1 for p = 2 and M >= 8, whose product is +1 together with the others. So a complete block contributes (-1) or (+1) and floor(n/M) blocks contribute the sign to that power; the last partial block is multiplied directly, at most M - 1 numbers. Test: tests/citation_values.rs, `factorial_unit_matches_stripped_factorial`.

## factorial_padic

What it calculates: A p-adic number with precision `prec`.

Equation: n! = p^v_p(n!) * (unit part of n!).

Steps of the code: Use Legendre's formula for the power and `factorial_unit` for the digits.

Valid range: `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

Derivation: Every whole number n >= 1 is n = p^v u with p not dividing u, and for n! the valuation is v = sum over k >= 1 of floor(n/p^k) (Legendre: the multiples of p^k up to n are floor(n/p^k) numbers, and each number is counted once for every power of p that divides it). The unit part is n!/p^v, which is the value of factorial_unit. So n! = p^v times this unit, with the relative precision `prec`. The code stores the valuation v and the unit mod p^prec, and fails when v is out of the range of the valuation (above 2^30).

## binomial_padic

What it calculates: A p-adic number with precision `prec`.

Equation: C(n,k) = n! / (k! (n-k)!).

Steps of the code: Divide the factorial units and use the binomial valuation.

Valid range: `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

Errors: it fails when `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

Derivation: C(n, k) = n!/(k! (n - k)!) is a whole number. Write each factorial as p^v times its unit (see factorial_padic). Then the quotient has valuation v(n!) - v(k!) - v(n - k)!, which is binomial_valuation, and its unit is the unit of n! times the inverse of the product of the units of k! and (n - k)! modulo p^prec; all three are units, so the inverse exists. Because the whole quotient is a whole number, the valuation is not negative. Test: tests/citation_values.rs, `binomial_valuation_and_unit`.
