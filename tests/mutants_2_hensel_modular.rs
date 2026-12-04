//! Tests that kill mutants of `hensel`, `modular` and `gamma` (see `docs/mutants/2-hensel-modular.md`).

use ricemath_padic::hensel::hensel_lift_general;

#[test]
fn general_lift_iterates_when_precision_exceeds_one() {
    // x^2 - 17 over Z_2 from a0 = 1 (mod 2): the start is wrong modulo 2^8, so the Newton loop must run.
    let root = hensel_lift_general(2, &[-17, 0, 1], 1, 1, 8).unwrap();
    assert_eq!(root.unit() * root.unit() % 256, 17);
    let root = hensel_lift_general(2, &[-17, 0, 1], 1, 1, 5).unwrap();
    assert_eq!(root.unit() * root.unit() % 32, 17);
}

use ricemath_padic::Error;
use ricemath_padic::hensel::newton_polygon;

#[test]
fn newton_polygon_output_capacity_boundary() {
    // x^2 + 1 over Q_2... p = 3: valuations (0, 0, 0): the hull has 2 vertices.
    let coeffs = [1_i64, 0, 1];
    let mut short = [(0_u32, 0_u32); 2];
    assert!(matches!(
        newton_polygon(3, &coeffs, &mut short),
        Err(Error::InvalidInput { .. })
    ));
    let mut exact = [(0_u32, 0_u32); 3];
    assert_eq!(newton_polygon(3, &coeffs, &mut exact), Ok(2));
    assert_eq!(&exact[..2], &[(0, 0), (2, 0)]);
    let mut roomy = [(0_u32, 0_u32); 5];
    assert_eq!(newton_polygon(3, &coeffs, &mut roomy), Ok(2));
}

#[test]
fn newton_polygon_drops_collinear_points() {
    // Valuations 0, 0, 0, 0 for p = 3 with coefficients 1,1,1,1: all points collinear, 2 vertices.
    let mut out = [(0_u32, 0_u32); 4];
    assert_eq!(newton_polygon(3, &[1, 1, 1, 1], &mut out), Ok(2));
    assert_eq!(&out[..2], &[(0, 0), (3, 0)]);
}
