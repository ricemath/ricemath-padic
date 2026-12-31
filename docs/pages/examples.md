# Worked examples

Each example below is a task from daily work. Each one has a Rust block and a Python block. Both blocks give the same printed result.

## Count the factors of 5 in 100 factorial

Count how many times the prime 5 divides 100!. The prime is 5 and the count is a plain number with no unit. The count tells how many trailing zeros 100! has in base 10.

```rust
use ricemath_padic::factorial_valuation;

let p = 5; // Prime base 5; the count is dimensionless.
let count = factorial_valuation(p, 100).unwrap(); // Factors of 5 in 100!.
format!("factors of 5 in 100!: {count}")
```

```python
from pyrmathpadic import factorial_valuation

p = 5  # Prime base 5; the count is dimensionless.
count = factorial_valuation(p, 100)  # Factors of 5 in 100!.
print(f"factors of 5 in 100!: {count}")
```

Printed result:

```text
factors of 5 in 100!: 24
```

The result is 24, so 100! ends in 24 zeros in base 10. Each zero needs one factor 5 and one factor 2, and 100! has more factors 2 than factors 5.

## Find the square roots of 1 modulo 5^4

Find the roots of x^2 - 1 modulo 5, then lift each root to 4 base-5 digits. The prime is 5, the modulus is 5^4 = 625, and the coefficients are dimensionless. Each lifted root is a residue from 0 to 624.

```rust
use ricemath_padic::{hensel_lift, roots_mod_p};

let p = 5; // Prime base 5; the coefficients are dimensionless.
let coeffs = [-1, 0, 1]; // x^2 - 1; constant coefficient first.
let mut residues = [0; 2]; // Room for both roots of a degree-2 polynomial.
let count = roots_mod_p(p, &coeffs, &mut residues).unwrap();
let units: Vec<_> = residues[..count]
    .iter()
    .map(|&a0| hensel_lift(p, &coeffs, a0, 4).unwrap().unit())
    .collect();
format!("roots: {count}, residues modulo 5^4: {units:?}")
```

```python
from pyrmathpadic import hensel_lift, roots_mod_p

p = 5  # Prime base 5; the coefficients are dimensionless.
coeffs = [-1, 0, 1]  # x^2 - 1; constant coefficient first.
residues = [0, 0]  # Room for both roots of a degree-2 polynomial.
count = roots_mod_p(p, coeffs, residues)
units = [hensel_lift(p, coeffs, a0, 4).unit for a0 in residues[:count]]
print(f"roots: {count}, residues modulo 5^4: {units}")
```

Printed result:

```text
roots: 2, residues modulo 5^4: [1, 624]
```

The two roots are 1 and 624, because 624 = -1 modulo 625. Both square to 1 modulo 625, so either one can be used in the next step.

## Count carries when adding 5 and 20 in base 5

Find the power of 5 in the binomial coefficient C(25, 5). The prime is 5 and the numbers 25 and 5 are dimensionless. The count equals the number of carries when 5 and 20 are added in base 5.

```rust
use ricemath_padic::binomial_valuation;

let p = 5; // Prime base 5; the count is dimensionless.
let count = binomial_valuation(p, 25, 5).unwrap(); // Power of 5 in C(25, 5).
format!("power of 5 in C(25, 5): {count}")
```

```python
from pyrmathpadic import binomial_valuation

p = 5  # Prime base 5; the count is dimensionless.
count = binomial_valuation(p, 25, 5)  # Power of 5 in C(25, 5).
print(f"power of 5 in C(25, 5): {count}")
```

Printed result:

```text
power of 5 in C(25, 5): 1
```

The result is 1, so C(25, 5) is a multiple of 5 but not of 25. A person who divides by 25 must allow for this leftover factor of 5.
