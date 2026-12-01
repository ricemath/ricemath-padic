//! The Rust code blocks of the documentation pages, one test per block.

#[test]
fn readme_quick_start() {
    use ricemath_padic::{digits, from_rational, to_rational, valuation};

    assert_eq!(valuation(5, 250), Ok(3)); // 250 = 2 * 5^3
    let x = from_rational(5, 1, 3, 4).unwrap(); // 1/3 in Z_5, known modulo 5^4
    assert_eq!((x.valuation(), x.unit(), x.precision()), (0, 417, 4));
    let mut out = [0; 62];
    let n = digits(&x, &mut out).unwrap(); // base-5 digits, lowest first
    assert_eq!(out[..n], [2, 3, 1, 3]);
    assert_eq!(to_rational(&x), Ok((1, 3))); // rational reconstruction
}

#[test]
fn readme_errors() {
    use ricemath_padic::{Error, from_rational, valuation};

    assert!(matches!(valuation(5, 0), Err(Error::NoValue { .. })));
    assert!(matches!(
        valuation(4, 8),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let bad = from_rational(5, 1, 0, 4);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "den", .. })));
}
