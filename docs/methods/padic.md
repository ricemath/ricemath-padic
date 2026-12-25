# Methods of src/padic.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## Padic::new

What it calculates: A p-adic number.

Equation: x = p^val * unit, with 0 <= unit < p^prec.

Steps of the code: Check the inputs and store them.

Valid range: `p`: a prime. `val`: the power of `p`, from -2^30 to 2^30. `unit`: a whole number below `p^prec` that `p` does not divide (or 0 for a zero). `prec`: the digit count, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`.

Definition: A value is stored as the four numbers prime, valuation, unit and precision. The constructor checks that p is a prime and |val| <= MAX_VALUATION. A unit 0 is a zero and needs prec 0. Otherwise it needs 1 <= prec with p^prec <= 2^62, and a unit below p^prec that p does not divide; the factor p^val is the valuation. It stores the four numbers without change. Each stored value is therefore in normal form and the representation of a value is unique.

## Padic::zero

What it calculates: A zero with that precision.

Equation: x = O(p^a), the zero known to absolute precision a.

Steps of the code: Store the zero with no digits.

Valid range: `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

Errors: it fails when `p` is not prime, or the precision is out of range.

Definition: A zero with absolute precision a is the class of the multiples of p^a. It is stored with valuation a, unit 0 and digit count 0; the absolute precision is then a + 0 = a.

## Padic::absolute_precision

What it calculates: A whole number: the valuation plus the precision.

Equation: A = val + prec.

Steps of the code: Add the valuation and the digit count.

Valid range: None (called on a value).

Errors: it fails when It never fails.

Definition: The absolute precision is the exponent of p where the error starts: a value p^val * (unit + O(p^prec)) is known modulo p^(val + prec). The method adds the stored valuation and digit count in i64 so that it cannot overflow.

## Padic accessors

What it calculates: the stored prime, valuation, unit and digit count of a value, and whether it is zero.

Equation: the stored prime, valuation, unit and digit count; is_zero tests unit = 0.

Steps of the code: each accessor returns one stored field; is_zero compares the unit with 0.

Definition: Each accessor returns one stored field without any change. is_zero returns whether the stored unit is 0.
