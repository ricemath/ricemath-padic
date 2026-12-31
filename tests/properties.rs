//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! All values are exact, so a law holds as equality, or as agreement up to the absolute precision that
//! the documentation of each function states.

use ricemath_padic::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// An integer in `low..high`.
    fn number(&mut self, low: i64, high: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let span = u64::try_from(i128::from(high) - i128::from(low)).unwrap();
        low + i64::try_from(self.0 % span).unwrap()
    }
}

/// Runs a law with `N` random integers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(i64, i64); N], check: impl Fn([i64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

const PRIMES: [u64; 6] = [2, 3, 5, 7, 11, 13];

fn prime(k: i64) -> u64 {
    PRIMES[usize::try_from(k).unwrap()]
}

fn int(p: u64, n: i64, prec: u32) -> Padic {
    from_integer(p, n.into(), prec).unwrap()
}

/// `a` and `b` agree up to the smaller absolute precision of the two.
fn agree(what: &str, a: &Padic, b: &Padic) {
    let d = sub(a, b).unwrap();
    let limit = a.absolute_precision().min(b.absolute_precision());
    assert!(
        d.is_zero() || i64::from(d.valuation()) >= limit,
        "{what}: {a:?} and {b:?}"
    );
}

#[test]
fn valuation_of_a_product_is_the_sum() {
    law(1, [(0, 6), (1, 100_000), (1, 100_000)], |[k, a, b]| {
        let p = prime(k);
        let (a, b) = (i128::from(a), i128::from(b));
        let sum = valuation(p, a).unwrap() + valuation(p, b).unwrap();
        assert_eq!(valuation(p, a * b).unwrap(), sum, "p={p} a={a} b={b}");
    });
}

#[test]
fn legendre_formula_and_binomial_valuation() {
    law(2, [(0, 6), (0, 5_000), (0, 5_000)], |[k, n, m]| {
        let p = prime(k);
        let (n, m) = (u64::try_from(n).unwrap(), u64::try_from(m).unwrap());
        let (n, m) = (n.max(m), n.min(m));
        let mut digit_sum = 0;
        let mut rest = n;
        while rest > 0 {
            digit_sum += rest % p;
            rest /= p;
        }
        assert_eq!(
            factorial_valuation(p, n).unwrap(),
            (n - digit_sum) / (p - 1)
        );
        let want = factorial_valuation(p, n).unwrap()
            - factorial_valuation(p, m).unwrap()
            - factorial_valuation(p, n - m).unwrap();
        assert_eq!(
            binomial_valuation(p, n, m).unwrap(),
            want,
            "p={p} n={n} m={m}"
        );
    });
}

#[test]
fn addition_and_multiplication_have_inverses() {
    law(
        3,
        [(0, 6), (-100_000, 100_000), (-100_000, 100_000)],
        |[k, a, b]| {
            let p = prime(k);
            let (x, y) = (int(p, a, 12), int(p, b, 12));
            let sum = add(&x, &y).unwrap();
            agree("sub after add", &sub(&sum, &y).unwrap(), &x);
            agree("add commutes", &sum, &add(&y, &x).unwrap());
            agree(
                "neg",
                &add(&x, &neg(&x)).unwrap(),
                &Padic::zero(p, 0).unwrap(),
            );
            if b % i64::try_from(p).unwrap() != 0 {
                let product = mul(&x, &y).unwrap();
                agree("div after mul", &div(&product, &y).unwrap(), &x);
                agree(
                    "inverse",
                    &mul(&y, &inverse(&y).unwrap()).unwrap(),
                    &int(p, 1, 12),
                );
            }
        },
    );
}

#[test]
fn powers_add_their_exponents() {
    law(
        4,
        [(0, 6), (1, 10_000), (-6, 7), (-6, 7)],
        |[k, a, e, f]| {
            let p = prime(k);
            let x = int(p, a, 10);
            if a % i64::try_from(p).unwrap() == 0 {
                return;
            }
            let both = mul(&pow(&x, e).unwrap(), &pow(&x, f).unwrap()).unwrap();
            agree("x^e x^f", &both, &pow(&x, e + f).unwrap());
        },
    );
}

#[test]
fn a_fraction_goes_to_p_adic_and_back() {
    law(5, [(0, 6), (-100, 100), (1, 100)], |[k, n, d]| {
        let p = prime(k);
        let (n, d) = (i128::from(n), i128::from(d));
        let x = from_rational(p, n, d, 16).unwrap();
        let (a, b) = to_rational(&x).unwrap();
        assert_eq!(a * d, n * b, "p={p} n={n} d={d} gave {a}/{b}");
    });
}

#[test]
fn digits_round_trip() {
    law(6, [(0, 6), (-100_000, 100_000), (1, 9)], |[k, n, d]| {
        let p = prime(k);
        let x = from_rational(p, n.into(), d.into(), 8).unwrap();
        if x.is_zero() {
            return;
        }
        let mut out = [0_u64; 8];
        let count = digits(&x, &mut out).unwrap();
        let y = from_digits(p, x.valuation(), &out[..count]).unwrap();
        assert_eq!(x, y, "p={p} n={n} d={d}");
    });
}

#[test]
fn gamma_reflection_has_the_sign_of_the_residue() {
    law(7, [(1, 6), (-5_000, 5_000)], |[k, n]| {
        let p = prime(k);
        let x = int(p, n, 6);
        let one_minus = sub(&int(p, 1, 6), &x).unwrap();
        let product = mul(
            &morita_gamma(&x).unwrap(),
            &morita_gamma(&one_minus).unwrap(),
        )
        .unwrap();
        let p_signed = i64::try_from(p).unwrap();
        let residue = match n.rem_euclid(p_signed) {
            0 => p_signed,
            r => r,
        };
        let sign = if residue % 2 == 0 { 1 } else { -1 };
        agree("gamma reflection", &product, &int(p, sign, 6));
    });
}

#[test]
fn a_lifted_root_is_a_root() {
    law(8, [(1, 6), (1, 500)], |[k, c]| {
        let p = prime(k);
        let p_signed = i64::try_from(p).unwrap();
        let mut residues = [0_u64; 16];
        let count = roots_mod_p(p, &[-c, 0, 1], &mut residues).unwrap();
        for &r in &residues[..count] {
            assert_eq!(u64::try_from(c).unwrap() % p, r * r % p);
            if r != 0 {
                let root = hensel_lift(p, &[-c, 0, 1], r, 8).unwrap();
                agree("root squared", &mul(&root, &root).unwrap(), &int(p, c, 8));
            }
        }
        assert!(count <= 2 || p_signed == 0);
    });
}

#[test]
fn log_of_a_product_is_the_sum_of_logs() {
    law(9, [(1, 6), (1, 500), (1, 500)], |[k, a, b]| {
        let p = prime(k);
        let p_signed = i64::try_from(p).unwrap();
        let (x, y) = (int(p, 1 + p_signed * a, 8), int(p, 1 + p_signed * b, 8));
        let left = log(&mul(&x, &y).unwrap()).unwrap();
        let right = add(&log(&x).unwrap(), &log(&y).unwrap()).unwrap();
        agree("log", &left, &right);
    });
}

#[test]
fn exp_undoes_log() {
    law(10, [(1, 6), (1, 500)], |[k, a]| {
        let p = prime(k);
        let x = int(p, 1 + i64::try_from(p).unwrap() * a, 8);
        agree("exp log", &exp(&log(&x).unwrap()).unwrap(), &x);
    });
}

#[test]
fn a_square_root_squares_back() {
    law(11, [(1, 6), (1, 5_000)], |[k, n]| {
        let p = prime(k);
        let x = int(p, n * n, 8);
        let root = sqrt(&x).unwrap();
        agree("sqrt", &mul(&root, &root).unwrap(), &x);
        assert!(is_square(&x).unwrap());
    });
}

#[test]
fn teichmuller_has_order_dividing_p_minus_one() {
    law(12, [(1, 6), (1, 1_000)], |[k, a]| {
        let p = prime(k);
        let a = u64::try_from(a).unwrap() % p;
        if a == 0 {
            return;
        }
        let t = teichmuller(p, a, 8).unwrap();
        agree(
            "teichmuller order",
            &pow(&t, i64::try_from(p - 1).unwrap()).unwrap(),
            &int(p, 1, 8),
        );
        assert_eq!(t.unit() % p, a % p, "residue of the lift");
    });
}

#[test]
fn hilbert_symbol_is_symmetric_and_bimultiplicative() {
    law(
        13,
        [(0, 6), (1, 200), (1, 200), (1, 200)],
        |[k, a, b, c]| {
            let p = prime(k);
            let (x, y, z) = (int(p, a, 10), int(p, b, 10), int(p, c, 10));
            let s = |u: &Padic, v: &Padic| hilbert_symbol(u, v).unwrap();
            assert_eq!(s(&x, &y), s(&y, &x), "symmetry p={p} a={a} b={b}");
            let yz = mul(&y, &z).unwrap();
            assert_eq!(s(&x, &yz), s(&x, &y) * s(&x, &z), "p={p} a={a} b={b} c={c}");
            assert_eq!(s(&x, &neg(&x)), 1, "(a,-a) p={p} a={a}");
        },
    );
}
