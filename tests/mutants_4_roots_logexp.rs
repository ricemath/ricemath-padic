//! Regression checks for surviving mutants of `roots`, `logexp` and `hensel` (row 4).
#[cfg(test)]
mod common;

use ricemath_padic::Padic;
use ricemath_padic::hensel::{hensel_lift_general, roots_in_zp};
use ricemath_padic::logexp::is_nth_power;

#[test]
fn nth_power_test_accepts_valuation_zero() {
    // Given 4 = 2^2 and 8 = 2^3 in Z_5, the valuation 0 is divisible by every n.
    let four = Padic::new(5, 0, 4, 3).unwrap();
    assert_eq!(is_nth_power(&four, 2), Ok(true));
    let eight = Padic::new(5, 0, 8, 3).unwrap();
    assert_eq!(is_nth_power(&eight, 3), Ok(true));
    // Given 5^3 * 8 = 10^3, a cube with valuation 3, and 5 * 4, not a square.
    let thousand = Padic::new(5, 3, 8, 3).unwrap();
    assert_eq!(is_nth_power(&thousand, 3), Ok(true));
    let twenty = Padic::new(5, 1, 4, 3).unwrap();
    assert_eq!(is_nth_power(&twenty, 2), Ok(false));
}

#[test]
fn irrational_simple_roots_are_found() {
    // Given x^2 - 2 over Z_7: 3^2 = 9 = 2 mod 7, so it has two simple roots
    // with residues 3 and 4, and no integer root (the value never vanishes exactly).
    let mut out = [Padic::new(7, 0, 1, 1).unwrap(); 2];
    assert_eq!(roots_in_zp(7, &[-2, 0, 1], 3, &mut out), Ok(2));
    let m = 7_u64.pow(3);
    for (root, residue) in out.iter().zip([3, 4]) {
        assert_eq!((root.valuation(), root.precision()), (0, 3));
        assert_eq!(root.unit() % 7, residue);
        assert_eq!(root.unit() * root.unit() % m, 2);
    }
    // Given x^2 + 1 over Z_5: 2^2 = 4 = -1 mod 5, roots with residues 2 and 3.
    assert_eq!(roots_in_zp(5, &[1, 0, 1], 4, &mut out), Ok(2));
    let m = 5_u64.pow(4);
    for (root, residue) in out.iter().zip([2, 3]) {
        assert_eq!(root.unit() % 5, residue);
        assert_eq!((root.unit() * root.unit() + 1) % m, 0);
    }
}

#[test]
fn general_lift_from_an_unreduced_start() {
    // Given x^2 - 17 over Z_2 with a0 = 1 < 2^3: f'(1) = 2 (d = 1), f(1) = -16 (e = 4 > 2d).
    for (k, prec) in [(3, 1), (3, 2), (3, 8), (5, 20)] {
        let root = hensel_lift_general(2, &[-17, 0, 1], 1, k, prec).unwrap();
        let m = 1_u64 << prec;
        assert_eq!(root.valuation(), 0);
        assert!(root.unit() < m);
        assert_eq!(root.unit() % m.min(8), 1 % m.min(8));
        // The square of the root equals 17 modulo 2^(prec + 1).
        let wide = u128::from(root.unit());
        assert_eq!(
            (wide * wide) % (u128::from(m) * 2),
            17 % (u128::from(m) * 2)
        );
    }
}
