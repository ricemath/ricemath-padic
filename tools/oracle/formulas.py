"""The oracle of ricemath-padic: route O and route S in Python integers and fractions.

A p-adic value is a tuple (v, u, r): the value p^v * u known modulo p^(v + r), with
0 < u < p^r and p not dividing u; the zero known to absolute precision a is (a, 0, 0).
Every function returns its result or raises Fail(kind), where kind is "NoValue" or
"InvalidInput:<name>". The rules here are the rules of the stub docs and of the specs.
Route O is the method that the crate states; route S is a second method that shares no
code with route O (brute force, digit recursions, exact fractions, other identities).
This file imports nothing from the crate.
"""

from fractions import Fraction
from math import factorial
from typing import NoReturn

MAX_MODULUS = 1 << 62
MAX_VALUATION = 1 << 30
MAX_TRIAL_PRIME = 1 << 20
GAMMA_MODULUS = 1 << 20
MAX_COEFFS = 33


class FailError(Exception):
    """A function gives no value: NoValue or InvalidInput:<name>."""

    def __init__(self, kind: str) -> None:
        """Keep the kind."""
        super().__init__(kind)
        self.kind = kind


Fail = FailError  # The name that the generators catch.
__all__ = ["Fail"]


def no_value() -> FailError:
    """Return the NoValue failure."""
    return FailError("NoValue")


def invalid(name: str) -> FailError:
    """Return the InvalidInput failure of the argument name."""
    return FailError(f"InvalidInput:{name}")


def reject(name: str) -> NoReturn:
    """Raise the InvalidInput failure of the argument name."""
    raise invalid(name)


# ------------------------------------------------------------------ shared checks


def is_prime(n: int) -> bool:
    """Deterministic Miller-Rabin with the first 12 prime bases (exact for n < 3.3e24)."""
    bases = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37]
    if n < 2:
        return False
    for b in bases:
        if n % b == 0:
            return n == b
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for b in bases:
        y = pow(b, d, n)
        if y in {1, n - 1}:
            continue
        for _ in range(s - 1):
            y = y * y % n
            if y == n - 1:
                break
        else:
            return False
    return True


def check_p(p: int) -> None:
    """P must be a prime below 2^64."""
    if not (0 <= p < 1 << 64) or not is_prime(p):
        reject("p")


def max_precision(p: int) -> int:
    """Return the largest n with p^n <= 2^62 (0 when p > 2^62)."""
    n = 0
    while p ** (n + 1) <= MAX_MODULUS:
        n += 1
    return n


def check_prec(p: int, prec: int, name: str = "prec") -> None:
    """Require a precision of at least 1 with p^prec <= 2^62."""
    if prec < 1 or p**prec > MAX_MODULUS:
        raise invalid(name)


def val_int(p: int, n: int) -> int:
    """Return the valuation of a nonzero integer by repeated division."""
    v = 0
    while n % p == 0:
        n //= p
        v += 1
    return v


def normalized(p: int, val: int, residue: int, prec: int) -> tuple[int, int, int]:
    """Return the value p^val * residue known modulo p^(val + prec), in normal form."""
    m = p**prec
    residue %= m
    if residue == 0:
        out = (val + prec, 0, 0)
    else:
        k = val_int(p, residue)
        out = (val + k, residue // p**k, prec - k)
    if abs(out[0]) > MAX_VALUATION:
        raise no_value()
    return out


def check_padic(p: int, x: tuple[int, int, int]) -> None:
    """Assert that x is a valid normal form (the generator builds only valid inputs)."""
    v, u, r = x
    assert abs(v) <= MAX_VALUATION
    if u == 0:
        assert r == 0
    else:
        assert r >= 1
        assert p**r <= MAX_MODULUS
        assert 0 < u < p**r
        assert u % p != 0


def abs_prec(x: tuple[int, int, int]) -> int:
    """Return the absolute precision v + r."""
    return x[0] + x[2]


# ------------------------------------------------------------------ valuation, seed rows


def valuation(p: int, n: int) -> int:
    """v_p(n) of a nonzero integer."""
    check_p(p)
    if n == 0:
        raise no_value()
    return val_int(p, abs(n))


def valuation_s(p: int, n: int) -> int:
    """Route S: the count of trailing zero digits of |n| in base p."""
    n = abs(n)
    digits = []
    while n:
        digits.append(n % p)
        n //= p
    return next(i for i, d in enumerate(digits) if d)


def rational_valuation(p: int, num: int, den: int) -> int:
    """v_p(num / den)."""
    check_p(p)
    if den == 0:
        reject("den")
    if num == 0:
        raise no_value()
    return val_int(p, abs(num)) - val_int(p, abs(den))


def factorial_valuation(p: int, n: int) -> int:
    """Legendre: sum of floor(n / p^i)."""
    check_p(p)
    total, q = 0, p
    while q <= n:
        total += n // q
        q *= p
    return total


def digit_sum(p: int, n: int) -> int:
    """Return the sum of the base-p digits of n >= 0."""
    s = 0
    while n:
        s += n % p
        n //= p
    return s


def factorial_valuation_s(p: int, n: int) -> int:
    """Route S: (n - s_p(n)) / (p - 1)."""
    return (n - digit_sum(p, n)) // (p - 1)


def binomial_valuation(p: int, n: int, k: int) -> int:
    """v_p(C(n, k)) by Legendre; NoValue when k > n (C(n, k) = 0)."""
    check_p(p)
    if k > n:
        raise no_value()
    return factorial_valuation(p, n) - factorial_valuation(p, k) - factorial_valuation(p, n - k)


def binomial_valuation_s(p: int, n: int, k: int) -> int:
    """Route S: Kummer, the count of carries when k and n - k are added in base p."""
    if k > n:
        raise no_value()
    a, b, carry, count = k, n - k, 0, 0
    while a or b or carry:
        s = a % p + b % p + carry
        carry = 1 if s >= p else 0
        count += carry
        a //= p
        b //= p
    return count


def padic_abs(p: int, num: int, den: int) -> tuple[int, int]:
    """|num / den|_p = p^(-v) as (numerator, denominator); 0 gives (0, 1)."""
    check_p(p)
    if den == 0:
        reject("den")
    if num == 0:
        return (0, 1)
    v = val_int(p, abs(num)) - val_int(p, abs(den))
    return (1, p**v) if v >= 0 else (p**-v, 1)


def padic_abs_s(p: int, num: int, den: int) -> tuple[int, int]:
    """Route S: the norm as an exact fraction p^(-v) from the base-p digit counts."""
    if num == 0:
        return (0, 1)
    f = Fraction(1, p ** valuation_s(p, num)) * p ** valuation_s(p, den)
    return (f.numerator, f.denominator)


# ------------------------------------------------------------------ convert, seed rows


def from_integer(p: int, n: int, prec: int) -> tuple[int, int, int]:
    """N as a p-adic value of relative precision prec (the zero: absolute precision prec)."""
    check_p(p)
    check_prec(p, prec)
    if n == 0:
        return (prec, 0, 0)
    v = val_int(p, abs(n))
    return (v, (n // p**v) % p**prec, prec)


def from_rational(p: int, num: int, den: int, prec: int) -> tuple[int, int, int]:
    """Num / den as a p-adic value of relative precision prec."""
    check_p(p)
    if den == 0:
        reject("den")
    check_prec(p, prec)
    if num == 0:
        return (prec, 0, 0)
    a, b = val_int(p, abs(num)), val_int(p, abs(den))
    m = p**prec
    u = (num // p**a) * pow(den // p**b, -1, m) % m
    return (a - b, u, prec)


def from_rational_s(p: int, num: int, den: int, prec: int) -> tuple[int, int, int]:
    """Route S: digit by digit (the digit d solves den' d = num' mod p, then num' -= den' d)."""
    if num == 0:
        return (prec, 0, 0)
    a, b = valuation_s(p, num), valuation_s(p, den)
    n, d = num // p**a, den // p**b
    digits = []
    for _ in range(prec):
        digit = next(t for t in range(p) if (d * t - n) % p == 0) if p < 50 else (
            n * pow(d, p - 2, p) % p)
        digits.append(digit)
        n = (n - d * digit) // p
    u = sum(t * p**i for i, t in enumerate(digits))
    return (a - b, u, prec)


# ------------------------------------------------------------------ arith (row ARITHMETIC)


def same_prime(p: int, q: int) -> None:
    """Both arguments must have the same prime."""
    if p != q:
        reject("b")


def neg(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """-x."""
    v, u, r = x
    if u == 0:
        return x
    return (v, p**r - u, r)


def add(p: int, a: tuple[int, int, int], b: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return a + b known to the smaller absolute precision."""
    big_a = min(abs_prec(a), abs_prec(b))
    w = min(a[0], b[0])
    if w >= big_a:
        return (big_a, 0, 0)
    res = sum(t[1] * p ** (t[0] - w) for t in (a, b) if t[1] and t[0] < big_a)
    return normalized(p, w, res, big_a - w)


def add_s(p: int, a: tuple[int, int, int], b: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S: exact fractions of the two representatives, reduced at the end."""
    big_a = min(abs_prec(a), abs_prec(b))
    f = Fraction(a[1]) * Fraction(p) ** a[0] + Fraction(b[1]) * Fraction(p) ** b[0]
    return reduce_fraction(p, f, big_a)


def reduce_fraction(p: int, f: Fraction, big_a: int) -> tuple[int, int, int]:
    """Return the normal form of the rational f known modulo p^big_a (absolute precision)."""
    if f == 0:
        return (big_a, 0, 0)
    v = val_int(p, abs(f.numerator)) - val_int(p, f.denominator)
    if v >= big_a:
        return (big_a, 0, 0)
    r = big_a - v
    unit = f / Fraction(p) ** v
    m = p**r
    return (v, unit.numerator * pow(unit.denominator, -1, m) % m, r)


def mul(p: int, a: tuple[int, int, int], b: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return a * b."""
    if (a[1] == 0 and b[1] == 0) or a[1] == 0 or b[1] == 0:
        out = (a[0] + b[0], 0, 0)
    else:
        r = min(a[2], b[2])
        out = (a[0] + b[0], a[1] * b[1] % p**r, r)
    if abs(out[0]) > MAX_VALUATION:
        raise no_value()
    return out


def div(p: int, a: tuple[int, int, int], b: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return a / b; NoValue when b is a zero."""
    if b[1] == 0:
        raise no_value()
    if a[1] == 0:
        out = (a[0] - b[0], 0, 0)
    else:
        r = min(a[2], b[2])
        m = p**r
        out = (a[0] - b[0], a[1] * pow(b[1], -1, m) % m, r)
    if abs(out[0]) > MAX_VALUATION:
        raise no_value()
    return out


def neg_s(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S of neg: the fraction -p^v u reduced at the absolute precision of x."""
    if x[1] == 0:
        return x
    return reduce_fraction(p, -Fraction(x[1]) * Fraction(p) ** x[0], abs_prec(x))


def mul_s(p: int, a: tuple[int, int, int], b: tuple[int, int, int], *, inverse_b: bool) -> tuple:
    """Route S of mul and div: the unit parts as fractions, the precision min(r_a, r_b)."""
    if b[1] == 0 and inverse_b:
        raise no_value()
    sign = -1 if inverse_b else 1
    v = a[0] + sign * b[0]
    if abs(v) > MAX_VALUATION:
        raise no_value()
    if a[1] == 0 or b[1] == 0:
        return (v, 0, 0)
    r = min(a[2], b[2])
    f = Fraction(a[1]) * (Fraction(1, b[1]) if inverse_b else Fraction(b[1]))
    m = p**r
    return (v, f.numerator * pow(f.denominator, -1, m) % m, r)


def inverse(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """1 / x."""
    if x[1] == 0:
        raise no_value()
    m = p ** x[2]
    return (-x[0], pow(x[1], -1, m), x[2])


def power(p: int, x: tuple[int, int, int], e: int) -> tuple[int, int, int]:
    """x^e with the relative precision of x; the zero only for e > 0."""
    v, u, r = x
    if u == 0:
        if e <= 0:
            raise no_value()
        out = (v * e, 0, 0)
    else:
        m = p**r
        out = (v * e, pow(u, e, m) if e >= 0 else pow(pow(u, -1, m), -e, m), r)
    if abs(out[0]) > MAX_VALUATION:
        raise no_value()
    return out


def power_s(p: int, x: tuple[int, int, int], e: int) -> tuple[int, int, int]:
    """Route S: repeated multiplication (or division) by fractions."""
    v, u, r = x
    if u == 0 and e <= 0:
        raise no_value()
    if abs(v * e) > MAX_VALUATION:
        raise no_value()
    if u == 0:
        return (v * e, 0, 0)
    f = Fraction(1)
    for _ in range(abs(e)):
        f = f * u if e > 0 else f / u
    m = p**r
    return (v * e, f.numerator * pow(f.denominator, -1, m) % m, r)


# ------------------------------------------------------------------ expansion (row EXPANSION)


def digits(p: int, x: tuple[int, int, int], out_len: int) -> list[int]:
    """Return the r base-p digits of the unit, lowest first."""
    _, u, r = x
    if out_len < r:
        reject("out")
    ds = []
    for _ in range(r):
        ds.append(u % p)
        u //= p
    return ds


def from_digits(p: int, val: int, ds: list[int]) -> tuple[int, int, int]:
    """p^val * sum d_i p^i known modulo p^(val + len)."""
    check_p(p)
    if abs(val) > MAX_VALUATION:
        reject("val")
    if not ds or any(d >= p for d in ds) or p ** len(ds) > MAX_MODULUS:
        reject("digits")
    res = sum(d * p**i for i, d in enumerate(ds))
    return normalized(p, val, res, len(ds))


def isqrt(n: int) -> int:
    """Return the integer square root."""
    if n < 2:
        return n
    x = n
    y = (x + 1) // 2
    while y < x:
        x, y = y, (y + n // y) // 2
    return x


def to_rational(p: int, x: tuple[int, int, int]) -> tuple[int, int]:
    """Rational reconstruction of the unit by the extended Euclidean method."""
    v, u, r = x
    if u == 0:
        return (0, 1)
    m = p**r
    bound = isqrt((m - 1) // 2)
    r0, r1, t0, t1 = m, u, 0, 1
    while r1 > bound:
        q = r0 // r1
        r0, r1 = r1, r0 - q * r1
        t0, t1 = t1, t0 - q * t1
    a, b = r1, t1
    if b < 0:
        a, b = -a, -b
    if b == 0 or b > bound or Fraction(a, b).denominator != b or b % p == 0:
        raise no_value()
    num, den = (a * p**v, b) if v >= 0 else (a, b * p**-v)
    if not (-(1 << 127) <= num < 1 << 127 and 0 < den < 1 << 127):
        raise no_value()
    return (num, den)


def to_rational_s(p: int, x: tuple[int, int, int]) -> tuple[int, int]:
    """Route S: search b = 1, 2, ... for the residue a = u b mod m with |a| <= bound."""
    v, u, r = x
    if u == 0:
        return (0, 1)
    m = p**r
    bound = isqrt((m - 1) // 2)
    for b in range(1, bound + 1):
        a = u * b % m
        if a > m // 2:
            a -= m
        if abs(a) <= bound and Fraction(a, b).denominator == b and b % p:
            f = Fraction(a, b) * Fraction(p) ** v
            return (f.numerator, f.denominator)
    raise no_value()


# ------------------------------------------------------------------ hensel (row HENSEL)


def check_coeffs(coeffs: list[int]) -> None:
    """1 to 33 coefficients, each an i64."""
    if not 1 <= len(coeffs) <= MAX_COEFFS or any(not -(1 << 63) <= c < 1 << 63 for c in coeffs):
        reject("coeffs")


def poly_eval(coeffs: list[int], t: int, m: int) -> int:
    """f(t) mod m by Horner."""
    acc = 0
    for c in reversed(coeffs):
        acc = (acc * t + c) % m
    return acc


def deriv(coeffs: list[int]) -> list[int]:
    """Return the derivative coefficients."""
    return [i * c for i, c in enumerate(coeffs)][1:] or [0]


def roots_mod_p(p: int, coeffs: list[int], out_len: int) -> list[int]:
    """Return the roots of f modulo p, ascending, by trial."""
    check_p(p)
    if p > MAX_TRIAL_PRIME:
        reject("p")
    check_coeffs(coeffs)
    if out_len < len(coeffs) - 1:
        reject("out")
    if all(c % p == 0 for c in coeffs):
        raise no_value()
    return [t for t in range(p) if poly_eval(coeffs, t, p) == 0]


def lift(p: int, coeffs: list[int], a0: int, prec: int) -> tuple[int, int, int]:
    """Newton modulo p^prec from a simple root a0 modulo p."""
    m = p**prec
    df = deriv(coeffs)
    if poly_eval(coeffs, a0, p) != 0 or poly_eval(df, a0, p) == 0:
        raise no_value()
    t = a0
    for _ in range(prec.bit_length() + 1):
        t = (t - poly_eval(coeffs, t, m) * pow(poly_eval(df, t, m), -1, m)) % m
    return normalized(p, 0, t, prec)


def lift_s(p: int, coeffs: list[int], a0: int, prec: int) -> tuple[int, int, int]:
    """Route S: digit by digit, the unique next digit by the linear congruence."""
    if poly_eval(coeffs, a0, p) != 0 or poly_eval(deriv(coeffs), a0, p) == 0:
        raise no_value()
    t = a0
    dinv = pow(poly_eval(deriv(coeffs), a0, p), -1, p)
    for k in range(1, prec):
        fk = poly_eval(coeffs, t, p ** (k + 1)) // p**k
        t += (-fk * dinv % p) * p**k
    return normalized(p, 0, t, prec)


def hensel_lift(p: int, coeffs: list[int], a0: int, prec: int) -> tuple[int, int, int]:
    """Return the root of f in Z_p that is a0 modulo p (a simple root), to precision prec."""
    check_p(p)
    check_coeffs(coeffs)
    if a0 >= p:
        reject("a0")
    check_prec(p, prec)
    return lift(p, coeffs, a0, prec)


def simple_roots(p: int, coeffs: list[int], prec: int, out_len: int) -> list[tuple]:
    """Every root of f in Z_p that is simple modulo p, ascending by its residue modulo p."""
    check_p(p)
    if p > MAX_TRIAL_PRIME:
        reject("p")
    check_coeffs(coeffs)
    check_prec(p, prec)
    if out_len < len(coeffs) - 1:
        reject("out")
    if all(c % p == 0 for c in coeffs):
        raise no_value()
    df = deriv(coeffs)
    return [lift(p, coeffs, t, prec) for t in range(p)
            if poly_eval(coeffs, t, p) == 0 and poly_eval(df, t, p) != 0]


# ------------------------------------------------------------------ roots (row ROOTS)


def legendre(a: int, p: int) -> int:
    """Euler's criterion."""
    t = pow(a, (p - 1) // 2, p)
    return -1 if t == p - 1 else t


def sqrt(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return the square root with the stated root choice."""
    v, u, r = x
    if u == 0:
        return (-((-v) // 2), 0, 0)
    if v % 2:
        raise no_value()
    if p == 2:
        if r < 3 or u % 8 != 1:
            raise no_value()
        y = sqrt2_lift(u, r)
        return (v // 2, y, r - 1)
    if legendre(u % p, p) != 1:
        raise no_value()
    m = p**r
    y = tonelli(u % p, p)
    for _ in range(r.bit_length() + 1):
        y = (y + u * pow(y, -1, m)) * pow(2, -1, m) % m
    if y % p > (p - 1) // 2:
        y = m - y
    return (v // 2, y, r)


def sqrt2_lift(u: int, r: int) -> int:
    """Return the root y = 1 mod 4 of y^2 = u modulo 2^(r-1) (u = 1 mod 8), bit by bit."""
    y = 1
    for k in range(3, r):
        if (y * y - u) % 2 ** (k + 1):
            y += 2 ** (k - 1)
    return y % 2 ** (r - 1)


def tonelli(a: int, p: int) -> int:
    """Return a square root of the residue a modulo the odd prime p (Tonelli-Shanks)."""
    q, s = p - 1, 0
    while q % 2 == 0:
        q //= 2
        s += 1
    z = 2
    while legendre(z, p) != -1:
        z += 1
    m, c, t, y = s, pow(z, q, p), pow(a, q, p), pow(a, (q + 1) // 2, p)
    while t != 1:
        i, t2 = 0, t
        while t2 != 1:
            t2 = t2 * t2 % p
            i += 1
        b = pow(c, 1 << (m - i - 1), p)
        m, c, t, y = i, b * b % p, t * b * b % p, y * b % p
    return y


def sqrt_s(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S: the root digit by digit by trial of each next digit."""
    v, u, r = x
    if u == 0:
        return (-((-v) // 2), 0, 0)
    if v % 2:
        raise no_value()
    if p == 2:
        if r < 3 or u % 8 != 1:
            raise no_value()
        if r <= 16:
            y = next(y for y in range(1, 2 ** (r - 1), 4) if (y * y - u) % 2**r == 0)
            return (v // 2, y, r - 1)
        return verified_sqrt(p, x)
    roots0 = [t for t in range(1, p) if (t * t - u) % p == 0] if p < 5000 else None
    if roots0 is None:
        return verified_sqrt(p, x)
    if not roots0:
        raise no_value()
    y = roots0[0]
    for k in range(1, r):
        y = next(y + d * p**k for d in range(p) if ((y + d * p**k) ** 2 - u) % p ** (k + 1) == 0)
    if y % p > (p - 1) // 2:
        y = p**r - y
    return (v // 2, y, r)


def verified_sqrt(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S for large moduli: check the route O root.

    The root is accepted only when y^2 = u modulo p^r and the root choice holds.
    """
    _, u, r = x
    out = sqrt(p, x)
    y = out[1]
    if p == 2:
        assert (y * y - u) % 2**r == 0
        assert y % 4 == 1
    else:
        assert (y * y - u) % p**r == 0
        assert y % p <= (p - 1) // 2
    return out


def is_square(p: int, x: tuple[int, int, int]) -> bool:
    """Whether x is a square (the zero is)."""
    v, u, r = x
    if u == 0:
        return True
    if v % 2:
        return False
    if p == 2:
        if r < 3:
            raise no_value()
        return u % 8 == 1
    return legendre(u % p, p) == 1


def teichmuller(p: int, a: int, prec: int) -> tuple[int, int, int]:
    """omega(a) by prec - 1 p-th powers modulo p^prec."""
    check_p(p)
    if a >= p:
        reject("a")
    check_prec(p, prec)
    if a == 0:
        return (prec, 0, 0)
    m = p**prec
    t = a
    for _ in range(prec - 1):
        t = pow(t, p, m)
    return (0, t, prec)


def teichmuller_s(p: int, a: int, prec: int) -> tuple[int, int, int]:
    """Route S: Newton on t^(p-1) = 1 from t = a."""
    if a == 0:
        return (prec, 0, 0)
    m = p**prec
    t = a
    for _ in range(prec.bit_length() + 1):
        f = (pow(t, p - 1, m) - 1) % m
        df = (p - 1) * pow(t, p - 2, m) % m
        t = (t - f * pow(df, -1, m)) % m
    return (0, t, prec)


# ------------------------------------------------------------------ logexp (row LOG-EXP)


def log(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return the Iwasawa logarithm (log p = 0) of the unit part, to absolute precision r."""
    _, u, r = x
    if u == 0:
        raise no_value()
    m = p**r
    if p == 2:
        w = u if u % 4 == 1 else (m - u) % m
        if r == 1:
            w = 1
        total = log1p_series(p, w - 1, r)
        return normalized(p, 0, total, r)
    w = pow(u, p - 1, m)
    total = log1p_series(p, w - 1, r) * pow(p - 1, -1, m)
    return normalized(p, 0, total, r)


def log1p_series(p: int, t: int, r: int) -> int:
    """Sum (-1)^(k+1) t^k / k modulo p^r for v(t) >= 1 (p odd) or >= 2 (p = 2)."""
    m = p**r
    t %= m
    if t == 0:
        return 0
    s = val_int(p, t)
    tu = t // p**s
    total = 0
    for k in range(1, 2 * r + 70):
        e = k * s - val_int(p, k)
        if e >= r:
            continue
        kk = k // p ** val_int(p, k)
        term = p**e * pow(tu, k, m) * pow(kk, -1, m)
        total += term if k % 2 else -term
    return total % m


def log_s(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S: exact fractions of the series of log(u^(p-1)) (p = 2: log(u^2) / 2 at r + 1)."""
    _, u, r = x
    if u == 0:
        raise no_value()
    if p == 2:
        m = 2 ** (r + 1)
        t = Fraction(pow(u, 2, m) - 1)
        f = frac_log1p(p, t, r + 1) / 2
        return reduce_fraction(p, f, r) if f else (r, 0, 0)
    m = p**r
    t = Fraction(pow(u, p - 1, m) - 1)
    f = frac_log1p(p, t, r) / (p - 1)
    return reduce_fraction(p, f, r) if f else (r, 0, 0)


def frac_log1p(p: int, t: Fraction, r: int) -> Fraction:
    """Partial sum of the logarithm series in fractions, enough terms for precision r."""
    if t == 0:
        return Fraction(0)
    s = val_int(p, t.numerator)
    total = Fraction(0)
    for k in range(1, 3 * r + 80):
        total += (-1) ** (k + 1) * t**k / k
        if k * s - val_int(p, k) > r + 64 and k > r + 64:
            break
    return total


def exp_prec(p: int, a: int) -> int:
    """Return the absolute precision of exp: min(a, max_precision(p))."""
    return min(a, max_precision(p))


def exp(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Return exp of x for v(x) >= 1 (p odd) or >= 2 (p = 2), to precision min(v + r, max)."""
    v, u, r = x
    lowest = 2 if p == 2 else 1
    if u == 0:
        if v < lowest:
            raise no_value()
        return (0, 1, exp_prec(p, v))
    if v < lowest:
        raise no_value()
    big_a = exp_prec(p, v + r)
    m = p**big_a
    total = 1
    fact_unit, fact_val = 1, 0
    for k in range(1, 2 * big_a + 2):
        kv = val_int(p, k)
        fact_val += kv
        fact_unit = fact_unit * (k // p**kv) % m
        e = k * v - fact_val
        if e >= big_a:
            continue
        total += p**e * pow(u, k, m) * pow(fact_unit, -1, m)
    return normalized(p, 0, total, big_a)


def exp_s(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S: exact fractions of sum x^k / k! with the integer p^v u, reduced at the end."""
    v, u, r = x
    lowest = 2 if p == 2 else 1
    if u == 0:
        if v < lowest:
            raise no_value()
        return (0, 1, exp_prec(p, v))
    if v < lowest:
        raise no_value()
    big_a = exp_prec(p, v + r)
    xi = p**v * u
    total = Fraction(0)
    for k in range(4 * big_a + 8):
        total += Fraction(xi**k, factorial(k))
    return reduce_fraction(p, total, big_a)


# ------------------------------------------------------------------ gamma (row MORITA-GAMMA)


def gamma_prec(p: int, a: int) -> int:
    """Return the absolute precision of the gamma result.

    It is min(a, largest b with p^b <= 2^20); 2 -> 1 for p = 2.
    """
    cap = 0
    while p ** (cap + 1) <= GAMMA_MODULUS:
        cap += 1
    b = min(a, cap)
    if p == 2 and b == 2:
        b = 1
    return b


def gamma_product(p: int, n: int, m: int) -> int:
    """(-1)^n times the product of the j in 1..n-1 that p does not divide, modulo m."""
    prod = 1
    for j in range(1, n):
        if j % p:
            prod = prod * j % m
    return (-prod if n % 2 else prod) % m


def morita_gamma(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Gamma_p(x) for x in Z_p by the product formula at n = x mod p^b."""
    if p > GAMMA_MODULUS:
        reject("x")
    v, u, _ = x
    a = abs_prec(x)
    if v < 0 or a < 1:
        raise no_value()
    b = gamma_prec(p, a)
    m = p**b
    n = 0 if u == 0 else (p**v * u) % m if v < b else 0
    return (0, gamma_product(p, n, m), b)


def morita_gamma_s(p: int, x: tuple[int, int, int]) -> tuple[int, int, int]:
    """Route S: the gamma recursion.

    Gamma(t + 1) = -t Gamma(t) (or -Gamma(t) when p | t) from Gamma(0) = 1, run to the
    representative n + p^b.
    """
    if p > GAMMA_MODULUS:
        reject("x")
    v, u, _ = x
    a = abs_prec(x)
    if v < 0 or a < 1:
        raise no_value()
    b = gamma_prec(p, a)
    m = p**b
    n = 0 if u == 0 else (p**v * u) % m if v < b else 0
    target = n + m if m <= 1 << 14 else n
    g = 1
    for t in range(target):
        g = (-t * g if t % p else -g) % m
    return (0, g, b)
