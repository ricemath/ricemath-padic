# Methods of src/convert.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. This file is read by tools/bibliography.py.

## from_integer

What it calculates: A p-adic number. The number 0 gives a zero with the stated precision.

Equation: n = p^v * (n / p^v), with the unit reduced modulo p^prec.

Steps of the code: Reduce `n` modulo `p^prec` and store the digits.

Valid range: `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

Derivation: A nonzero p-adic number is x = p^v u with u a unit; the code stores v and u mod p^prec. For a whole number n != 0 let v = v_p(n), the number of times p divides n. Then n = p^v (n/p^v), and n/p^v is a whole number that p does not divide, so it is a unit; the code reduces it modulo p^prec. The relative precision is prec: all digits of the unit are known, because n is exact. For n = 0 the result is the zero with the absolute precision given, as the rule of the stub says.

## from_rational

What it calculates: A p-adic number.

Equation: num/den = p^(a-b) * (num/p^a) * (den/p^b)^(-1) mod p^prec.

Steps of the code: Divide `num` by `den` using exact modular arithmetic.

Valid range: `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

Errors: it fails when `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

Derivation: Let num = p^a n' and den = p^b d' with p not dividing n' or d'. Both n' and d' are units mod p^prec. A unit d' has an inverse mod p^prec because gcd(d', p) = 1: by the extended Euclid algorithm, or by Newton's step w <- w (2 - d' w), which doubles the number of right digits since 1 - d' w' = (1 - d' w)^2. The valuations subtract and the units multiply: num/den = p^(a-b) (n' (d')^(-1)). The code stores the valuation a - b and the unit n' (d')^(-1) mod p^prec. A zero num gives a zero. The relative precision is prec; the division by a unit does not lose digits.
