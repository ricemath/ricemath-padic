//! Regression checks for surviving mutants of `roots`, `logexp` and `hensel` (row 6).
#[cfg(test)]
mod common;

use ricemath_padic::hensel::roots_in_zp;
use ricemath_padic::{Error, Padic};

/// `x^2` has the double root 0 in `Z_5`. At the class `0 mod 5` the value and the
/// derivative are both 0, so the exact derivative test reports a zero derivative.
/// A changed `&&` (line 537) would descend instead and report a capacity error.
#[test]
fn double_root_reports_zero_derivative() {
    let mut out = [Padic::zero(5, 0).unwrap(); 2];
    assert_eq!(
        roots_in_zp(5, &[0, 0, 1], 3, &mut out),
        Err(Error::NoValue {
            reason: "derivative is zero at a0"
        })
    );
}

/// `x^2 (x - 1)` at 7: the class `0 mod 7` is a double root, so the call fails with the
/// zero derivative error even though the simple root 1 exists.
#[test]
fn double_root_with_simple_root_reports_zero_derivative() {
    let mut out = [Padic::zero(7, 0).unwrap(); 3];
    assert_eq!(
        roots_in_zp(7, &[0, 0, -1, 1], 4, &mut out),
        Err(Error::NoValue {
            reason: "derivative is zero at a0"
        })
    );
}

/// `x^2 - 2` at 7 has two simple irrational roots (residues 3 and 4). Both are found and
/// each squares to 2 modulo `7^6`.
#[test]
fn irrational_roots_square_to_two() {
    let mut out = [Padic::zero(7, 0).unwrap(); 2];
    assert_eq!(roots_in_zp(7, &[-2, 0, 1], 6, &mut out), Ok(2));
    let m = 7_u64.pow(6);
    let residues: Vec<u64> = out.iter().map(|r| r.unit() % 7).collect();
    assert_eq!(residues, [3, 4]);
    for root in out {
        assert_eq!(root.valuation(), 0);
        assert_eq!(root.precision(), 6);
        assert_eq!(root.unit() * root.unit() % m, 2);
    }
}
