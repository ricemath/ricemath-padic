//! Exact principal-unit replay and algebraic identities (route P).
#[cfg(test)]
mod common;

use ricemath_padic::arith::{add, mul, pow, sub};
use ricemath_padic::convert::{from_integer, from_rational};
use ricemath_padic::logexp::{exp, log, principal_root, principal_unit, unit_power};
use ricemath_padic::roots::teichmuller;
use ricemath_padic::{Error, Padic};

#[test]
fn principal_unit_identities() {
    for p in [2, 3, 5, 7, 101] {
        for n in 1..20 {
            if n % p == 0 { continue; }
            let x = from_integer(p, i128::from(n), 6).unwrap();
            let u = principal_unit(&x).unwrap();
            assert_eq!(u.precision(), x.precision());
            assert_eq!(log(&u), log(&x));
            if p != 2 {
                let w = teichmuller(p, n % p, 6).unwrap();
                assert_eq!(mul(&u, &w).unwrap(), x);
            }
        }
    }
}
