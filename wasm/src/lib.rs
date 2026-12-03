//! Plain numbered C ABI for the WebAssembly module; see docs/wasm.md.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_padic::{Error, Padic, arith, convert, expansion, hensel};
use ricemath_padic_capi as c;
/// Function numbers are stable indices, including calls reserved for part 2.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 48] = [
    c"add", c"sub", c"mul", c"div", c"neg", c"inverse",
    c"log", c"exp", c"morita_gamma", c"sqrt", c"pow", c"is_square",
    c"teichmuller", c"from_integer", c"from_rational", c"new", c"zero", c"valuation",
    c"rational_valuation", c"factorial_valuation", c"binomial_valuation", c"padic_abs", c"digits", c"from_digits",
    c"to_rational", c"roots_mod_p", c"hensel_lift", c"simple_roots", c"mahler_coefficients", c"mahler_values",
    c"hensel_lift_general", c"newton_polygon", c"root_valuations", c"roots_in_zp", c"factorial_unit", c"factorial_padic",
    c"binomial_padic", c"principal_unit", c"unit_power", c"principal_root", c"nth_root_count", c"is_nth_power",
    c"nth_root", c"hilbert_symbol", c"square_class", c"form_discriminant", c"hasse_invariant", c"is_isotropic",
];
/// Malformed ABI input or a core error with C-compatible detail.
#[derive(Debug)]
pub enum Fault {
    /// Invalid framing, count, scalar, or unimplemented function number.
    BadCall(&'static str),
    /// Original C fault, including field, reason, and argument position.
    Core(c::Fault),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(c::fault_of(&e, &[]))
    }
}
const LIMIT: usize = 16_777_216;
fn bad() -> Fault {
    Fault::BadCall("invalid argument list")
}
struct Input<'a>(&'a [f64]);
#[rustfmt::skip]
impl Input<'_> {
    fn slot(&mut self) -> Result<f64, Fault> { let (v, rest) = self.0.split_first().ok_or_else(bad)?; self.0 = rest; Ok(*v) }
    fn u64(&mut self) -> Result<u64, Fault> { Ok(self.slot()?.to_bits()) }
    fn i64(&mut self) -> Result<i64, Fault> { Ok(i64::from_ne_bytes(self.u64()?.to_ne_bytes())) }
    fn small<T: core::str::FromStr>(&mut self) -> Result<T, Fault> { self.slot()?.to_string().parse().map_err(|_| bad()) }
    fn integer(&mut self) -> Result<i128, Fault> { Ok(c::int128_of(&c::RmPadicInt128 { lo: self.u64()?, hi: self.u64()? })) }
    fn value(&mut self, position: i32) -> Result<Padic, Fault> {
        { let p = self.u64()?; let unit = self.u64()?; Padic::new(p, self.small()?, unit, self.small()?) }.map_err(|e| {
            // Constructor errors retain their field; position belongs to the enclosing record.
            Fault::Core(record_fault(e, position))
        })
    }
    fn end(&self) -> Result<(), Fault> { if self.0.is_empty() { Ok(()) } else { Err(bad()) } }
}
fn record_fault(e: Error, position: i32) -> c::Fault {
    let name = match &e {
        Error::InvalidInput { name, .. } => *name,
        _ => "",
    };
    let mut inputs = [""; 8];
    if let Ok(index) = usize::try_from(position - 1) {
        if let Some(slot) = inputs.get_mut(index) {
            *slot = name;
        }
    }
    c::fault_of(&e, &inputs)
}
fn value(out: &mut Vec<f64>, x: Padic) {
    out.extend([
        f64::from_bits(x.prime()),
        f64::from_bits(x.unit()),
        f64::from(x.valuation()),
        f64::from(x.precision()),
    ]);
}
fn integer(out: &mut Vec<f64>, n: i128) {
    let v = c::int128_from_i128(n);
    out.extend([f64::from_bits(v.lo), f64::from_bits(v.hi)]);
}
fn core<T>(r: Result<T, Error>, inputs: &[&str]) -> Result<T, Fault> {
    r.map_err(|e| Fault::Core(c::fault_of(&e, inputs)))
}
/// Dispatch a call and replace `out`; any failure leaves it empty.
/// # Errors
/// Returns `BadCall` for invalid framing or a reserved number, or the core fault.
#[rustfmt::skip]
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT { return Err(bad()); }
    let valid = match function {
        0..=3 => args.len()==8, 4|5|13|22|24 => args.len()==4, 10 => args.len()==5,
        14 => args.len()==6, 23|27|33 => args.len()>=2,
        25|31|32 => !args.is_empty(), 26 => args.len()>=3, 
        30 => args.len()>=4, 28|29 => args.len()%4==0, _ => false,
    };
    if !valid { return Err(bad()); }
    let mut staged = Vec::new();
    dispatch(function, &mut Input(args), &mut staged)?;
    *out = staged;
    Ok(())
}
#[rustfmt::skip]
fn dispatch(f: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match f {
        0..=5 | 10 => {
            let x = a.value(1)?;
            let r = match f {
                0..=3 => { let y = a.value(2)?; a.end()?; core(match f { 0 => arith::add(&x,&y), 1 => arith::sub(&x,&y), 2 => arith::mul(&x,&y), _ => arith::div(&x,&y) }, &["a","b"])? },
                4 => { a.end()?; arith::neg(&x) },
                5 => { a.end()?; core(arith::inverse(&x), &["x"])? },
                _ => { let e = a.i64()?; a.end()?; core(arith::pow(&x,e), &["x","e"])? },
            }; value(out,r);
        }
        13 | 14 => {
            let p = a.u64()?; let n = a.integer()?;
            let d = if f == 14 { a.integer()? } else { 1 }; let prec = a.small()?; a.end()?;
            value(out, if f == 13 { core(convert::from_integer(p,n,prec), &["p","n","prec"])? } else { core(convert::from_rational(p,n,d,prec), &["p","num","den","prec"])? });
        }
        22 | 24 => {
            let x = a.value(1)?; a.end()?;
            if f == 22 { let mut buf = [0;62]; let n = core(expansion::digits(&x,&mut buf), &["x","out"])?; out.extend(buf.iter().take(n).map(|v| f64::from_bits(*v))); }
            else { let (n,d) = core(expansion::to_rational(&x), &["x","out_num","out_den"])?; integer(out,n); integer(out,d); }
        }
        23 => { let p = a.u64()?; let v = a.small()?; let digits: Vec<_> = a.0.iter().map(|v| v.to_bits()).collect(); value(out,core(expansion::from_digits(p,v,&digits), &["p","val","digits"])?); }
        28 | 29 => {
            if a.0.len() % 4 != 0 { return Err(bad()); }
            let mut xs = Vec::new(); while !a.0.is_empty() { xs.push(a.value(1)?); }
            let mut buf = xs.clone(); let n = core(if f == 28 { expansion::mahler_coefficients(&xs,&mut buf) } else { expansion::mahler_values(&xs,&mut buf) }, &[if f == 28 { "values" } else { "coeffs" },"out"])?;
            for x in buf.into_iter().take(n) { value(out,x); }
        }
        25..=27 | 30..=33 => polynomial(f,a,out)?,
        _ => return Err(Fault::BadCall("unknown or reserved function number")),
    }
    Ok(())
}
#[rustfmt::skip]
fn polynomial(f: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let p = a.u64()?;
    let a0 = if f == 26 || f == 30 { a.u64()? } else { 0 };
    let k = if f == 30 { a.small()? } else { 0 };
    let prec = if matches!(f,26|27|30|33) { a.small()? } else { 0 };
    let cs: Vec<_> = a.0.iter().map(|v| i64::from_ne_bytes(v.to_bits().to_ne_bytes())).collect();
    let inputs: &[&str] = match f { 26 => &["p","coeffs","coeffs_len","a0","prec","out"], 30 => &["p","coeffs","coeffs_len","a0","k","prec","out"], _ => &["p","coeffs","coeffs_len","prec","out"] };
    match f {
        26 | 30 => value(out,core(if f == 26 { hensel::hensel_lift(p,&cs,a0,prec) } else { hensel::hensel_lift_general(p,&cs,a0,k,prec) },inputs)?),
        25 => { let mut buf = [0;32]; let n = core(hensel::roots_mod_p(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?; out.extend(buf.iter().take(n).map(|v| f64::from_bits(*v))); },
        27 | 33 => { let mut buf = [Padic::zero(2,0)?;32];
            let n = core(if f == 27 { hensel::simple_roots(p,&cs,prec,&mut buf) }
                else { hensel::roots_in_zp(p,&cs,prec,&mut buf) }, inputs)?;
            for x in buf.into_iter().take(n) { value(out,x); } },
        31 => { let mut buf = [(0,0);33]; let n = core(hensel::newton_polygon(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?; for (x,y) in buf.into_iter().take(n) { out.extend([f64::from(x),f64::from(y)]); } },
        _ => { let mut buf = [(0,0,0);33];
            let n = core(hensel::root_valuations(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?;
            for (n,d,m) in buf.into_iter().take(n) {
                out.extend([f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())),f64::from_bits(d),f64::from(m)]); } },
    }
    Ok(())
}
/// Invalid ABI call status.
pub const RM_PADIC_WASM_BAD_CALL: i32 = 100;
struct State {
    rejected: bool,
    args: Vec<f64>,
    out: Vec<f64>,
    detail: c::RmPadicErrorDetail,
}
fn empty_detail() -> c::RmPadicErrorDetail {
    c::fault_of(&Error::NoValue { reason: "" }, &[]).detail()
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { rejected: false, args: Vec::new(), out: Vec::new(), detail: c::RmPadicErrorDetail { code: 0, ..empty_detail() } }); }
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr() & 0xffff_ffff).unwrap_or(0)
}
#[rustfmt::skip]
fn run(s: &mut State, f: u32) -> i32 {
    if s.rejected { s.out.clear(); s.detail = c::RmPadicErrorDetail { code: 100,
        ..c::fault_of(&Error::NoValue { reason: "argument list exceeds limit" }, &[]).detail() }; return 100; }
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call(f,&s.args,&mut s.out)));
    s.detail = match result {
        Ok(Ok(())) => c::RmPadicErrorDetail { code: 0, ..empty_detail() },
        Ok(Err(Fault::Core(e))) => e.detail(),
        Ok(Err(Fault::BadCall(reason))) => c::RmPadicErrorDetail { code: 100,
            ..c::fault_of(&Error::NoValue { reason }, &[]).detail() },
        Err(_) => c::RmPadicErrorDetail { code: c::RM_PADIC_PANIC, ..empty_detail() } };
    if s.detail.code != 0 { s.out.clear(); }
    s.detail.code
}
/// Resize and zero the argument list; return its address, or zero above the limit.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.out.clear();
        s.rejected = count > 16_777_216;
        if s.rejected {
            return 0;
        }
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
        address(s.args.as_ptr())
    })
}
/// Dispatch the current argument list and return its status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_call(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| run(s, function))
}
macro_rules! getter {
    ($name:ident, $doc:literal, $body:expr) => {
        #[doc=$doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> u32 {
            STATE.with_borrow($body)
        }
    };
}
getter!(
    rm_padic_wasm_result_ptr,
    "Result address, valid until the next mutation.",
    |s| address(s.out.as_ptr())
);
getter!(rm_padic_wasm_result_len, "Number of result slots.", |s| {
    u32::try_from(s.out.len()).unwrap_or(0)
});
getter!(
    rm_padic_wasm_error_ptr,
    "Address of the current C error detail struct.",
    |s| address(&raw const s.detail)
);
/// Number of stable function names, including reserved calls.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_function_count() -> u32 {
    48
}
/// Static NUL-terminated function name, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_function_name(function: u32) -> u32 {
    FUNCTION_NAMES
        .get(usize::try_from(function).unwrap_or(usize::MAX))
        .map_or(0, |s| address(s.as_ptr()))
}
/// Static status kind name; 100 is `bad_call`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_status_name(status: i32) -> u32 {
    if status == 100 {
        address(c"bad_call".as_ptr())
    } else {
        address(c::rm_padic_error_kind_name(status))
    }
}
/// Static NUL-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_padic_wasm_version() -> u32 {
    address(c::rm_padic_version())
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }
    fn check(f: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![1.0]; call(f,args,&mut out).unwrap(); assert_eq!(bits(&out),bits(expected));
    }
    // Given valid calls, when dispatched, then every result slot equals the direct core bits.
    #[test]
    fn arithmetic_and_conversion() {
        let x = convert::from_integer(7,10,4).unwrap(); let y = convert::from_integer(7,3,4).unwrap();
        let mut a=Vec::new(); value(&mut a,x); let mut b=a.clone(); value(&mut b,y);
        for (f,r) in [(0,arith::add(&x,&y)),(1,arith::sub(&x,&y)),(2,arith::mul(&x,&y)),
            (3,arith::div(&x,&y)),(4,Ok(arith::neg(&x))),(5,arith::inverse(&x)),(10,arith::pow(&x,-3))] {
            let mut args=if f<4 { b.clone() } else { a.clone() };
            if f==10 { args.push(f64::from_bits(u64::from_ne_bytes((-3_i64).to_ne_bytes()))); }
            let mut out=Vec::new(); value(&mut out,r.unwrap()); check(f,&args,&out);
        }
        for f in [13,14] {
            let mut args=vec![f64::from_bits(7)]; integer(&mut args,i128::MIN+1);
            if f==14 { integer(&mut args,3); } args.push(4.0);
            let r=if f==13 { convert::from_integer(7,i128::MIN+1,4) }
                else { convert::from_rational(7,i128::MIN+1,3,4) };
            let mut out=Vec::new(); value(&mut out,r.unwrap()); check(f,&args,&out);
        }
    }
    #[test]
    fn expansion_calls() {
        let x=convert::from_integer(7,10,4).unwrap(); let mut args=Vec::new(); value(&mut args,x);
        let mut ds=[0;62]; let n=expansion::digits(&x,&mut ds).unwrap();
        let expected: Vec<_>=ds.iter().take(n).map(|d| f64::from_bits(*d)).collect(); check(22,&args,&expected);
        let mut input=vec![f64::from_bits(7),0.0]; input.extend(&expected); check(23,&input,&args);
        let (n,d)=expansion::to_rational(&x).unwrap(); let mut out=Vec::new(); integer(&mut out,n); integer(&mut out,d); check(24,&args,&out);
        let xs=[x,arith::neg(&x)]; let mut input=Vec::new(); for v in xs { value(&mut input,v); }
        for f in [28,29] { let mut ys=xs;
            let n=if f==28 { expansion::mahler_coefficients(&xs,&mut ys) }
                else { expansion::mahler_values(&xs,&mut ys) }.unwrap();
            let mut expected=Vec::new(); for v in ys.into_iter().take(n) { value(&mut expected,v); } check(f,&input,&expected);
        }
    }
    #[test]
    fn polynomial_calls() {
        let cs=[-2_i64,0,1];
        for f in [25,26,27,30,31,32,33] {
            let mut args=vec![f64::from_bits(7)]; if f==26 || f==30 { args.push(f64::from_bits(3)); }
            if f==30 { args.push(1.0); }
            if matches!(f,26|27|30|33) { args.push(4.0); }
            args.extend(cs.map(|n| f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())))); let mut expected=Vec::new();
            match f {
                25 => { let mut buf=[0;32]; let n=hensel::roots_mod_p(7,&cs,&mut buf).unwrap(); expected.extend(buf.iter().take(n).map(|n| f64::from_bits(*n))); },
                26 | 30 => value(&mut expected,if f==26 { hensel::hensel_lift(7,&cs,3,4) } else { hensel::hensel_lift_general(7,&cs,3,1,4) }.unwrap()),
                27 | 33 => { let mut buf=[Padic::zero(2,0).unwrap();32];
                    let n=if f==27 { hensel::simple_roots(7,&cs,4,&mut buf) } else { hensel::roots_in_zp(7,&cs,4,&mut buf) }.unwrap();
                    for v in buf.into_iter().take(n) { value(&mut expected,v); } },
                31 => { let mut buf=[(0,0);33]; let n=hensel::newton_polygon(7,&cs,&mut buf).unwrap();
                    for (x,y) in buf.into_iter().take(n) { expected.extend([f64::from(x),f64::from(y)]); } },
                _ => { let mut buf=[(0,0,0);33]; let n=hensel::root_valuations(7,&cs,&mut buf).unwrap();
                    for (n,d,m) in buf.into_iter().take(n) { expected.extend([f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())),f64::from_bits(d),f64::from(m)]); } },
            } check(f,&args,&expected);
        }
    }
    // Given malformed lists or core errors, when run, then status/detail agree and results are empty.
    #[test]
    fn framing_and_details() {
        let mut s=State { rejected:false, args:vec![],out:vec![1.0],detail:empty_detail() };
        for f in 0..49 { assert_eq!(run(&mut s,f),if f==28 || f==29 { 257 } else { 100 }); assert_eq!(s.out.len(),0); }
        for (f,args,inputs,err) in [
            (13,vec![f64::from_bits(4),0.0,0.0,4.0],vec!["p","n","prec"],convert::from_integer(4,0,4).unwrap_err()),
            (23,vec![f64::from_bits(4),0.0],vec!["p","val","digits"],expansion::from_digits(4,0,&[]).unwrap_err()),
            (25,vec![f64::from_bits(4)],vec!["p","coeffs","coeffs_len","out"],hensel::roots_mod_p(4,&[],&mut []).unwrap_err()),
        ] { s.args=args; let d=c::fault_of(&err,&inputs).detail(); assert_eq!(run(&mut s,f),d.code); assert_eq!(s.detail.field,d.field); assert_eq!(s.out.len(),0); }
        let x=Padic::zero(7,4).unwrap(); s.args.clear(); value(&mut s.args,x);
        assert_eq!(run(&mut s,5),c::error_code(&arith::inverse(&x).unwrap_err(),&["x"]));
        assert_eq!(s.detail.field,c::fault_of(&arith::inverse(&x).unwrap_err(),&["x"]).detail().field);
        s.args=vec![f64::from_bits(7),0.0,0.0,f64::NAN]; assert_eq!(run(&mut s,13),100);
        let mut out=vec![1.0]; assert!(call(0,&vec![0.0;LIMIT+1],&mut out).is_err()); assert_eq!(out.len(),0);
        assert_eq!(rm_padic_wasm_args(16_777_217),0);
        assert_eq!(rm_padic_wasm_call(28),100);
        rm_padic_wasm_args(0);
    }
    #[test]
    fn wrong_fixed_counts() {
        for f in [0,4,10,13,14,22,24] {
            for n in 0..10 { let args=vec![0.0;n];
                let required=match f { 0=>8, 10=>5, 14=>6, _=>4 };
                if n!=required { let mut out=vec![1.0]; assert!(matches!(call(f,&args,&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0); }
            }
        }
        assert_eq!(rm_padic_wasm_function_name(48),0);
    }
    #[test]
    fn names_match_exports() {
        let header=include_str!("../../capi/include/ricemath_padic.h");
        let exported: Vec<_>=header.lines().filter(|s| s.starts_with("int32_t rm_padic_") && !s.contains("error_kind(")).collect();
        assert_eq!(exported.len()+14,FUNCTION_NAMES.len());
        assert_eq!(rm_padic_wasm_function_count(),48);
        for (name,line) in FUNCTION_NAMES.iter().zip(exported) { assert!(line.contains(&format!("rm_padic_{}(",name.to_str().unwrap()))); }
    }
}
