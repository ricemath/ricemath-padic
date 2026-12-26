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

Source: K. Conrad, Hensel's lemma (lecture note), Theorem 2.1, p. 1: if f(a) = 0 mod p and f'(a) != 0 mod p, then f has one root in Z_p that is a mod p. The place was read by the planner on 2026-12-26. The code applies the Newton step t <- t - f(t)/f'(t); by Taylor, f(t + h) = f(t) + h f'(t) + h^2 (whole number), so one step with h = -f(t)/f'(t) doubles the number of right digits, and the code stops when 2^j digits reach `prec`. Test: tests/citation_values.rs, `hensel_lemma_root_of_t2_minus_2_mod_7`.

## hensel_lift_general

What it calculates: A p-adic number with absolute precision `prec`.

Equation: Newton step with the power of p of f'(t) divided out.

Steps of the code: Newton's method after dividing out the power of `p` of the derivative.

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

Errors: it fails when An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

Source: K. Conrad, Hensel's lemma (lecture note), Section 4, the stronger version of the lemma, p. 6: if |f(a)| < |f'(a)|^2, then there is a root of f near a, and the Newton steps converge to it. The place was read by the planner on 2026-12-26. The code divides the power of p of f'(t) out of the step, as the lemma allows. Test: tests/citation_values.rs, `stronger_lemma_root_of_t2_minus_17_in_z2`.

## simple_roots

What it calculates: The count of roots, in order modulo `p`. Double roots are skipped.

Equation: the roots modulo p with f' != 0 mod p, each lifted.

Steps of the code: Find roots modulo `p` and lift each with Newton's method.

Valid range: `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

Errors: it fails when An input is out of range, or every coefficient is divisible by `p`.

Source: K. Conrad, Hensel's lemma (lecture note), Theorem 2.1, p. 1: each root a mod p of f with f'(a) != 0 mod p lifts to exactly one root in Z_p. The place was read by the planner on 2026-12-26. The code finds the roots mod p (see roots_mod_p), skips those with f'(a) = 0 mod p, and lifts each one as in hensel_lift. Test: tests/citation_values.rs, `hensel_lemma_root_of_t2_minus_2_mod_7`.

## newton_polygon

What it calculates: The count of corner points written. Each is a pair (index, valuation).

Equation: the lower convex hull of the points (i, v_p(c_i)).

Steps of the code: Take the lower convex hull of the points (index, valuation of the coefficient).

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

Errors: it fails when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

Derivation: Let f = c_n (t - r_1) ... (t - r_n) over an algebraic closure of Q_p, with the roots ordered so that v(r_1) <= ... <= v(r_n). The ratio c_(n-k)/c_n is (-1)^k times the elementary symmetric sum e_k of k roots. Each product of k roots has valuation at least the sum of the k smallest root valuations, so v(c_(n-k)) - v(c_n) >= v(r_1) + ... + v(r_k) (r_1 up to r_k taken from the left end of the order, with the sign convention that the smallest valuations come first). If v(r_k) < v(r_(k+1)), exactly one product (r_1 ... r_k) has the minimal valuation, so no cancellation is possible in the sum and the equality holds. The points (i, v(c_i)) where the equality holds are then on the lower convex hull, because the lower bound is convex in k (its increments v(r_k) do not decrease); these are the corners. The code computes the lower convex hull of the points (i, v_p(c_i)) for c_i != 0 by a single left-to-right pass that drops the middle point when it lies on or above the segment of its neighbours. Test: tests/citation_values.rs, `polygon_of_t_minus_1_times_t_minus_7` (f = t^2 - 8 t + 7 has the corners (0, 1), (1, 0), (2, 0)).

## root_valuations

What it calculates: The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

Equation: the valuations of the roots are the negatives of the slopes of the Newton polygon.

Steps of the code: Read the slopes of the Newton polygon.

Valid range: `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

Errors: it fails when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

Derivation: By the derivation of newton_polygon, the corners of the lower hull are the indices k where the sum of the k smallest root valuations is attained, and the segment between two corners i < j has slope (v(c_j) - v(c_i))/(j - i). On the segment the roots r_(i+1) ... r_j that are counted have valuation equal to the negative of this slope (the valuation of the ratio c_(n-k)/c_n grows by v(r_k) at each step in the order of the roots, and the code indexes the coefficients from the low end, which reverses the sign). So each segment gives the root valuation -slope with the multiplicity j - i, the horizontal length. The code writes the slope as the fraction (top, bottom) in lowest terms, with bottom above 0, and the count j - i. Test: tests/citation_values.rs, `polygon_of_t_minus_1_times_t_minus_7` (the valuations 1 and 0, each once).

## roots_in_zp

What it calculates: The count of roots found.

Equation: all the roots of f in Z_p to the given precision.

Steps of the code: Search digit by digit and lift each branch.

Valid range: `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

Errors: it fails when An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

Source: K. Conrad, Hensel's lemma (lecture note), Section 4, the stronger version of the lemma, p. 6: if |f(a)| < |f'(a)|^2, then there is a root of f near a, and the Newton steps converge to it. The place was read by the planner on 2026-12-26. To find all roots, the code tests each residue a mod p; a branch ends when the lemma is satisfied (the root is lifted as in hensel_lift_general) or when no residue is left. Where it is not satisfied, the code puts t = a + p s and divides f(a + p s) by its power of p; this is the same polynomial problem for s, one digit deeper. Test: tests/citation_values.rs, `stronger_lemma_root_of_t2_minus_17_in_z2`.
