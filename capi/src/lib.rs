//! Stateless C interface; outputs are written only on status 0; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_padic::{Error, Padic};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_PADIC_OK: i32 = 0;
/// Invalid input (`Error::InvalidInput`).
pub const RM_PADIC_INVALID_INPUT: i32 = 1;
/// No value (`Error::NoValue`).
pub const RM_PADIC_NO_VALUE: i32 = 2;
/// A pointer is null.
pub const RM_PADIC_NULL_POINTER: i32 = 3;
/// A core call panicked.
pub const RM_PADIC_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_PADIC_UNKNOWN_ERROR: i32 = 5;
/// Largest core modulus.
pub const RM_PADIC_MAX_MODULUS: u64 = ricemath_padic::MAX_MODULUS;
/// Largest absolute valuation.
pub const RM_PADIC_MAX_VALUATION: i32 = ricemath_padic::MAX_VALUATION;

/// Normal form `p^val * unit + O(p^(val + prec))`; zero has `unit = prec = 0`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmPadicValue {
    /// Prime.
    pub p: u64,
    /// Normalized unit, or zero.
    pub unit: u64,
    /// Valuation, or absolute precision for zero.
    pub val: i32,
    /// Relative precision.
    pub prec: u32,
}

/// Bits of an `i128` argument (two's complement) or a `u128` result, low half first.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmPadicInt128 {
    /// Low 64 bits.
    pub lo: u64,
    /// High 64 bits.
    pub hi: u64,
}

/// Error kind plus 256 times the one-based argument position, when named.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            RM_PADIC_INVALID_INPUT
                + inputs
                    .iter()
                    .zip(1_i32..)
                    .find_map(|(s, k)| (s == name).then_some(256 * k))
                    .unwrap_or(0)
        }
        Error::NoValue { .. } => RM_PADIC_NO_VALUE,
        _ => RM_PADIC_UNKNOWN_ERROR,
    }
}
/// Copy the core normal form.
#[must_use]
pub fn value_of(x: &Padic) -> RmPadicValue {
    RmPadicValue {
        p: x.prime(),
        unit: x.unit(),
        val: x.valuation(),
        prec: x.precision(),
    }
}
/// Validate a C normal form using the core constructor.
/// # Errors
/// Returns the core constructor's input error.
pub fn padic_of(v: &RmPadicValue) -> Result<Padic, Error> {
    Padic::new(v.p, v.val, v.unit, v.prec)
}
/// Interpret the two halves as a signed integer.
#[must_use]
pub fn int128_of(v: &RmPadicInt128) -> i128 {
    let [a, b, c, d, e, f, g, h] = v.lo.to_le_bytes();
    let [i, j, k, l, m, n, o, p] = v.hi.to_le_bytes();
    i128::from_le_bytes([a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p])
}
/// Preserve the bits of a signed integer.
#[must_use]
pub fn int128_from_i128(n: i128) -> RmPadicInt128 {
    int128_from_u128(u128::from_le_bytes(n.to_le_bytes()))
}
/// Preserve the bits of an unsigned integer.
#[must_use]
pub fn int128_from_u128(n: u128) -> RmPadicInt128 {
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = n.to_le_bytes();
    RmPadicInt128 {
        lo: u64::from_le_bytes([a, b, c, d, e, f, g, h]),
        hi: u64::from_le_bytes([i, j, k, l, m, n, o, p]),
    }
}

fn call(inputs: &[&str], nulls: &[bool], f: impl FnOnce() -> Result<(), Error>) -> i32 {
    if let Some(k) = nulls
        .iter()
        .zip(1_i32..)
        .find_map(|(null, k)| null.then_some(k))
    {
        return RM_PADIC_NULL_POINTER + 256 * k;
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_PADIC_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_or_else(|e| error_code(&e, inputs), |()| RM_PADIC_OK)
}

/// Construct a checked normal form.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_new(
    p: u64,
    val: i32,
    unit: u64,
    prec: u32,
    out: *mut RmPadicValue,
) -> i32 {
    call(
        &["p", "val", "unit", "prec", "out"],
        &[false, false, false, false, out.is_null()],
        || {
            let value = value_of(&Padic::new(p, val, unit, prec)?);
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out.write(value);
            }
            Ok(())
        },
    )
}
/// Construct zero with the given absolute precision exponent.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_zero(
    p: u64,
    absolute_precision: i32,
    out: *mut RmPadicValue,
) -> i32 {
    call(
        &["p", "absolute_precision", "out"],
        &[false, false, out.is_null()],
        || {
            let value = value_of(&Padic::zero(p, absolute_precision)?);
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out.write(value);
            }
            Ok(())
        },
    )
}
/// Return the exponent of `p` in `n`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_valuation(p: u64, n: *const RmPadicInt128, out: *mut u32) -> i32 {
    call(
        &["p", "n", "out"],
        &[false, n.is_null(), out.is_null()],
        || {
            // SAFETY: The caller supplies readable storage; call checked it is non-null.
            let n = int128_of(&unsafe { n.read() });
            let value = ricemath_padic::valuation(p, n)?;
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out.write(value);
            }
            Ok(())
        },
    )
}
/// Return the exponent of `p` in `num / den`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_rational_valuation(
    p: u64,
    num: *const RmPadicInt128,
    den: *const RmPadicInt128,
    out: *mut i32,
) -> i32 {
    call(
        &["p", "num", "den", "out"],
        &[false, num.is_null(), den.is_null(), out.is_null()],
        || {
            // SAFETY: The caller supplies readable storage; call checked it is non-null.
            let num = int128_of(&unsafe { num.read() });
            // SAFETY: The caller supplies readable storage; call checked it is non-null.
            let den = int128_of(&unsafe { den.read() });
            let value = ricemath_padic::rational_valuation(p, num, den)?;
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out.write(value);
            }
            Ok(())
        },
    )
}
/// Return the exponent of `p` in `n!`.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_factorial_valuation(p: u64, n: u64, out: *mut u64) -> i32 {
    call(&["p", "n", "out"], &[false, false, out.is_null()], || {
        let value = ricemath_padic::factorial_valuation(p, n)?;
        // SAFETY: The caller supplies writable storage; call checked it is non-null.
        unsafe {
            out.write(value);
        }
        Ok(())
    })
}
/// Return the exponent of `p` in the binomial coefficient `C(n, k)`.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_binomial_valuation(p: u64, n: u64, k: u64, out: *mut u64) -> i32 {
    call(
        &["p", "n", "k", "out"],
        &[false, false, false, out.is_null()],
        || {
            let value = ricemath_padic::binomial_valuation(p, n, k)?;
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out.write(value);
            }
            Ok(())
        },
    )
}
/// Return the exact absolute value as unsigned numerator and denominator bits.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// Output pointers must refer to distinct storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_padic_abs(
    p: u64,
    num: *const RmPadicInt128,
    den: *const RmPadicInt128,
    out_num: *mut RmPadicInt128,
    out_den: *mut RmPadicInt128,
) -> i32 {
    call(
        &["p", "num", "den", "out_num", "out_den"],
        &[
            false,
            num.is_null(),
            den.is_null(),
            out_num.is_null(),
            out_den.is_null(),
        ],
        || {
            // SAFETY: The caller supplies readable storage; call checked it is non-null.
            let num = int128_of(&unsafe { num.read() });
            // SAFETY: The caller supplies readable storage; call checked it is non-null.
            let den = int128_of(&unsafe { den.read() });
            let (a, b) = ricemath_padic::padic_abs(p, num, den)?;
            // SAFETY: The caller supplies writable storage; call checked it is non-null.
            unsafe {
                out_num.write(int128_from_u128(a));
            }
            // SAFETY: The caller supplies distinct writable storage; call checked it is non-null.
            unsafe {
                out_den.write(int128_from_u128(b));
            }
            Ok(())
        },
    )
}
/// Return the low-byte status kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static NUL-terminated name for the status kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_error_kind_name(code: i32) -> *const c_char {
    match rm_padic_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static NUL-terminated core version string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_version() -> *const c_char {
    static VERSION: [u8; ricemath_padic::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_padic::VERSION.len() + 1];
        let mut i = 0;
        while i < ricemath_padic::VERSION.len() {
            bytes[i] = ricemath_padic::VERSION.as_bytes()[i];
            i += 1;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{align_of, offset_of, size_of},
        ptr,
    };

    // Each invocation supplies valid local storage or a deliberate null pointer.
    macro_rules! invoke {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: Non-null pointers refer to live, aligned local values of the right type.
            unsafe { $f($($arg),*) }
        }};
    }

    #[test]
    fn constructors_and_errors() {
        let marker = RmPadicValue {
            p: 11,
            unit: 1,
            val: 0,
            prec: 1,
        };
        let mut out = marker;
        assert_eq!(invoke!(rm_padic_new(5, -1, 417, 4, &mut out)), 0);
        assert_eq!(out, value_of(&Padic::new(5, -1, 417, 4).unwrap()));
        assert_eq!(padic_of(&out), Padic::new(5, -1, 417, 4));
        assert_eq!(invoke!(rm_padic_zero(7, 3, &mut out)), 0);
        assert_eq!(out, value_of(&Padic::zero(7, 3).unwrap()));
        for (p, unit, code) in [(4, 1, 257), (5, 10, 769)] {
            out = marker;
            assert_eq!(invoke!(rm_padic_new(p, 0, unit, 4, &mut out)), code);
            assert_eq!(out, marker);
        }
        assert_eq!(invoke!(rm_padic_new(4, 0, 1, 1, &mut out)), 257);
        assert_eq!(out, marker);
    }

    #[test]
    fn valuation_exports() {
        let (mut v, mut r, mut count) = (999, 999, 999);
        let [n, zero, one, two, den] = [-96, 0, 1, 2, 27].map(int128_from_i128);
        assert_eq!(invoke!(rm_padic_valuation(2, &n, &mut v)), 0);
        assert_eq!(Ok(v), ricemath_padic::valuation(2, -96));
        assert_eq!(
            invoke!(rm_padic_rational_valuation(3, &two, &den, &mut r)),
            0
        );
        assert_eq!(Ok(r), ricemath_padic::rational_valuation(3, 2, 27));
        assert_eq!(invoke!(rm_padic_factorial_valuation(2, 10, &mut count)), 0);
        assert_eq!(Ok(count), ricemath_padic::factorial_valuation(2, 10));
        assert_eq!(
            invoke!(rm_padic_binomial_valuation(2, 10, 3, &mut count)),
            0
        );
        assert_eq!(Ok(count), ricemath_padic::binomial_valuation(2, 10, 3));
        for (p, num, den) in [(2, 7, 8), (2, 1, 1_i128 << 126)] {
            let (num, den) = (int128_from_i128(num), int128_from_i128(den));
            let (mut a, mut b) = (zero, zero);
            assert_eq!(
                invoke!(rm_padic_padic_abs(p, &num, &den, &mut a, &mut b)),
                0
            );
            let (x, y) = ricemath_padic::padic_abs(p, int128_of(&num), int128_of(&den)).unwrap();
            assert_eq!((a, b), (int128_from_u128(x), int128_from_u128(y)));
        }
        let min = int128_from_i128(i128::MIN);
        assert_eq!(invoke!(rm_padic_valuation(2, &min, &mut v)), 0);
        assert_eq!(v, 127);
        assert_eq!(invoke!(rm_padic_valuation(2, &zero, &mut v)), 2);
        assert_eq!(v, 127);
        assert_eq!(
            invoke!(rm_padic_rational_valuation(3, &one, &zero, &mut r)),
            769
        );
        assert_eq!(r, -3);
        assert_eq!(invoke!(rm_padic_valuation(2, &one, ptr::null_mut())), 771);
        assert_eq!(invoke!(rm_padic_valuation(2, ptr::null(), &mut v)), 515);
        assert_eq!(v, 127);
        assert_eq!(
            invoke!(rm_padic_valuation(4, ptr::null(), ptr::null_mut())),
            515
        );
    }

    #[test]
    fn integer_bits_and_status_text() {
        for n in [0, 1, -1, i128::MIN, i128::MAX] {
            assert_eq!(int128_of(&int128_from_i128(n)), n);
        }
        assert_eq!(
            int128_from_u128(u128::MAX),
            RmPadicInt128 {
                lo: u64::MAX,
                hi: u64::MAX
            }
        );
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["p"]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "q",
                    reason: "r"
                },
                &["p"]
            ),
            1
        );
        for (code, text) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (513, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(rm_padic_error_kind(code), code & 255);
            // SAFETY: The function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_padic_error_kind_name(code)) },
                text
            );
        }
        // SAFETY: The function returns a static NUL-terminated version string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_padic_version()) }.to_str(),
            Ok(ricemath_padic::VERSION)
        );
    }

    #[test]
    fn layouts() {
        assert_eq!(
            (size_of::<RmPadicValue>(), align_of::<RmPadicValue>()),
            (24, 8)
        );
        assert_eq!(
            (
                offset_of!(RmPadicValue, p),
                offset_of!(RmPadicValue, unit),
                offset_of!(RmPadicValue, val),
                offset_of!(RmPadicValue, prec)
            ),
            (0, 8, 16, 20)
        );
        assert_eq!(
            (size_of::<RmPadicInt128>(), align_of::<RmPadicInt128>()),
            (16, 8)
        );
        assert_eq!(
            (offset_of!(RmPadicInt128, lo), offset_of!(RmPadicInt128, hi)),
            (0, 8)
        );
    }
}
