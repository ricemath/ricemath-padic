# Methods of src/arith.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## neg

What it calculates: The negative of `x`, with the same precision.

Equation: -(p^v u) = p^v (p^prec - u) for u != 0; the zero stays zero.

Steps of the code: Subtract the unit from `p^precision` and keep the valuation.

Valid range: `x`: a p-adic number.

Errors: it fails when It never fails.

Derivation: The unit is known modulo p^prec, so -u is the residue p^prec - u in [1, p^prec - 1] when u != 0. Since p does not divide u, p does not divide p^prec - u (prec >= 1), so the result is in normal form with the same valuation and precision. A zero is returned unchanged.

## add

What it calculates: The sum. It keeps the smaller absolute precision.

Equation: (p^a u) + (p^b w), known to the smaller absolute precision.

Steps of the code: Add the aligned digits and cut to the smaller precision.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range (beyond 2^30).

Derivation: Let A and B be the absolute precisions, A_min = min(A,B), and w the smaller valuation. The operands are known modulo p^A and p^B, so the sum is known modulo p^A_min. If w >= A_min the sum is the zero O(p^A_min). Otherwise the code sets r = A_min - w, multiplies the unit of each operand by p^(v - w) modulo p^r (an operand with v >= A_min is below the known precision and is dropped), adds them modulo p^r, and stores the result with valuation w and precision r in normal form; the factors of p of the sum move into the valuation. Because every operand is read modulo p^r on the scale p^w, no digit beyond p^A_min is claimed.

## sub

What it calculates: The difference. It keeps the smaller absolute precision.

Equation: a - b = a + (-b).

Steps of the code: Add `a` and the negation of `b`.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range.

Derivation: Subtraction is defined as the sum of a and the negation of b. The derivation of add and neg applies, and the precision rule is the same as for the sum.

## mul

What it calculates: The product. It keeps the smaller relative precision (number of good digits).

Equation: (p^a u)(p^b w) = p^(a+b) (u w); relative precision is the smaller of the two.

Steps of the code: Multiply the units, add the valuations and cut to the smaller precision.

Valid range: `a` and `b`: p-adic numbers with the same prime.

Errors: it fails when The primes differ, or the result power is out of range.

Derivation: Let a = p^v1 (u1 + O(p^r1)) and b = p^v2 (u2 + O(p^r2)), r = min(r1,r2). Write u1 = u1' + p^r s and u2 = u2' + p^r t where u1', u2' are the stored units. Then u1 u2 - u1' u2' = p^r (s u2' + t u1' + p^r s t), a multiple of p^r. So the product unit is known modulo p^r and the valuation is v1 + v2. A zero operand gives the zero with valuation v1 + v2. The code multiplies the units modulo p^r with a u128 product.

## div

What it calculates: The quotient. It keeps the smaller relative precision.

Equation: a / b = a * b^(-1).

Steps of the code: Multiply `a` by the inverse of the unit of `b`.

Valid range: `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

Errors: it fails when The primes differ, `b` is a zero, or the result power is out of range.

Derivation: Let a = p^v1 u1 and b = p^v2 u2 with units u1, u2 stored modulo p^r1 and p^r2, and r = min(r1, r2). The unit u2 has an inverse modulo p^r because gcd(u2, p) = 1 (see inverse). Valuations add and units multiply, so a/b = a b^(-1) = p^(v1 - v2) (u1 u2^(-1)); the code multiplies u1 by the inverse of u2 modulo p^r with a u128 product and stores the valuation v1 - v2. As in mul, the unit of the quotient is known modulo p^r, so the relative precision is the smaller of the two. A zero a gives a zero; b = 0 is an error.

## inverse

What it calculates: The inverse, with the same relative precision.

Equation: (p^v u)^(-1) = p^(-v) u^(-1), with u u^(-1) = 1 mod p^prec.

Steps of the code: Invert the unit modulo `p^precision` and negate the valuation.

Valid range: `x`: a p-adic number that is not zero.

Errors: it fails when `x` is a zero.

Derivation: A nonzero x = p^v u, with u a unit stored modulo p^prec. A unit u has an inverse modulo p^prec because gcd(u, p) = 1: by the extended Euclid algorithm, or by Newton's step w <- w (2 - u w), which doubles the number of right digits since 1 - u w' = (1 - u w)^2 (with w' = w (2 - u w)). Valuations add and units multiply, so (p^v u)(p^(-v) u^(-1)) = 1, and the inverse is p^(-v) u^(-1). If u w = 1 + p^prec c then the inverse unit is known modulo p^prec, so the relative precision does not change. Test: tests/citation_values.rs, `inverse_and_power_valuations`.

## pow

What it calculates: `x` to the power `e`, with the same relative precision.

Equation: x^e, with e a signed whole number.

Steps of the code: Repeated squaring modulo `p^precision`.

Valid range: `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

Errors: it fails when `x` is a zero and `e` is 0 or less, or the result power is out of range.

Derivation: For x = p^v u and a whole number e >= 0, the product of e factors has the valuation e v and the unit u^e (valuations add, units multiply, see mul); the code computes u^e modulo p^prec by repeated squaring, which uses about log_2(e) products. For e = 0 the result is 1. For e < 0, x^e = (x^(-1))^(-e) = p^(e v) (u^(-1))^(-e) by inverse. So x^e = p^(e v) u^e in all cases. The relative precision does not change: u^e is known modulo p^prec because each product keeps the precision. A zero x with e > 0 gives a zero; a zero with e <= 0 is an error. Test: tests/citation_values.rs, `inverse_and_power_valuations`.
