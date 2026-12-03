//! Stateless C interface; outputs are written only on status 0; returned strings are static.
//!
//! Input arrays use a pointer and length; output arrays use a pointer, capacity and count
//! pointer. Every pointer except `detail` must be non-null, even for zero length; null
//! returns `RM_PADIC_NULL_POINTER + 256 * (argument index + 1)` (indices start at zero).
//! Results are staged in bounded stack buffers; success copies only `count` entries.
//! Errors leave output arrays and counts unchanged. A null `detail` is allowed.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_padic::{Error, Padic, arith, convert, expansion, gamma, hensel, logexp, roots};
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
/// The `expected` integer is present.
pub const RM_PADIC_DETAIL_EXPECTED: u32 = 1;
/// The `found` integer is present.
pub const RM_PADIC_DETAIL_FOUND: u32 = 2;
/// The `index` integer is present.
pub const RM_PADIC_DETAIL_INDEX: u32 = 4;
/// The `expected_value` number is present.
pub const RM_PADIC_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` number is present.
pub const RM_PADIC_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details; numbers are valid only when their presence bit is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPadicErrorDetail {
    /// Status code, zero on success.
    pub code: i32,
    /// Presence bits for numeric fields; currently always zero.
    pub set: u32,
    /// Expected integer, or zero when absent.
    pub expected: u64,
    /// Found integer, or zero when absent.
    pub found: u64,
    /// Index, or zero when absent.
    pub index: u64,
    /// Expected numeric value, or zero when absent.
    pub expected_value: f64,
    /// Found numeric value, or zero when absent.
    pub found_value: f64,
    /// Core field name or C pointer argument, NUL-terminated UTF-8.
    pub field: [c_char; 32],
    /// Reason, NUL-terminated UTF-8.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmPadicErrorDetail = RmPadicErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact error carried until the final C boundary write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Preserve the core field and reason with the C argument status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
impl Fault {
    /// Build zero-filled caller details with UTF-8 texts cut at character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmPadicErrorDetail {
        let mut result = EMPTY_DETAIL;
        result.code = self.code;
        copy_text(self.field, &mut result.field);
        copy_text(self.reason, &mut result.reason);
        result
    }
}
fn copy_text(text: &str, dest: &mut [c_char]) {
    let mut length = text.len().min(dest.len().saturating_sub(1));
    while !text.is_char_boundary(length) {
        length -= 1;
    }
    for (slot, byte) in dest.iter_mut().zip(text.bytes().take(length)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmPadicErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: The export's caller supplies aligned, writable, nonoverlapping storage.
        unsafe { detail.write(value) };
    }
    value.code
}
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
            let arg = inputs.iter().zip(1_i32..).find(|(s, _)| *s == name);
            RM_PADIC_INVALID_INPUT + arg.map_or(0, |(_, k)| 256 * k)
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
fn call<T>(
    inputs: &[&'static str],
    nulls: &[bool],
    f: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Fault> {
    for ((null, field), k) in nulls.iter().zip(inputs).zip(1_i32..) {
        if *null {
            return Err(Fault {
                code: RM_PADIC_NULL_POINTER + 256 * k,
                field,
                reason: "the pointer is null",
            });
        }
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_PADIC_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| fault_of(&e, inputs))
}
// These macros expand only inside exports, after call has checked every pointer.
macro_rules! read_int {
    ($p:ident) => {{
        // SAFETY: The caller supplies readable storage; call checked it is non-null.
        int128_of(&unsafe { $p.read() })
    }};
}
macro_rules! write {
    ($p:ident, $value:expr) => {{
        let value = $value;
        // SAFETY: The caller supplies writable storage; call checked it is non-null.
        unsafe { $p.write(value) };
    }};
}
macro_rules! run {
    ($detail:ident; [$($arg:ident),*]; $nulls:expr; $body:block) => {
        finish(call(&[$(stringify!($arg)),*], &$nulls, || { $body; Ok(()) }), $detail)
    };
}
// Reuse null checks and panic containment while retaining conversion faults.
fn call_fault(
    inputs: &[&'static str],
    nulls: &[bool],
    f: impl FnOnce() -> Result<(), Fault>,
) -> Result<(), Fault> {
    call(inputs, nulls, || Ok(f()))?
}
macro_rules! read_value {
    ($p:ident, $position:expr) => {{
        // SAFETY: The caller supplies readable storage; call checked it is non-null.
        padic_of(&unsafe { $p.read() }).map_err(|error| {
            let mut fault = fault_of(&error, &[]);
            fault.code = RM_PADIC_INVALID_INPUT + 256 * $position;
            fault
        })?
    }};
}
macro_rules! padic_unary {
    ($doc:literal, $name:ident, |$x:ident| $core:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null pointers must be aligned and valid for their typed read or write.
        /// `detail` may be null; otherwise it must not overlap another argument.
        /// Each call in progress uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            x: *const RmPadicValue,
            out: *mut RmPadicValue,
            detail: *mut RmPadicErrorDetail,
        ) -> i32 {
            finish(
                call_fault(&["x", "out"], &[x.is_null(), out.is_null()], || {
                    let x = read_value!(x, 1);
                    let $x = &x;
                    let value = ($core).map_err(|e| fault_of(&e, &["x", "out"]))?;
                    write!(out, value_of(&value));
                    Ok(())
                }),
                detail,
            )
        }
    };
}
macro_rules! padic_binary {
    ($doc:literal, $name:ident, |$a:ident, $b:ident| $core:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null pointers must be aligned and valid for their typed read or write.
        /// `detail` may be null; otherwise it must not overlap another argument.
        /// Each call in progress uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            a: *const RmPadicValue,
            b: *const RmPadicValue,
            out: *mut RmPadicValue,
            detail: *mut RmPadicErrorDetail,
        ) -> i32 {
            finish(
                call_fault(
                    &["a", "b", "out"],
                    &[a.is_null(), b.is_null(), out.is_null()],
                    || {
                        let a = read_value!(a, 1);
                        let b = read_value!(b, 2);
                        let ($a, $b) = (&a, &b);
                        let value = ($core).map_err(|e| fault_of(&e, &["a", "b", "out"]))?;
                        write!(out, value_of(&value));
                        Ok(())
                    },
                ),
                detail,
            )
        }
    };
}
// Keep export declarations on one line for the C header generator.
#[rustfmt::skip]
padic_binary!("Return the sum.", rm_padic_add, |a, b| arith::add(a, b));
#[rustfmt::skip]
padic_binary!("Return the difference.", rm_padic_sub, |a, b| arith::sub(a, b));
#[rustfmt::skip]
padic_binary!("Return the product.", rm_padic_mul, |a, b| arith::mul(a, b));
#[rustfmt::skip]
padic_binary!("Return the quotient.", rm_padic_div, |a, b| arith::div(a, b));
#[rustfmt::skip]
padic_unary!("Return the additive inverse.", rm_padic_neg, |x| Ok(arith::neg(x)));
#[rustfmt::skip]
padic_unary!("Return the inverse.", rm_padic_inverse, |x| arith::inverse(x));
#[rustfmt::skip]
padic_unary!("Return the Iwasawa logarithm.", rm_padic_log, |x| logexp::log(x));
#[rustfmt::skip]
padic_unary!("Return the exponential.", rm_padic_exp, |x| logexp::exp(x));
#[rustfmt::skip]
padic_unary!("Return Morita's gamma.", rm_padic_morita_gamma, |x| gamma::morita_gamma(x));
#[rustfmt::skip]
padic_unary!("Return a square root.", rm_padic_sqrt, |x| roots::sqrt(x));
/// Raise a value to an integer power.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` may be null; otherwise it must not overlap another argument.
/// Each call in progress uses its own detail struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_pow(
    x: *const RmPadicValue,
    e: i64,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    finish(
        call_fault(
            &["x", "e", "out"],
            &[x.is_null(), false, out.is_null()],
            || {
                let x = read_value!(x, 1);
                let value = arith::pow(&x, e).map_err(|e| fault_of(&e, &["x", "e", "out"]))?;
                write!(out, value_of(&value));
                Ok(())
            },
        ),
        detail,
    )
}
/// Write 1 if the value is a square, otherwise 0.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` may be null; otherwise it must not overlap another argument.
/// Each call in progress uses its own detail struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_is_square(
    x: *const RmPadicValue,
    out: *mut i32,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    finish(
        call_fault(&["x", "out"], &[x.is_null(), out.is_null()], || {
            let x = read_value!(x, 1);
            let value = roots::is_square(&x).map_err(|e| fault_of(&e, &["x", "out"]))?;
            write!(out, i32::from(value));
            Ok(())
        }),
        detail,
    )
}
/// Return the Teichmuller representative of a residue.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed write.
/// `detail` may be null; otherwise it must not overlap another argument.
/// Each call in progress uses its own detail struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_teichmuller(
    p: u64,
    a: u64,
    prec: u32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, a, prec, out]; [false, false, false, out.is_null()]; {
        write!(out, value_of(&roots::teichmuller(p, a, prec)?));
    })
}
/// Convert a signed 128-bit integer at relative precision `prec`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` may be null; otherwise it must not overlap another argument.
/// Each call in progress uses its own detail struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_from_integer(
    p: u64,
    n: *const RmPadicInt128,
    prec: u32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, n, prec, out]; [false, n.is_null(), false, out.is_null()]; {
        write!(out, value_of(&convert::from_integer(p, read_int!(n), prec)?));
    })
}
/// Convert a signed 128-bit fraction at relative precision `prec`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` may be null; otherwise it must not overlap another argument.
/// Each call in progress uses its own detail struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_from_rational(
    p: u64,
    num: *const RmPadicInt128,
    den: *const RmPadicInt128,
    prec: u32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, num, den, prec, out]; [false, num.is_null(), den.is_null(), false, out.is_null()]; {
        write!(out, value_of(&convert::from_rational(p, read_int!(num), read_int!(den), prec)?));
    })
}
/// Construct a checked normal form.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_new(
    p: u64,
    val: i32,
    unit: u64,
    prec: u32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, val, unit, prec, out]; [false, false, false, false, out.is_null()]; {
        write!(out, value_of(&Padic::new(p, val, unit, prec)?));
    })
}
/// Construct zero with the given absolute precision exponent.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_zero(
    p: u64,
    absolute_precision: i32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, absolute_precision, out]; [false, false, out.is_null()]; {
        write!(out, value_of(&Padic::zero(p, absolute_precision)?));
    })
}
/// Return the exponent of `p` in `n`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_valuation(
    p: u64,
    n: *const RmPadicInt128,
    out: *mut u32,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, n, out]; [false, n.is_null(), out.is_null()]; {
        write!(out, ricemath_padic::valuation(p, read_int!(n))?);
    })
}
/// Return the exponent of `p` in `num / den`.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_rational_valuation(
    p: u64,
    num: *const RmPadicInt128,
    den: *const RmPadicInt128,
    out: *mut i32,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, num, den, out]; [false, num.is_null(), den.is_null(), out.is_null()]; {
        write!(out, ricemath_padic::rational_valuation(p, read_int!(num), read_int!(den))?);
    })
}
/// Return the exponent of `p` in `n!`.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_factorial_valuation(
    p: u64,
    n: u64,
    out: *mut u64,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, n, out]; [false, false, out.is_null()]; {
        write!(out, ricemath_padic::factorial_valuation(p, n)?);
    })
}
/// Return the exponent of `p` in the binomial coefficient `C(n, k)`.
/// # Safety
/// `out` must be null or valid and aligned for one writable value.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_binomial_valuation(
    p: u64,
    n: u64,
    k: u64,
    out: *mut u64,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, n, k, out]; [false, false, false, out.is_null()]; {
        write!(out, ricemath_padic::binomial_valuation(p, n, k)?);
    })
}
/// Return the exact absolute value as unsigned numerator and denominator bits.
/// # Safety
/// Non-null pointers must be aligned and valid for their typed read or write.
/// Output pointers must refer to distinct storage.
/// `detail` is null, or aligned and valid for a write of one struct, and does not
/// overlap another argument (not checked). Each thread or task uses its own struct
/// for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_padic_abs(
    p: u64,
    num: *const RmPadicInt128,
    den: *const RmPadicInt128,
    out_num: *mut RmPadicInt128,
    out_den: *mut RmPadicInt128,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, num, den, out_num, out_den]; [false, num.is_null(), den.is_null(), out_num.is_null(), out_den.is_null()]; {
        let (a, b) = ricemath_padic::padic_abs(p, read_int!(num), read_int!(den))?;
        write!(out_num, int128_from_u128(a));
        write!(out_den, int128_from_u128(b));
    })
}
// These macros are used only within checked C boundaries.
macro_rules! read_array {
    ($p:ident, $len:ident) => {{
        // SAFETY: The caller supplies a readable array of this length; call checked non-null.
        unsafe { core::slice::from_raw_parts($p, $len) }
    }};
}
macro_rules! copy_results {
    ($buffer:ident, $n:ident, $out:ident, $count:ident, $convert:expr) => {
        for (index, value) in $buffer.iter().take($n).enumerate() {
            let slot = $out.wrapping_add(index);
            write!(slot, ($convert)(value));
        }
        write!($count, $n);
    };
}
/// Return all known unit digits, lowest first.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes, with `out_len`
/// writable entries at `out`. Outputs and `detail` must not overlap any other argument.
/// `detail` may be null; otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_digits(
    x: *const RmPadicValue,
    out: *mut u64,
    out_len: usize,
    count: *mut usize,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    let inputs = &["x", "out", "out_len", "count"];
    finish(
        call_fault(
            inputs,
            &[x.is_null(), out.is_null(), false, count.is_null()],
            || {
                let x = read_value!(x, 1);
                let mut buffer = [0; 62];
                let n = expansion::digits(&x, buffer.split_at_mut(out_len.min(62)).0)
                    .map_err(|e| fault_of(&e, inputs))?;
                copy_results!(buffer, n, out, count, |v: &u64| *v);
                Ok(())
            },
        ),
        detail,
    )
}
/// Construct a value from lowest-first digits.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes; `digits` has
/// `digits_len` readable entries. Outputs and `detail` must not overlap another argument.
/// `detail` may be null; otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_from_digits(
    p: u64,
    val: i32,
    digits: *const u64,
    digits_len: usize,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, val, digits, digits_len, out]; [false, false, digits.is_null(), false, out.is_null()]; {
        let digits = read_array!(digits, digits_len);
        write!(out, value_of(&expansion::from_digits(p, val, digits)?));
    })
}
/// Reconstruct a bounded rational as signed numerator and denominator bits.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes.
/// Outputs and `detail` must not overlap any other argument.
/// `detail` may be null; otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_to_rational(
    x: *const RmPadicValue,
    out_num: *mut RmPadicInt128,
    out_den: *mut RmPadicInt128,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    let inputs = &["x", "out_num", "out_den"];
    finish(
        call_fault(
            inputs,
            &[x.is_null(), out_num.is_null(), out_den.is_null()],
            || {
                let x = read_value!(x, 1);
                let (num, den) = expansion::to_rational(&x).map_err(|e| fault_of(&e, inputs))?;
                write!(out_num, int128_from_i128(num));
                write!(out_den, int128_from_i128(den));
                Ok(())
            },
        ),
        detail,
    )
}
/// Return polynomial roots modulo `p` in ascending order.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes; `coeffs` has
/// `coeffs_len` readable entries and `out` has `out_len` writable entries.
/// Outputs and `detail` must not overlap any other argument. `detail` may be null;
/// otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_roots_mod_p(
    p: u64,
    coeffs: *const i64,
    coeffs_len: usize,
    out: *mut u64,
    out_len: usize,
    count: *mut usize,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, coeffs, coeffs_len, out, out_len, count];
        [false, coeffs.is_null(), false, out.is_null(), false, count.is_null()]; {
        let coeffs = read_array!(coeffs, coeffs_len);
        let mut buffer = [0; 32];
        let n = hensel::roots_mod_p(p, coeffs, buffer.split_at_mut(out_len.min(32)).0)?;
        copy_results!(buffer, n, out, count, |v: &u64| *v);
    })
}
/// Lift one simple polynomial root to the requested absolute precision.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes; `coeffs` has
/// `coeffs_len` readable entries. Outputs and `detail` must not overlap another argument.
/// `detail` may be null; otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_hensel_lift(
    p: u64,
    coeffs: *const i64,
    coeffs_len: usize,
    a0: u64,
    prec: u32,
    out: *mut RmPadicValue,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, coeffs, coeffs_len, a0, prec, out];
        [false, coeffs.is_null(), false, false, false, out.is_null()]; {
        let coeffs = read_array!(coeffs, coeffs_len);
        write!(out, value_of(&hensel::hensel_lift(p, coeffs, a0, prec)?));
    })
}
/// Return the lifts of all simple polynomial roots in residue order.
/// # Safety
/// Non-null pointers must be aligned and valid for typed reads or writes; `coeffs` has
/// `coeffs_len` readable entries and `out` has `out_len` writable entries.
/// Outputs and `detail` must not overlap any other argument. `detail` may be null;
/// otherwise it is writable for one struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_padic_simple_roots(
    p: u64,
    coeffs: *const i64,
    coeffs_len: usize,
    prec: u32,
    out: *mut RmPadicValue,
    out_len: usize,
    count: *mut usize,
    detail: *mut RmPadicErrorDetail,
) -> i32 {
    run!(detail; [p, coeffs, coeffs_len, prec, out, out_len, count];
        [false, coeffs.is_null(), false, false, out.is_null(), false, count.is_null()]; {
        let coeffs = read_array!(coeffs, coeffs_len);
        let mut buffer = [Padic::zero(2, 0)?; 32];
        let n = hensel::simple_roots(p, coeffs, prec, buffer.split_at_mut(out_len.min(32)).0)?;
        copy_results!(buffer, n, out, count, value_of);
    })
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
        let mut source = ricemath_padic::VERSION.as_bytes();
        let mut dest: &mut [u8] = &mut bytes;
        while let (Some((s, rest)), Some((d, tail))) =
            (source.split_first(), dest.split_first_mut())
        {
            *d = *s;
            source = rest;
            dest = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use core::mem::{align_of, offset_of, size_of};
    use core::ptr;
    macro_rules! eq {
        ($a:expr; $b:expr) => {
            assert_eq!($a, $b)
        };
    }
    // Each invocation supplies valid local storage or a deliberate null pointer.
    macro_rules! invoke {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: Non-null pointers refer to live, aligned local values of the right type.
            unsafe { $f($($arg),*, ptr::null_mut()) }
        }};
    }
    // Given the core examples, when the C exports run, then results and tails agree.
    #[test]
    fn expansion_examples() {
        let mut out = [99; 5];
        let mut count = 99;
        for x in [Padic::new(5, 0, 7, 3).unwrap(), Padic::zero(5, 4).unwrap()] {
            let v = value_of(&x);
            out.fill(99);
            eq!(invoke!(rm_padic_digits(&raw const v, out.as_mut_ptr(), 5, &raw mut count)); 0);
            let mut expected = [99; 5];
            eq!(Ok(count); ricemath_padic::digits(&x, &mut expected));
            eq!(out; expected);
            eq!(count; if x.is_zero() { 0 } else { 3 });
        }
        let ds = [0, 2, 1];
        let marker = value_of(&Padic::zero(2, 0).unwrap());
        let mut value = marker;
        eq!(invoke!(rm_padic_from_digits(5, -1, ds.as_ptr(), ds.len(), &raw mut value)); 0);
        eq!(value; value_of(&ricemath_padic::from_digits(5, -1, &ds).unwrap()));
        eq!((value.val, value.unit, value.prec); (0, 7, 2));
        let x = ricemath_padic::from_rational(7, -2, 3, 5).unwrap();
        let v = value_of(&x);
        let (mut num, mut den) = (int128_from_i128(99), int128_from_i128(99));
        eq!(invoke!(rm_padic_to_rational(&raw const v, &raw mut num, &raw mut den)); 0);
        eq!((int128_of(&num), int128_of(&den)); (-2, 3));
        eq!(Ok((int128_of(&num), int128_of(&den))); ricemath_padic::to_rational(&x));
    }
    // Given polynomial examples, when C exports run, then roots agree with the core.
    #[test]
    fn hensel_examples() {
        let marker = value_of(&Padic::zero(2, 0).unwrap());
        let (mut value, mut out, mut count) = (marker, [99; 5], 99);
        let cs = [-2, 0, 1];
        eq!(invoke!(rm_padic_roots_mod_p(7, cs.as_ptr(), cs.len(), out.as_mut_ptr(), 5, &raw mut count)); 0);
        let mut expected = [99; 5];
        eq!(Ok(count); ricemath_padic::roots_mod_p(7, &cs, &mut expected));
        eq!(out; expected);
        eq!(out; [3, 4, 99, 99, 99]);
        eq!(invoke!(rm_padic_hensel_lift(7, cs.as_ptr(), cs.len(), 3, 2, &raw mut value)); 0);
        eq!(value; value_of(&ricemath_padic::hensel_lift(7, &cs, 3, 2).unwrap()));
        eq!((value.unit, value.prec); (10, 2));
        let mut values = [marker; 100];
        eq!(invoke!(rm_padic_simple_roots(7, cs.as_ptr(), cs.len(), 2, values.as_mut_ptr(), 100, &raw mut count)); 0);
        let mut core = [Padic::zero(2, 0).unwrap(); 100];
        eq!(Ok(count); ricemath_padic::simple_roots(7, &cs, 2, &mut core));
        eq!(values; core.map(|x| value_of(&x)));
        eq!((count, values[0].unit, values[1].unit); (2, 10, 39));
        assert!(values.iter().skip(count).all(|v| *v == marker));
    }
    // Given invalid arrays, when called, then status codes identify C arguments and writes stop.
    #[test]
    fn expansion_and_hensel_errors() {
        let x = value_of(&Padic::new(5, 0, 7, 3).unwrap());
        let (mut out, mut count) = ([99; 5], 99);
        eq!(invoke!(rm_padic_digits(&raw const x, out.as_mut_ptr(), 2, &raw mut count)); 513);
        let cs = [-2, 0, 1];
        eq!(invoke!(rm_padic_roots_mod_p(7, cs.as_ptr(), 3, out.as_mut_ptr(), 1, &raw mut count)); 1025);
        let long = [1; 34];
        for len in [0, 34] {
            eq!(invoke!(rm_padic_roots_mod_p(7, long.as_ptr(), len, out.as_mut_ptr(), 5, &raw mut count)); 513);
        }
        eq!(invoke!(rm_padic_roots_mod_p(7, ptr::null(), 0, out.as_mut_ptr(), 5, &raw mut count)); 515);
        eq!((out, count); ([99; 5], 99));
        let mut value = x;
        for (a0, code) in [(7, 1025), (2, 2)] {
            eq!(invoke!(rm_padic_hensel_lift(7, cs.as_ptr(), 3, a0, 2, &raw mut value)); code);
            eq!(value; x);
        }
        eq!(invoke!(rm_padic_from_digits(5, 0, [5].as_ptr(), 1, &raw mut value)); 769);
        eq!(value; x);
        let row = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .find(|s| s.starts_with("to_rational\t") && s.contains("NoValue"))
            .unwrap();
        let mut fields = row.split('\t');
        let p = fields.nth(2).unwrap().parse().unwrap();
        let mut args = fields.next().unwrap().split(':');
        let val = args.next().unwrap().parse().unwrap();
        let unit = args.next().unwrap().parse().unwrap();
        let prec = args.next().unwrap().parse().unwrap();
        let v = value_of(&Padic::new(p, val, unit, prec).unwrap());
        let marker = int128_from_i128(99);
        let (mut num, mut den) = (marker, marker);
        eq!(invoke!(rm_padic_to_rational(&raw const v, &raw mut num, &raw mut den)); 2);
        eq!((num, den); (marker, marker));
        let mut values = [x; 5];
        eq!(invoke!(rm_padic_simple_roots(7, cs.as_ptr(), 3, 2, values.as_mut_ptr(), 5, ptr::null_mut())); 1795);
        eq!(values; [x; 5]);
    }
    // Given dirty or null details, when array exports fail, then codes and untouched outputs agree.
    #[test]
    fn expansion_and_hensel_details() {
        let x = value_of(&Padic::new(5, 0, 7, 3).unwrap());
        let cs = [-2, 0, 1];
        for with_detail in [true, false] {
            let (mut value, mut out, mut count) = (x, [99; 5], 99);
            macro_rules! details {
                ($f:ident($($arg:expr),*); $code:expr, $field:expr, $reason:expr) => {{
                    let mut d = dirty_detail();
                    let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
                    // SAFETY: Each non-null pointer refers to distinct aligned local storage.
                    eq!(unsafe { $f($($arg),*, detail) }; $code);
                    if with_detail { check_detail(&d, $code, $field, $reason); }
                    else { eq!(d; dirty_detail()); }
                }};
            }
            details!(rm_padic_hensel_lift(7, cs.as_ptr(), 3, 7, 2, &raw mut value);
                1025, "a0", "must be below p");
            details!(rm_padic_digits(&raw const x, out.as_mut_ptr(), 2, &raw mut count);
                513, "out", "must hold all known digits");
            details!(rm_padic_simple_roots(7, cs.as_ptr(), 3, 2, &raw mut value, 1, ptr::null_mut());
                1795, "count", "the pointer is null");
            eq!((value, out, count); (x, [99; 5], 99));
        }
    }
    fn check_value(
        code: i32,
        out: &RmPadicValue,
        before: RmPadicValue,
        expected: Result<Padic, Error>,
    ) {
        match expected {
            Ok(value) => {
                eq!(code; 0);
                eq!(*out; value_of(&value));
            }
            Err(error) => {
                eq!(code; error_code(&error, &[]));
                eq!(*out; before);
            }
        }
    }
    fn check_failure(code: i32, expected: i32, out: RmPadicValue, marker: RmPadicValue) {
        eq!(code; expected);
        eq!(out; marker);
    }
    // Given valid C inputs, when each export runs, then it agrees with the core.
    #[test]
    fn convert_arith_logexp_roots_exports() {
        let a = Padic::new(5, -2, 153, 10).unwrap();
        let b = Padic::new(5, 3, 2, 4).unwrap();
        let (av, bv) = (value_of(&a), value_of(&b));
        let mut out = av;
        macro_rules! compare {
            ($f:ident($($arg:expr),*); $core:expr) => {{
                let expected = $core;
                let before = out;
                let code = invoke!($f($($arg),*, &raw mut out));
                check_value(code, &out, before, expected);
            }};
        }
        compare!(rm_padic_add(&raw const av, &raw const bv); arith::add(&a, &b));
        compare!(rm_padic_sub(&raw const av, &raw const bv); arith::sub(&a, &b));
        compare!(rm_padic_mul(&raw const av, &raw const bv); arith::mul(&a, &b));
        compare!(rm_padic_div(&raw const av, &raw const bv); arith::div(&a, &b));
        compare!(rm_padic_neg(&raw const av); Ok::<_, Error>(arith::neg(&a)));
        compare!(rm_padic_inverse(&raw const av); arith::inverse(&a));
        for e in [-3, 0, 2] {
            compare!(rm_padic_pow(&raw const av, e); arith::pow(&a, e));
        }
        for x in [a, Padic::new(5, 0, 4, 6).unwrap()] {
            let v = value_of(&x);
            compare!(rm_padic_sqrt(&raw const v); roots::sqrt(&x));
            let mut square = -1;
            eq!(invoke!(rm_padic_is_square(&raw const v, &raw mut square)); 0);
            eq!(square; i32::from(roots::is_square(&x).unwrap()));
        }
        let x = Padic::new(5, 0, 6, 8).unwrap();
        let v = value_of(&x);
        compare!(rm_padic_log(&raw const v); logexp::log(&x));
        let x = Padic::new(5, 1, 1, 8).unwrap();
        let v = value_of(&x);
        compare!(rm_padic_exp(&raw const v); logexp::exp(&x));
        let x = Padic::new(5, 0, 3, 6).unwrap();
        let v = value_of(&x);
        compare!(rm_padic_morita_gamma(&raw const v); gamma::morita_gamma(&x));
        compare!(rm_padic_teichmuller(5, 2, 6); roots::teichmuller(5, 2, 6));
        for (p, n, prec) in [(5, -250, 4), (2, i128::MIN, 10)] {
            let v = int128_from_i128(n);
            compare!(rm_padic_from_integer(p, &raw const v, prec); convert::from_integer(p, n, prec));
        }
        let [num, den] = [-2, 3].map(int128_from_i128);
        compare!(rm_padic_from_rational(7, &raw const num, &raw const den, 5); convert::from_rational(7, -2, 3, 5));
    }
    // Given bad inputs or null pointers, when called, then outputs remain untouched.
    #[test]
    fn new_exports_errors_and_nulls() {
        let a = value_of(&Padic::new(5, -2, 153, 10).unwrap());
        let c = value_of(&Padic::new(7, 0, 3, 4).unwrap());
        let z = value_of(&Padic::zero(5, 2).unwrap());
        let bad = RmPadicValue {
            p: 5,
            unit: 10,
            val: 0,
            prec: 4,
        };
        let negative = value_of(&Padic::new(5, -1, 1, 4).unwrap());
        let row = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .find(|line| line.starts_with("morita_gamma\t") && line.contains("InvalidInput:x"))
            .unwrap();
        let mut fields = row.split('\t');
        let p = fields.nth(2).unwrap().parse().unwrap();
        let mut args = fields.next().unwrap().split(':');
        let val = args.next().unwrap().parse().unwrap();
        let unit = args.next().unwrap().parse().unwrap();
        let prec = args.next().unwrap().parse().unwrap();
        let big = value_of(&Padic::new(p, val, unit, prec).unwrap());
        let [one, zero] = [1, 0].map(int128_from_i128);
        let mut out = a;
        macro_rules! fails {
            ($f:ident($($arg:expr),*); $code:expr) => {{
                check_failure(invoke!($f($($arg),*)), $code, out, a);
            }};
        }
        fails!(rm_padic_add(&raw const a, &raw const c, &raw mut out); 513);
        fails!(rm_padic_div(&raw const a, &raw const z, &raw mut out); 2);
        fails!(rm_padic_morita_gamma(&raw const negative, &raw mut out); 2);
        fails!(rm_padic_morita_gamma(&raw const big, &raw mut out); 257);
        fails!(rm_padic_teichmuller(5, 7, 3, &raw mut out); 513);
        fails!(rm_padic_from_rational(7, &raw const one, &raw const zero, 5, &raw mut out); 769);
        fails!(rm_padic_mul(&raw const a, &raw const bad, &raw mut out); 513);
        fails!(rm_padic_neg(&raw const bad, &raw mut out); 257);
        fails!(rm_padic_add(ptr::null(), &raw const c, &raw mut out); 259);
        fails!(rm_padic_add(&raw const a, ptr::null(), &raw mut out); 515);
        fails!(rm_padic_add(&raw const a, &raw const c, ptr::null_mut()); 771);
        fails!(rm_padic_from_rational(7, ptr::null(), &raw const one, 5, &raw mut out); 515);
        fails!(rm_padic_from_rational(7, &raw const one, ptr::null(), 5, &raw mut out); 771);
        fails!(rm_padic_from_rational(7, &raw const one, &raw const one, 5, ptr::null_mut()); 1283);
    }
    // Given dirty details, when arithmetic fails, then C codes retain core fields.
    #[test]
    fn arithmetic_export_details() {
        let a = value_of(&Padic::new(5, -2, 153, 10).unwrap());
        let c = value_of(&Padic::new(7, 0, 3, 4).unwrap());
        let z = value_of(&Padic::zero(5, 2).unwrap());
        let bad = RmPadicValue {
            p: 5,
            unit: 10,
            val: 0,
            prec: 4,
        };
        for with_detail in [true, false] {
            let mut out = a;
            macro_rules! details {
                ($f:ident, $b:ident, $code:expr, $field:expr, $reason:expr) => {{
                    let mut d = dirty_detail();
                    let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
                    // SAFETY: Non-null pointers refer to distinct, aligned local storage.
                    eq!(unsafe { $f(&raw const a, &raw const $b, &raw mut out, detail) }; $code);
                    eq!(out; a);
                    if with_detail { check_detail(&d, $code, $field, $reason); }
                    else { eq!(d; dirty_detail()); }
                }};
            }
            details!(rm_padic_add, c, 513, "b", "must have the same prime as a");
            details!(
                rm_padic_mul,
                bad,
                513,
                "unit",
                "must be below p^prec and not divisible by p"
            );
            details!(rm_padic_div, z, 2, "", "division by zero");
        }
    }
    #[test]
    fn constructors_and_errors() {
        let marker = value_of(&Padic::new(11, 0, 1, 1).unwrap());
        let mut out = marker;
        eq!(invoke!(rm_padic_new(5, -1, 417, 4, &raw mut out)); 0);
        eq!(out; value_of(&Padic::new(5, -1, 417, 4).unwrap()));
        eq!(padic_of(&out); Padic::new(5, -1, 417, 4));
        eq!(invoke!(rm_padic_zero(7, 3, &raw mut out)); 0);
        eq!(out; value_of(&Padic::zero(7, 3).unwrap()));
        for (p, unit, code) in [(4, 1, 257), (5, 10, 769)] {
            out = marker;
            eq!(invoke!(rm_padic_new(p, 0, unit, 4, &raw mut out)); code);
            eq!(out; marker);
        }
        eq!(invoke!(rm_padic_new(4, 0, 1, 1, &raw mut out)); 257);
        eq!(out; marker);
    }
    #[test]
    fn valuation_exports() {
        let (mut v, mut r, mut count) = (999, 999, 999);
        let [n, zero, two, den] = [-96, 0, 2, 27].map(int128_from_i128);
        eq!(invoke!(rm_padic_valuation(2, &raw const n, &raw mut v)); 0);
        eq!(Ok(v); ricemath_padic::valuation(2, -96));
        eq!(invoke!(rm_padic_rational_valuation(3, &raw const two, &raw const den, &raw mut r)); 0);
        eq!(Ok(r); ricemath_padic::rational_valuation(3, 2, 27));
        eq!(invoke!(rm_padic_factorial_valuation(2, 10, &raw mut count)); 0);
        eq!(Ok(count); ricemath_padic::factorial_valuation(2, 10));
        eq!(invoke!(rm_padic_binomial_valuation(2, 10, 3, &raw mut count)); 0);
        eq!(Ok(count); ricemath_padic::binomial_valuation(2, 10, 3));
        for (p, num, den) in [(2, 7, 8), (2, 1, 1_i128 << 126)] {
            let (num, den) = (int128_from_i128(num), int128_from_i128(den));
            let (mut a, mut b) = (zero, zero);
            eq!(invoke!(rm_padic_padic_abs(p, &raw const num, &raw const den, &raw mut a, &raw mut b)); 0);
            let (x, y) = ricemath_padic::padic_abs(p, int128_of(&num), int128_of(&den)).unwrap();
            eq!((a, b); (int128_from_u128(x), int128_from_u128(y)));
        }
    }
    #[test]
    fn invalid_and_null_inputs() {
        let (mut v, mut r) = (127, -3);
        let [zero, one] = [0, 1].map(int128_from_i128);
        let min = int128_from_i128(i128::MIN);
        eq!(invoke!(rm_padic_valuation(2, &raw const min, &raw mut v)); 0);
        eq!(v; 127);
        eq!(invoke!(rm_padic_valuation(2, &raw const zero, &raw mut v)); 2);
        eq!(v; 127);
        eq!(invoke!(rm_padic_rational_valuation(3, &raw const one, &raw const zero, &raw mut r)); 769);
        eq!(r; -3);
        eq!(invoke!(rm_padic_valuation(2, &raw const one, ptr::null_mut())); 771);
        eq!(invoke!(rm_padic_valuation(2, ptr::null(), &raw mut v)); 515);
        eq!(v; 127);
        eq!(invoke!(rm_padic_valuation(4, ptr::null(), ptr::null_mut())); 515);
    }
    #[test]
    fn integer_bits_and_status_text() {
        for n in [0, 1, -1, i128::MIN, i128::MAX] {
            eq!(int128_of(&int128_from_i128(n)); n);
        }
        eq!(int128_from_u128(u128::MAX); RmPadicInt128 { lo: u64::MAX, hi: u64::MAX });
        eq!(error_code(&Error::NoValue { reason: "r" }, &["p"]); 2);
        eq!(error_code( &Error::InvalidInput { name: "q", reason: "r" }, &["p"] ); 1);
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
            eq!(rm_padic_error_kind(code); code & 255);
            // SAFETY: The function returns a static NUL-terminated string.
            eq!(unsafe { CStr::from_ptr(rm_padic_error_kind_name(code)) }; text);
        }
        // SAFETY: The function returns a static NUL-terminated version string.
        eq!(unsafe { CStr::from_ptr(rm_padic_version()) }.to_str(); Ok(ricemath_padic::VERSION));
    }
    #[test]
    fn layouts() {
        eq!((size_of::<RmPadicValue>(), align_of::<RmPadicValue>()); (24, 8));
        eq!(( offset_of!(RmPadicValue, p), offset_of!(RmPadicValue, unit), offset_of!(RmPadicValue, val), offset_of!(RmPadicValue, prec) ); (0, 8, 16, 20));
        eq!((size_of::<RmPadicInt128>(), align_of::<RmPadicInt128>()); (16, 8));
        eq!((offset_of!(RmPadicInt128, lo), offset_of!(RmPadicInt128, hi)); (0, 8));
    }
    fn dirty_detail() -> RmPadicErrorDetail {
        RmPadicErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn check_detail(d: &RmPadicErrorDetail, code: i32, field: &str, reason: &str) {
        eq!((d.code, d.set, d.expected, d.found, d.index); (code, 0, 0, 0, 0));
        eq!((d.expected_value.to_bits(), d.found_value.to_bits()); (0, 0));
        for (buffer, text) in [(d.field.as_slice(), field), (d.reason.as_slice(), reason)] {
            let mut bytes = [0; 128];
            for (dest, source) in bytes.iter_mut().zip(buffer) {
                *dest = source.to_ne_bytes()[0];
            }
            eq!(core::str::from_utf8(&bytes[..text.len()]); Ok(text));
            assert!(bytes.iter().skip(text.len()).all(|b| *b == 0));
        }
    }
    // Given dirty caller storage, when an export fails, then details replace every field.
    fn detail_case(case: u32, with_detail: bool) -> RmPadicErrorDetail {
        let mut d = dirty_detail();
        let detail = if with_detail {
            &raw mut d
        } else {
            ptr::null_mut()
        };
        let marker = RmPadicValue {
            p: 11,
            val: 0,
            unit: 1,
            prec: 1,
        };
        let (mut out, mut v, mut r) = (marker, 99, 99);
        let [zero, one] = [0, 1].map(int128_from_i128);
        macro_rules! checked {
            ($f:ident($($arg:expr),*)) => {{
                // SAFETY: All non-null pointers refer to distinct aligned local storage.
                unsafe { $f($($arg),*, detail) }
            }};
        }
        let (code, expected, field, reason) = match case {
            0 => (
                checked!(rm_padic_new(4, 0, 1, 1, &raw mut out)),
                257,
                "p",
                "must be a prime",
            ),
            1 => (
                checked!(rm_padic_new(5, 0, 10, 4, &raw mut out)),
                769,
                "unit",
                "must be below p^prec and not divisible by p",
            ),
            2 => (
                checked!(rm_padic_rational_valuation(
                    3,
                    &raw const one,
                    &raw const zero,
                    &raw mut r
                )),
                769,
                "den",
                "must not be 0",
            ),
            3 => (
                checked!(rm_padic_valuation(2, &raw const zero, &raw mut v)),
                2,
                "",
                "the valuation of 0 is infinite",
            ),
            _ => (
                checked!(rm_padic_valuation(2, &raw const one, ptr::null_mut())),
                771,
                "out",
                "the pointer is null",
            ),
        };
        eq!(code; expected);
        eq!((out, v, r); (marker, 99, 99));
        if with_detail {
            check_detail(&d, expected, field, reason);
        } else {
            eq!(d; dirty_detail());
        }
        d
    }
    #[test]
    fn error_detail_layout() {
        eq!(size_of::<RmPadicErrorDetail>(); 208);
        eq!((offset_of!(RmPadicErrorDetail, code), offset_of!(RmPadicErrorDetail, set),
            offset_of!(RmPadicErrorDetail, expected), offset_of!(RmPadicErrorDetail, found),
            offset_of!(RmPadicErrorDetail, index), offset_of!(RmPadicErrorDetail, expected_value),
            offset_of!(RmPadicErrorDetail, found_value), offset_of!(RmPadicErrorDetail, field),
            offset_of!(RmPadicErrorDetail, reason)); (0, 4, 8, 16, 24, 32, 40, 48, 80));
        eq!([RM_PADIC_DETAIL_EXPECTED, RM_PADIC_DETAIL_FOUND, RM_PADIC_DETAIL_INDEX,
            RM_PADIC_DETAIL_EXPECTED_VALUE, RM_PADIC_DETAIL_FOUND_VALUE]; [1, 2, 4, 8, 16]);
    }
    #[test]
    fn error_details_and_success_reset() {
        for case in 0..5 {
            detail_case(case, true);
            detail_case(case, false);
        }
        let mut d = detail_case(0, true);
        let mut out = 99;
        // SAFETY: Distinct, aligned output and detail storage are valid for writes.
        eq!(unsafe { rm_padic_factorial_valuation(2, 10, &raw mut out, &raw mut d) }; 0);
        eq!(out; 8);
        check_detail(&d, 0, "", "");
    }
    #[test]
    fn core_fault_fields_and_utf8() {
        check_detail(
            &fault_of(&Error::NoValue { reason: "r" }, &[]).detail(),
            2,
            "",
            "r",
        );
        for (name, inputs, code) in [
            ("den", &["p", "num", "den", "out"][..], 769),
            ("q", &["p"][..], 1),
        ] {
            check_detail(
                &fault_of(&Error::InvalidInput { name, reason: "r" }, inputs).detail(),
                code,
                name,
                "r",
            );
        }
        for text in [
            "1234567890123456789012345678901",
            "12345678901234567890123456789012",
            "1234567890123456789012345678901234567890",
            "123456789012345678901234567890é",
        ] {
            let length = if text.ends_with('é') { 30 } else { 31 };
            let fault = Fault {
                code: 1,
                field: text,
                reason: text,
            };
            check_detail(&fault.detail(), 1, &text[..length], text);
        }
    }
    #[test]
    fn reason_capacity_and_multibyte_text() {
        const LONG: &str = concat!(
            "0123456789012345678901234567890123456789012345678901234567890123456789",
            "0123456789012345678901234567890123456789012345678901234567890123456789",
        );
        const EDGE: &str = concat!(
            "012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789",
            "012345é",
        );
        for length in [0, 1, 127, 128, 140] {
            let reason = &LONG[..length];
            check_detail(
                &Fault {
                    code: 2,
                    field: "é",
                    reason,
                }
                .detail(),
                2,
                "é",
                &reason[..length.min(127)],
            );
        }
        eq!(EDGE.len(); 128);
        check_detail(
            &Fault {
                code: 2,
                field: "",
                reason: EDGE,
            }
            .detail(),
            2,
            "",
            &EDGE[..126],
        );
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail_and_independent_threads() {
        let mut d = dirty_detail();
        let result = call::<()>(&[], &[], || panic!("test panic"));
        eq!(finish(result, &raw mut d); 4);
        check_detail(&d, 4, "", "the library had an internal error");
        let handles = [0, 1, 2, 3].map(|case| std::thread::spawn(move || detail_case(case, true)));
        for handle in handles {
            handle.join().unwrap();
        }
    }
}

/// Newton polygon vertex, in increasing degree order.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmPadicVertex {
    /// Polynomial degree.
    pub degree: u32,
    /// Coefficient valuation.
    pub valuation: u32,
}
/// Rational root valuation and its multiplicity.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmPadicRootValuation {
    /// Signed numerator.
    pub numerator: i64,
    /// Positive denominator.
    pub denominator: u64,
    /// Number of roots, counted with multiplicity.
    pub multiplicity: u32,
}
#[rustfmt::skip]
macro_rules! padic_mahler {
    ($doc:literal, $name:ident, $function:ident, $input:literal) => {
        #[doc=$doc]
        /// # Safety
        /// Non-null pointers must be aligned and valid for their lengths; outputs and detail must not overlap inputs or each other.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(values: *const RmPadicValue, len: usize, out: *mut RmPadicValue,
            out_len: usize, count: *mut usize, detail: *mut RmPadicErrorDetail) -> i32 { let inputs = &[$input,"len","out","out_len","count"];
            finish(call_fault(inputs, &[values.is_null(),false,out.is_null(),false,count.is_null()], || {
                if len > 64 { return Err(fault_of(&Error::InvalidInput { name: $input, reason: "must hold 1 to 64 values" },inputs)); }
                let input = read_array!(values, len); let mut xs = [Padic::zero(2,0).map_err(|e| fault_of(&e,inputs))?;64];
                for (dest,v) in xs.iter_mut().zip(input) { *dest = padic_of(v).map_err(|e| { let mut fault = fault_of(&e,&[]); fault.code = 257; fault })?; }
                let mut buffer = xs; let n = expansion::$function(xs.split_at(len).0,buffer.split_at_mut(out_len.min(64)).0).map_err(|e| fault_of(&e,inputs))?;
                copy_results!(buffer,n,out,count,value_of); Ok(())
            }),detail) } };
}
#[rustfmt::skip]
padic_mahler!("Compute Mahler coefficients of at most 64 values.", rm_padic_mahler_coefficients, mahler_coefficients, "values");
#[rustfmt::skip]
padic_mahler!("Compute Mahler values of at most 64 coefficients.", rm_padic_mahler_values, mahler_values, "coeffs");
#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Lift a root satisfying the general Hensel condition.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes. Coefficients have `coeffs_len` entries; outputs and optional detail must not overlap."]
pub unsafe extern "C" fn rm_padic_hensel_lift_general(p: u64, coeffs: *const i64, coeffs_len: usize,
    a0: u64, k: u32, prec: u32, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { run!(detail; [p,coeffs,coeffs_len,a0,k,prec,out];
        [false,coeffs.is_null(),false,false,false,false,out.is_null()]; { let coeffs = read_array!(coeffs,coeffs_len);
        write!(out,value_of(&hensel::hensel_lift_general(p,coeffs,a0,k,prec)?));
    }) }
#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Return `newton_polygon` in field order.\n# Safety\nAll non-null pointers must be aligned and valid for the stated lengths. Outputs and optional detail storage must not overlap any input or each other."]
pub unsafe extern "C" fn rm_padic_newton_polygon(p: u64, coeffs: *const i64, coeffs_len: usize,
    out: *mut RmPadicVertex, out_len: usize, count: *mut usize, detail: *mut RmPadicErrorDetail) -> i32 {
    run!(detail; [p,coeffs,coeffs_len,out,out_len,count]; [false,coeffs.is_null(),false,out.is_null(),false,count.is_null()]; {
        let coeffs = read_array!(coeffs,coeffs_len); let mut buffer = [(0,0);33]; let n = hensel::newton_polygon(p,coeffs,buffer.split_at_mut(out_len.min(33)).0)?;
        copy_results!(buffer,n,out,count,|v: &(u32,u32)| RmPadicVertex { degree: v.0, valuation: v.1 });
    }) }
#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Return `root_valuations` in field order.\n# Safety\nAll non-null pointers must be aligned and valid for the stated lengths. Outputs and optional detail storage must not overlap any input or each other."]
pub unsafe extern "C" fn rm_padic_root_valuations(p: u64, coeffs: *const i64, coeffs_len: usize,
    out: *mut RmPadicRootValuation, out_len: usize, count: *mut usize, detail: *mut RmPadicErrorDetail) -> i32 {
    run!(detail; [p,coeffs,coeffs_len,out,out_len,count]; [false,coeffs.is_null(),false,out.is_null(),false,count.is_null()]; {
        let coeffs = read_array!(coeffs,coeffs_len); let mut buffer = [(0,0,0);33]; let n = hensel::root_valuations(p,coeffs,buffer.split_at_mut(out_len.min(33)).0)?;
        copy_results!(buffer,n,out,count,|v: &(i64,u64,u32)| RmPadicRootValuation { numerator: v.0, denominator: v.1, multiplicity: v.2 });
    }) }
#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Return `roots_in_zp` in field order.\n# Safety\nAll non-null pointers must be aligned and valid for the stated lengths. Outputs and optional detail storage must not overlap any input or each other."]
pub unsafe extern "C" fn rm_padic_roots_in_zp(p: u64, coeffs: *const i64, coeffs_len: usize,
    prec: u32, out: *mut RmPadicValue, out_len: usize, count: *mut usize, detail: *mut RmPadicErrorDetail) -> i32 {
    run!(detail; [p,coeffs,coeffs_len,prec,out,out_len,count]; [false,coeffs.is_null(),false,false,out.is_null(),false,count.is_null()]; {
        let coeffs = read_array!(coeffs,coeffs_len); let mut buffer = [Padic::zero(2,0)?;33]; let n = hensel::roots_in_zp(p,coeffs,prec,buffer.split_at_mut(out_len.min(33)).0)?;
        copy_results!(buffer,n,out,count,value_of);
    }) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `factorial_unit` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_factorial_unit(p: u64, n: u64, prec: u32, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { run!(detail; [p,n,prec,out]; [false,false,false,out.is_null()]; { write!(out,value_of(&gamma::factorial_unit(p,n,prec)?)); }) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `factorial_padic` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_factorial_padic(p: u64, n: u64, prec: u32, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { run!(detail; [p,n,prec,out]; [false,false,false,out.is_null()]; { write!(out,value_of(&gamma::factorial_padic(p,n,prec)?)); }) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `binomial_padic` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_binomial_padic(p: u64, n: u64, k: u64, prec: u32, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { run!(detail; [p,n,k,prec,out]; [false,false,false,false,out.is_null()]; { write!(out,value_of(&gamma::binomial_padic(p,n,k,prec)?)); }) }

#[rustfmt::skip]
padic_unary!("Return the principal unit.", rm_padic_principal_unit, |x| logexp::principal_unit(x));

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `unit_power` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_unit_power(x: *const RmPadicValue, a: *const RmPadicValue, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["x","a","out"], &[x.is_null(),a.is_null(),out.is_null()], || {
    let x=read_value!(x,1); let a=read_value!(a,2); let r=logexp::unit_power(&x,&a).map_err(|e| fault_of(&e,&["x","a","out"]))?;
    write!(out,value_of(&r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `principal_root` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_principal_root(x: *const RmPadicValue, n: u64, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["x","n","out"], &[x.is_null(),false,out.is_null()], || {
    let x=read_value!(x,1); let r=logexp::principal_root(&x,n).map_err(|e| fault_of(&e,&["x","n","out"]))?;
    write!(out,value_of(&r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `nth_root_count` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_nth_root_count(p: u64, n: u64, out: *mut u64, detail: *mut RmPadicErrorDetail) -> i32 { run!(detail; [p,n,out]; [false,false,out.is_null()]; { write!(out,logexp::nth_root_count(p,n)?); }) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `is_nth_power` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_is_nth_power(x: *const RmPadicValue, n: u64, out: *mut i32, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["x","n","out"], &[x.is_null(),false,out.is_null()], || {
    let x=read_value!(x,1); let r=logexp::is_nth_power(&x,n).map_err(|e| fault_of(&e,&["x","n","out"]))?;
    write!(out,i32::from(r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `nth_root` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_nth_root(x: *const RmPadicValue, n: u64, out: *mut RmPadicValue, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["x","n","out"], &[x.is_null(),false,out.is_null()], || {
    let x=read_value!(x,1); let r=logexp::nth_root(&x,n).map_err(|e| fault_of(&e,&["x","n","out"]))?;
    write!(out,value_of(&r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `hilbert_symbol` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_hilbert_symbol(a: *const RmPadicValue, b: *const RmPadicValue, out: *mut i32, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["a","b","out"], &[a.is_null(),b.is_null(),out.is_null()], || {
    let a=read_value!(a,1); let b=read_value!(b,2); let r=roots::hilbert_symbol(&a,&b).map_err(|e| fault_of(&e,&["a","b","out"]))?;
    write!(out,i32::from(r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `square_class` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_square_class(x: *const RmPadicValue, out: *mut RmPadicInt128, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["x","out"], &[x.is_null(),out.is_null()], || {
    let x=read_value!(x,1); let r=roots::square_class(&x).map_err(|e| fault_of(&e,&["x","out"]))?;
    write!(out,int128_from_i128(r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `form_discriminant` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_form_discriminant(diag: *const RmPadicValue, diag_len: usize, out: *mut RmPadicInt128, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["diag","diag_len","out"], &[diag.is_null(),false,out.is_null()], || {
    let inputs=&["diag","diag_len","out"];
    if diag_len > 8 { return Err(fault_of(&Error::InvalidInput { name: "diag", reason: "must contain 1 to 8 entries" },inputs)); }
    let input=read_array!(diag,diag_len); let mut xs=[Padic::zero(2,0).map_err(|e| fault_of(&e,inputs))?;8];
    for (dest,v) in xs.iter_mut().zip(input) { *dest=padic_of(v).map_err(|e| { let mut fault=fault_of(&e,&[]); fault.code=257; fault })?; }
    let r=roots::form_discriminant(xs.split_at(diag_len).0).map_err(|e| fault_of(&e,inputs))?;
    write!(out,int128_from_i128(r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `hasse_invariant` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_hasse_invariant(diag: *const RmPadicValue, diag_len: usize, out: *mut i32, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["diag","diag_len","out"], &[diag.is_null(),false,out.is_null()], || {
    let inputs=&["diag","diag_len","out"];
    if diag_len > 8 { return Err(fault_of(&Error::InvalidInput { name: "diag", reason: "must contain 1 to 8 entries" },inputs)); }
    let input=read_array!(diag,diag_len); let mut xs=[Padic::zero(2,0).map_err(|e| fault_of(&e,inputs))?;8];
    for (dest,v) in xs.iter_mut().zip(input) { *dest=padic_of(v).map_err(|e| { let mut fault=fault_of(&e,&[]); fault.code=257; fault })?; }
    let r=roots::hasse_invariant(xs.split_at(diag_len).0).map_err(|e| fault_of(&e,inputs))?;
    write!(out,i32::from(r)); Ok(()) }),detail) }

#[rustfmt::skip] #[unsafe(no_mangle)]
#[doc = "Compute `is_isotropic` with the core.\n# Safety\nAll non-null pointers must be aligned and valid for typed reads or writes; outputs and optional detail must not overlap inputs or each other."]
pub unsafe extern "C" fn rm_padic_is_isotropic(diag: *const RmPadicValue, diag_len: usize, out: *mut i32, detail: *mut RmPadicErrorDetail) -> i32 { finish(call_fault(&["diag","diag_len","out"], &[diag.is_null(),false,out.is_null()], || {
    let inputs=&["diag","diag_len","out"];
    if diag_len > 8 { return Err(fault_of(&Error::InvalidInput { name: "diag", reason: "must contain 1 to 8 entries" },inputs)); }
    let input=read_array!(diag,diag_len); let mut xs=[Padic::zero(2,0).map_err(|e| fault_of(&e,inputs))?;8];
    for (dest,v) in xs.iter_mut().zip(input) { *dest=padic_of(v).map_err(|e| { let mut fault=fault_of(&e,&[]); fault.code=257; fault })?; }
    let r=roots::is_isotropic(xs.split_at(diag_len).0).map_err(|e| fault_of(&e,inputs))?;
    write!(out,i32::from(r)); Ok(()) }),detail) }
