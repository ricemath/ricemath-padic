# Methods of src/roots.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## sqrt

What it calculates: A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

Equation: sqrt(p^v u) = p^(v/2) sqrt(u), v even.

Steps of the code: Newton's method on the unit, then halve the valuation.

Valid range: `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

Errors: it fails when `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

Derivation: If x = y^2 then v(x) = 2 v(y), so v(x) must be even, and sqrt(p^v u) = p^(v/2) sqrt(u). For p odd, f(t) = t^2 - u has f'(t) = 2 t, a unit at a unit t. If the residue of u is a square a^2 mod p, then f(a) = 0 mod p and f'(a) != 0 mod p, so Hensel's lemma (see hensel_lift) lifts a to a root; Newton's step doubles the right digits, and the precision does not change. If the residue is not a square, u is not a square, since reducing y^2 = u mod p would give a square. For p = 2: (1 + 2 k)^2 = 1 + 4 k (k + 1) = 1 + 8 (k (k + 1)/2), because k (k + 1) is even; so an odd square is 1 mod 8. Conversely, if u = 1 mod 8, then f(1) = 1 - u has valuation at least 3, and f'(1) = 2 has valuation 1, so |f(1)| <= 2^-3 < |f'(1)|^2 = 2^-2, and the stronger form of the lemma (see hensel_lift_general) lifts the start 1 to a root. The root y of the lemma is known to the precision of u minus 1 digit, because the step divides by f' = 2 y whose valuation is 1; this is why prime 2 loses one digit and needs 3 good digits. Test: tests/citation_values.rs, `odd_squares_are_one_mod_eight_and_the_test_agrees`.

## is_square

What it calculates: `true` or `false`. A zero gives `true`.

Equation: v even and u a square modulo p (p odd) or modulo 8 (p = 2).

Steps of the code: Check that the valuation is even and the unit is a square.

Valid range: `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

Errors: it fails when Prime 2 with an even valuation and fewer than 3 good digits.

Derivation: A zero is a square (0 = 0^2). For a nonzero x = p^v u, x is a square if and only if v is even and u is a square (if x = y^2 then v(x) = 2 v(y), and u = (y/p^(v(y)))^2). For p odd, u is a square if and only if its residue is a nonzero square mod p: the necessity is by reduction, and the sufficiency is Hensel's lemma for t^2 - u with f' = 2 t a unit (see sqrt). For p = 2 a unit is a square if and only if it is 1 mod 8: (1 + 2 k)^2 = 1 + 8 (k (k + 1)/2) gives the necessity, and the stronger lemma with |f'| = 1/2 lifts the start 1 when u = 1 mod 8 (see sqrt). The code tests the valuation and then the residue (p odd) or the residue mod 8 (p = 2), which needs 3 digits. Test: tests/citation_values.rs, `odd_squares_are_one_mod_eight_and_the_test_agrees`.

## teichmuller

What it calculates: A p-adic number. Input 0 gives a zero.

Equation: omega(a) = lim a^(p^n).

Steps of the code: Raise `a` to the power `p` again and again until the digits stop changing.

Valid range: `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

Derivation: By Fermat, a^p = a mod p. If x = y mod p^k, then x^p = y^p mod p^(k+1): write x = y + p^k s, and in the binomial expansion of (y + p^k s)^p every term after y^p has the factor p (binomial coefficient) times p^k, or p^(2k) with 2k >= k + 1. Apply this with x = a^(p^n) and y = a^(p^(n-1)), which agree mod p (both are a mod p): so a^(p^n) = a^(p^(n-1)) mod p^n, and the sequence a^(p^n) is a Cauchy sequence. Its limit w satisfies w^p = lim a^(p^(n+1)) = w and w = a mod p. The code raises the residue to the power p again and again modulo p^prec until the digits do not change, which happens after at most prec steps. For a = 0 the sequence is 0. The value w for a != 0 is a unit that is a root of t^(p-1) = 1, and it is the only one that is a mod p. Test: tests/citation_values.rs, `teichmuller_fixed_by_p_th_power`.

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

Derivation: Two nonzero numbers x and y are in the same class of Q_p^* modulo squares if x/y is a square. By the derivation of is_square, x/y = p^(v(x) - v(y)) (u_x/u_y) is a square if and only if v(x) - v(y) is even and u_x/u_y is a square. So the class is determined by v(x) mod 2 and the class of the unit modulo squares. For p odd, the unit class is the residue being a square or not (two classes). For p = 2 it is the unit mod 8 (four classes 1, 3, 5, 7), because the squares of units are the units that are 1 mod 8, and a unit has a quotient with another one that is 1 mod 8 exactly when they agree mod 8. This gives 4 classes for p odd and 8 for p = 2, and the code reads v mod 2 and the unit residue (mod p) or the unit mod 8.

## form_discriminant

What it calculates: A small whole number (the class).

Equation: d = product of the diagonal entries, as a square class.

Steps of the code: Multiply the entries and take the square class.

Valid range: `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

Errors: it fails when `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

Derivation: The form is a_1 x_1^2 + ... + a_n x_n^2, and its discriminant is the product a_1 ... a_n. A change of basis x = M y, with M an invertible matrix over Q_p, changes the Gram matrix G to M^T G M, and so the determinant to det(M)^2 det(G): it is multiplied by a square. So the discriminant is well defined as a class modulo squares, and the code multiplies the diagonal entries (valuations add, units multiply) and returns the square class of the product (see square_class). The class of a product is the product of the classes, so the code may multiply the entries first.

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
