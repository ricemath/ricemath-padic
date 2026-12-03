//! Plain numbered C ABI for the WebAssembly module; see docs/wasm.md.
use core::{cell::RefCell, ffi::CStr};
use ricemath_padic::{
    Error, Padic, arith, convert, expansion, gamma, hensel, logexp, roots, valuation,
};
use ricemath_padic_capi as c;
/// Function numbers are stable indices, covering every exported core operation.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 48] = [
    c"add", c"sub", c"mul", c"div", c"neg", c"inverse", c"log", c"exp", c"morita_gamma", c"sqrt", c"pow", c"is_square",
    c"teichmuller", c"from_integer", c"from_rational", c"new", c"zero", c"valuation", c"rational_valuation", c"factorial_valuation", c"binomial_valuation", c"padic_abs", c"digits", c"from_digits",
    c"to_rational", c"roots_mod_p", c"hensel_lift", c"simple_roots", c"mahler_coefficients", c"mahler_values", c"hensel_lift_general", c"newton_polygon", c"root_valuations", c"roots_in_zp", c"factorial_unit", c"factorial_padic",
    c"binomial_padic", c"principal_unit", c"unit_power", c"principal_root", c"nth_root_count", c"is_nth_power", c"nth_root", c"hilbert_symbol", c"square_class", c"form_discriminant", c"hasse_invariant", c"is_isotropic",
];
/// Malformed ABI input or a core error with C-compatible detail.
#[rustfmt::skip] #[derive(Debug)]
pub enum Fault {
    #[doc = "Invalid framing, count, scalar, or unknown function number."] BadCall(&'static str),
    #[doc = "Original C fault with field, reason and argument position."] Core(c::Fault), }
const LIMIT: usize = 16_777_216;
#[rustfmt::skip]
fn bad() -> Fault { Fault::BadCall("invalid argument list") }
struct Input<'a>(&'a [f64]);
#[rustfmt::skip]
impl Input<'_> { fn slot(&mut self) -> Result<f64, Fault> { let (v, rest) = self.0.split_first().ok_or_else(bad)?; self.0 = rest; Ok(*v) }
    fn u64(&mut self) -> Result<u64, Fault> { Ok(self.slot()?.to_bits()) }
    fn i64(&mut self) -> Result<i64, Fault> { Ok(i64::from_ne_bytes(self.u64()?.to_ne_bytes())) }
    fn small<T: core::str::FromStr>(&mut self) -> Result<T, Fault> { self.slot()?.to_string().parse().map_err(|_| bad()) }
    fn integer(&mut self) -> Result<i128, Fault> { Ok(c::int128_of(&c::RmPadicInt128 { lo: self.u64()?, hi: self.u64()? })) }
    fn value(&mut self, position: i32) -> Result<Padic, Fault> { let p = self.u64()?; let unit = self.u64()?;
        let r = Padic::new(p, self.small()?, unit, self.small()?); let mut inputs = [""; 8];
        if let Err(Error::InvalidInput { name, .. }) = &r { if let Some(slot) = usize::try_from(position - 1).ok().and_then(|i| inputs.get_mut(i)) { *slot = name; } }
        core(r, &inputs) } }
// Keep the ABI's field order explicit beside its two wire encoders.
#[rustfmt::skip]
fn value(out: &mut Vec<f64>, x: Padic) { out.extend([f64::from_bits(x.prime()), f64::from_bits(x.unit()), f64::from(x.valuation()), f64::from(x.precision())]); }
#[rustfmt::skip]
fn integer(out: &mut Vec<f64>, n: i128) { let v = c::int128_from_i128(n); out.extend([f64::from_bits(v.lo), f64::from_bits(v.hi)]); }
#[rustfmt::skip]
fn core<T>(r: Result<T, Error>, inputs: &[&str]) -> Result<T, Fault> { r.map_err(|e| Fault::Core(c::fault_of(&e, inputs))) }
/// Dispatch a call and replace `out`; any failure leaves it empty.
/// # Errors
/// Returns `BadCall` for invalid framing or an unknown number, or the core fault.
#[rustfmt::skip]
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> { out.clear();
    if args.len() > LIMIT { return Err(bad()); }
    let valid = match function { 0..=3|38|43 => args.len()==8, 4..=9|11|13|22|24|36|37|44 => args.len()==4, 10|18|21|39|41|42 => args.len()==5,
        12|17|20|34|35 => args.len()==3, 19|40 => args.len()==2,
        28|29|45..=47 => args.len()%4==0,
        14 => args.len()==6, 23|27|33 => args.len()>=2, 25|31|32 => !args.is_empty(), 26 => args.len()>=3,
        30 => args.len()>=4, _ => false, };
    if !valid { return Err(bad()); }
    let mut staged = Vec::new(); dispatch(function, &mut Input(args), &mut staged)?; *out = staged; Ok(()) }
#[rustfmt::skip]
fn dispatch(f: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> { match f { 0..=5 | 10 => { let x = a.value(1)?;
            let r = match f {
                0..=3 => { let y = a.value(2)?; core(match f { 0 => arith::add(&x,&y), 1 => arith::sub(&x,&y), 2 => arith::mul(&x,&y), _ => arith::div(&x,&y) }, &["a","b"])? },
                4 => { arith::neg(&x) },
                5 => { core(arith::inverse(&x), &["x"])? },
                _ => { let e = a.i64()?; core(arith::pow(&x,e), &["x","e"])? },
            }; value(out,r); }
        6..=9 | 11 | 12 | 17..=21 | 34..=47 => remaining(f,a,out)?,
        13 | 14 => { let p = a.u64()?; let n = a.integer()?;
            let d = if f == 14 { a.integer()? } else { 1 }; let prec = a.small()?;
            value(out, if f == 13 { core(convert::from_integer(p,n,prec), &["p","n","prec"])? } else { core(convert::from_rational(p,n,d,prec), &["p","num","den","prec"])? }); }
        22 | 24 => { let x = a.value(1)?;
            if f == 22 { let mut buf = [0;62]; let n = core(expansion::digits(&x,&mut buf), &["x","out"])?; out.extend(buf.iter().take(n).map(|v| f64::from_bits(*v))); }
            else { let (n,d) = core(expansion::to_rational(&x), &["x","out_num","out_den"])?; integer(out,n); integer(out,d); } }
        23 => { let p = a.u64()?; let v = a.small()?; let digits: Vec<_> = a.0.iter().map(|v| v.to_bits()).collect(); value(out,core(expansion::from_digits(p,v,&digits), &["p","val","digits"])?); }
        28 | 29 => { if a.0.len() % 4 != 0 { return Err(bad()); }
            let mut xs = Vec::new(); while !a.0.is_empty() { xs.push(a.value(1)?); }
            let mut buf = xs.clone(); let n = core(if f == 28 { expansion::mahler_coefficients(&xs,&mut buf) } else { expansion::mahler_values(&xs,&mut buf) }, &[if f == 28 { "values" } else { "coeffs" },"out"])?;
            for x in buf.into_iter().take(n) { value(out,x); } }
        25..=27 | 30..=33 => polynomial(f,a,out)?,
        _ => return Err(Fault::BadCall("unknown or reserved function number")), }
    Ok(()) }
#[rustfmt::skip]
fn remaining(f: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> { match f {
        6..=9 | 11 | 37 | 44 => { let x=a.value(1)?;
            match f { 11 => out.push(f64::from(u8::from(core(roots::is_square(&x), &["x"])?))),
                44 => integer(out,core(roots::square_class(&x), &["x"])?),
                _ => value(out,core(match f { 6 => logexp::log(&x), 7 => logexp::exp(&x), 8 => gamma::morita_gamma(&x),
                    9 => roots::sqrt(&x), _ => logexp::principal_unit(&x) }, &["x"])?), } }
        12 | 34..=36 => { let p=a.u64()?; let n=a.u64()?; let k=if f==36 { a.u64()? } else { 0 }; let prec=a.small()?;
            value(out,core(match f { 12 => roots::teichmuller(p,n,prec), 34 => gamma::factorial_unit(p,n,prec),
                35 => gamma::factorial_padic(p,n,prec), _ => gamma::binomial_padic(p,n,k,prec) },
                match f { 12 => &["p","a","prec"], 36 => &["p","n","k","prec"], _ => &["p","n","prec"] })?); }
        17..=21 => { let p=a.u64()?;
            match f { 17 => { let n=a.integer()?; out.push(f64::from(core(valuation(p,n), &["p","n"])?)); },
                18 | 21 => { let n=a.integer()?; let d=a.integer()?;
                    if f==18 { out.push(f64::from(core(valuation::rational_valuation(p,n,d), &["p","num","den"])?)); }
                    else { let (n,d)=core(valuation::padic_abs(p,n,d), &["p","num","den"])?;
                        for v in [n,d] { let v=c::int128_from_u128(v); out.extend([f64::from_bits(v.lo),f64::from_bits(v.hi)]); } } },
                _ => { let n=a.u64()?; let r=if f==19 { core(valuation::factorial_valuation(p,n), &["p","n"])? }
                    else { let k=a.u64()?; core(valuation::binomial_valuation(p,n,k), &["p","n","k"])? }; out.push(f64::from_bits(r)); } } }
        38 | 43 => { let x=a.value(1)?; let y=a.value(2)?;
            if f==38 { value(out,core(logexp::unit_power(&x,&y), &["x","a"])?); }
            else { out.push(f64::from(core(roots::hilbert_symbol(&x,&y), &["a","b"])?)); } }
        39..=42 => { if f==40 { let p=a.u64()?; let n=a.u64()?; out.push(f64::from_bits(core(logexp::nth_root_count(p,n), &["p","n"])?)); }
            else { let x=a.value(1)?; let n=a.u64()?;
                if f==41 { out.push(f64::from(u8::from(core(logexp::is_nth_power(&x,n), &["x","n"])?))); }
                else { value(out,core(if f==39 { logexp::principal_root(&x,n) } else { logexp::nth_root(&x,n) }, &["x","n"])?); } } }
        45..=47 => { let mut diag=Vec::new(); while !a.0.is_empty() { diag.push(a.value(1)?); }
            match f { 45 => integer(out,core(roots::form_discriminant(&diag), &["diag","diag_len"])?),
                46 => out.push(f64::from(core(roots::hasse_invariant(&diag), &["diag","diag_len"])?)),
                _ => out.push(f64::from(u8::from(core(roots::is_isotropic(&diag), &["diag","diag_len"])?))), } }
        _ => return Err(bad()), }
    Ok(()) }
#[rustfmt::skip]
fn polynomial(f: u32, a: &mut Input<'_>, out: &mut Vec<f64>) -> Result<(), Fault> { let p = a.u64()?;
    let a0 = if f == 26 || f == 30 { a.u64()? } else { 0 }; let k = if f == 30 { a.small()? } else { 0 }; let prec = if matches!(f,26|27|30|33) { a.small()? } else { 0 };
    let cs: Vec<_> = a.0.iter().map(|v| i64::from_ne_bytes(v.to_bits().to_ne_bytes())).collect();
    let inputs: &[&str] = match f { 26 => &["p","coeffs","coeffs_len","a0","prec","out"], 30 => &["p","coeffs","coeffs_len","a0","k","prec","out"], _ => &["p","coeffs","coeffs_len","prec","out"] };
    match f { 26 | 30 => value(out,core(if f == 26 { hensel::hensel_lift(p,&cs,a0,prec) } else { hensel::hensel_lift_general(p,&cs,a0,k,prec) },inputs)?),
        25 => { let mut buf = [0;32]; let n = core(hensel::roots_mod_p(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?; out.extend(buf.iter().take(n).map(|v| f64::from_bits(*v))); },
        27 | 33 => { let mut buf = [core(Padic::zero(2,0), &[])?;32];
            let n = core(if f == 27 { hensel::simple_roots(p,&cs,prec,&mut buf) } else { hensel::roots_in_zp(p,&cs,prec,&mut buf) }, inputs)?;
            for x in buf.into_iter().take(n) { value(out,x); } },
        31 => { let mut buf = [(0,0);33]; let n = core(hensel::newton_polygon(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?; for (x,y) in buf.into_iter().take(n) { out.extend([f64::from(x),f64::from(y)]); } },
        _ => { let mut buf = [(0,0,0);33];
            let n = core(hensel::root_valuations(p,&cs,&mut buf), &["p","coeffs","coeffs_len","out"])?;
            for (n,d,m) in buf.into_iter().take(n) { out.extend([f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())),f64::from_bits(d),f64::from(m)]); } }, }
    Ok(()) }
/// Invalid ABI call status.
pub const RM_PADIC_WASM_BAD_CALL: i32 = 100;
#[rustfmt::skip]
struct State { rejected: bool, args: Vec<f64>, out: Vec<f64>, detail: c::RmPadicErrorDetail }
#[rustfmt::skip]
fn detail(code: i32, reason: &'static str) -> c::RmPadicErrorDetail { c::RmPadicErrorDetail { code, ..c::fault_of(&Error::NoValue { reason }, &[]).detail() } }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { rejected: false, args: Vec::new(), out: Vec::new(), detail: detail(0, "") }); }
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { u32::try_from(p.addr() & 0xffff_ffff).unwrap_or(0) }
#[rustfmt::skip]
fn run(s: &mut State, f: u32) -> i32 { if s.rejected { s.out.clear(); s.detail = detail(100, "argument list exceeds limit"); return 100; }
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call(f,&s.args,&mut s.out)));
    s.detail = match result { Ok(Ok(())) => detail(0, ""),
        Ok(Err(Fault::Core(e))) => e.detail(),
        Ok(Err(Fault::BadCall(reason))) => detail(100, reason),
        Err(_) => detail(c::RM_PADIC_PANIC, "") };
    if s.detail.code != 0 { s.out.clear(); }
    s.detail.code }
macro_rules! export {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr;)*) => { $(
        #[doc=$doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
        )*
    };
}
export! {
rm_padic_wasm_args(count: u32) -> u32, "Zero the argument list; return zero above the limit.",
    STATE.with_borrow_mut(|s| { s.args.clear(); s.out.clear(); s.rejected = count > 16_777_216;
        if s.rejected { return 0; }
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0); address(s.args.as_ptr()) });
rm_padic_wasm_call(function: u32) -> i32, "Dispatch the current arguments; return status.", STATE.with_borrow_mut(|s| run(s, function));
rm_padic_wasm_result_ptr() -> u32, "Result address until the next mutation.", STATE.with_borrow(|s| address(s.out.as_ptr()));
rm_padic_wasm_result_len() -> u32, "Number of result slots.", STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0));
rm_padic_wasm_error_ptr() -> u32, "Address of the current C error detail.", STATE.with_borrow(|s| address(&raw const s.detail));
rm_padic_wasm_function_count() -> u32, "Function count, including reserved calls.", 48;
rm_padic_wasm_function_name(function: u32) -> u32, "Static function name; zero if unknown.", FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |s| address(s.as_ptr()));
rm_padic_wasm_status_name(status: i32) -> u32, "Static status kind name; 100 is `bad_call`.", if status == 100 { address(c"bad_call".as_ptr()) } else { address(c::rm_padic_error_kind_name(status)) };
rm_padic_wasm_version() -> u32, "Static NUL-terminated crate version.", address(c::rm_padic_version());
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }
    fn check(f: u32, args: &[f64], expected: &[f64]) { let mut out = vec![1.0]; call(f,args,&mut out).unwrap(); assert_eq!(bits(&out),bits(expected)); }
    // Given valid calls, when dispatched, then every result slot equals the direct core bits.
    #[test] fn arithmetic_and_conversion() { let x = convert::from_integer(7,10,4).unwrap(); let y = convert::from_integer(7,3,4).unwrap();
        let mut a=Vec::new(); value(&mut a,x); let mut b=a.clone(); value(&mut b,y);
        for (f,r) in [(0,arith::add(&x,&y)),(1,arith::sub(&x,&y)),(2,arith::mul(&x,&y)),
            (3,arith::div(&x,&y)),(4,Ok(arith::neg(&x))),(5,arith::inverse(&x)),(10,arith::pow(&x,-3))] { let mut args=if f<4 { b.clone() } else { a.clone() };
            if f==10 { args.push(f64::from_bits(u64::from_ne_bytes((-3_i64).to_ne_bytes()))); }
            let mut out=Vec::new(); value(&mut out,r.unwrap()); check(f,&args,&out); }
        for f in [13,14] { let mut args=vec![f64::from_bits(7)]; integer(&mut args,i128::MIN+1);
            if f==14 { integer(&mut args,3); } args.push(4.0);
            let r=if f==13 { convert::from_integer(7,i128::MIN+1,4) } else { convert::from_rational(7,i128::MIN+1,3,4) };
            let mut out=Vec::new(); value(&mut out,r.unwrap()); check(f,&args,&out); } }
    #[test] fn expansion_calls() { let x=convert::from_integer(7,10,4).unwrap(); let mut args=Vec::new(); value(&mut args,x);
        let mut ds=[0;62]; let n=expansion::digits(&x,&mut ds).unwrap(); let expected: Vec<_>=ds.iter().take(n).map(|d| f64::from_bits(*d)).collect(); check(22,&args,&expected);
        let mut input=vec![f64::from_bits(7),0.0]; input.extend(&expected); check(23,&input,&args);
        let (n,d)=expansion::to_rational(&x).unwrap(); let mut out=Vec::new(); integer(&mut out,n); integer(&mut out,d); check(24,&args,&out);
        let xs=[x,arith::neg(&x)]; let mut input=Vec::new(); for v in xs { value(&mut input,v); }
        for f in [28,29] { let mut ys=xs;
            let n=if f==28 { expansion::mahler_coefficients(&xs,&mut ys) } else { expansion::mahler_values(&xs,&mut ys) }.unwrap();
            let mut expected=Vec::new(); for v in ys.into_iter().take(n) { value(&mut expected,v); } check(f,&input,&expected); } }
    #[test] fn polynomial_calls() { let cs=[-2_i64,0,1];
        for f in [25,26,27,30,31,32,33] { let mut args=vec![f64::from_bits(7)]; if f==26 || f==30 { args.push(f64::from_bits(3)); }
            if f==30 { args.push(1.0); }
            if matches!(f,26|27|30|33) { args.push(4.0); }
            args.extend(cs.map(|n| f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())))); let mut expected=Vec::new();
            match f { 25 => { let mut buf=[0;32]; let n=hensel::roots_mod_p(7,&cs,&mut buf).unwrap(); expected.extend(buf.iter().take(n).map(|n| f64::from_bits(*n))); },
                26 | 30 => value(&mut expected,if f==26 { hensel::hensel_lift(7,&cs,3,4) } else { hensel::hensel_lift_general(7,&cs,3,1,4) }.unwrap()),
                27 | 33 => { let mut buf=[Padic::zero(2,0).unwrap();32];
                    let n=if f==27 { hensel::simple_roots(7,&cs,4,&mut buf) } else { hensel::roots_in_zp(7,&cs,4,&mut buf) }.unwrap();
                    for v in buf.into_iter().take(n) { value(&mut expected,v); } },
                31 => { let mut buf=[(0,0);33]; let n=hensel::newton_polygon(7,&cs,&mut buf).unwrap();
                    for (x,y) in buf.into_iter().take(n) { expected.extend([f64::from(x),f64::from(y)]); } },
                _ => { let mut buf=[(0,0,0);33]; let n=hensel::root_valuations(7,&cs,&mut buf).unwrap();
                    for (n,d,m) in buf.into_iter().take(n) { expected.extend([f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes())),f64::from_bits(d),f64::from(m)]); } },
            } check(f,&args,&expected); } }
    // Given roots and logexp inputs, when dispatched, then all slots match the direct core result.
    #[test] fn roots_and_logexp_calls() {
        use ricemath_padic::{roots,logexp};
        let x=convert::from_integer(7,8,5).unwrap(); let y=convert::from_integer(7,49,5).unwrap();
        let mut a=Vec::new(); value(&mut a,x); let mut b=a.clone(); value(&mut b,y);
        for (f,r) in [(6,logexp::log(&x)),(7,logexp::exp(&y)),(9,roots::sqrt(&y)),
            (37,logexp::principal_unit(&x)),(38,logexp::unit_power(&x,&y)),
            (39,logexp::principal_root(&x,2)),(42,logexp::nth_root(&x,2))] {
            let mut args=if f==7 || f==9 { let mut v=Vec::new(); value(&mut v,y); v } else if f==38 { b.clone() } else { a.clone() };
            if f==39 || f==42 { args.push(f64::from_bits(2)); }
            let mut out=Vec::new(); value(&mut out,r.unwrap()); check(f,&args,&out);
        }
        check(11,&a,&[f64::from(u8::from(roots::is_square(&x).unwrap()))]);
        let mut out=Vec::new(); value(&mut out,roots::teichmuller(7,3,5).unwrap()); check(12,&[f64::from_bits(7),f64::from_bits(3),5.0],&out);
        check(40,&[f64::from_bits(7),f64::from_bits(2)],&[f64::from_bits(logexp::nth_root_count(7,2).unwrap())]);
        let mut n=a.clone(); n.push(f64::from_bits(2)); check(41,&n,&[f64::from(u8::from(logexp::is_nth_power(&x,2).unwrap()))]);
        check(43,&b,&[f64::from(roots::hilbert_symbol(&x,&y).unwrap())]);
        out.clear(); integer(&mut out,roots::square_class(&x).unwrap()); check(44,&a,&out);
        out.clear(); integer(&mut out,roots::form_discriminant(&[x,y]).unwrap()); check(45,&b,&out);
        check(46,&b,&[f64::from(roots::hasse_invariant(&[x,y]).unwrap())]);
        check(47,&b,&[f64::from(u8::from(roots::is_isotropic(&[x,y]).unwrap()))]);
    }
    // Given valuation and gamma inputs, when dispatched, then integer widths and value bits match the core.
    #[test] fn valuation_and_gamma_calls() {
        use ricemath_padic::{valuation as v,gamma};
        let mut a=vec![f64::from_bits(7)]; integer(&mut a,-98);
        check(17,&a,&[f64::from(valuation(7,-98).unwrap())]); integer(&mut a,343);
        check(18,&a,&[f64::from(v::rational_valuation(7,-98,343).unwrap())]);
        let (n,d)=v::padic_abs(7,-98,343).unwrap(); let mut out=Vec::new();
        for v in [n,d] { let v=c::int128_from_u128(v); out.extend([f64::from_bits(v.lo),f64::from_bits(v.hi)]); } check(21,&a,&out);
        check(19,&[f64::from_bits(7),f64::from_bits(20)],&[f64::from_bits(v::factorial_valuation(7,20).unwrap())]);
        check(20,&[f64::from_bits(7),f64::from_bits(20),f64::from_bits(6)],&[f64::from_bits(v::binomial_valuation(7,20,6).unwrap())]);
        let x=convert::from_integer(7,8,5).unwrap(); a.clear(); value(&mut a,x); out.clear(); value(&mut out,gamma::morita_gamma(&x).unwrap()); check(8,&a,&out);
        for (f,r) in [(34,gamma::factorial_unit(7,20,5)),(35,gamma::factorial_padic(7,20,5)),(36,gamma::binomial_padic(7,20,6,5))] {
            a=vec![f64::from_bits(7),f64::from_bits(20)]; if f==36 { a.push(f64::from_bits(6)); } a.push(5.0);
            out.clear(); value(&mut out,r.unwrap()); check(f,&a,&out);
        }
    }
    // Given boundary integers and binary square classes, when dispatched, then no bits or signs are lost.
    #[test] fn added_integer_and_binary_edges() {
        let mut args=vec![f64::from_bits(2)]; integer(&mut args,i128::MIN); integer(&mut args,1);
        let (n,d)=valuation::padic_abs(2,i128::MIN,1).unwrap(); let mut expected=Vec::new();
        for v in [n,d] { let v=c::int128_from_u128(v); expected.extend([f64::from_bits(v.lo),f64::from_bits(v.hi)]); } check(21,&args,&expected);
        check(19,&[f64::from_bits(2),f64::from_bits(u64::MAX)],&[f64::from_bits(valuation::factorial_valuation(2,u64::MAX).unwrap())]);
        let x=convert::from_integer(2,-1,8).unwrap(); args.clear(); value(&mut args,x); expected.clear();
        integer(&mut expected,roots::square_class(&x).unwrap()); check(44,&args,&expected);
        let mut pair=args.clone(); pair.extend(&args); check(43,&pair,&[f64::from(roots::hilbert_symbol(&x,&x).unwrap())]);
        args.push(f64::from_bits(3)); check(41,&args,&[f64::from(u8::from(logexp::is_nth_power(&x,3).unwrap()))]);
        let mut s=State { rejected:false,args:pair,out:vec![1.0],detail:detail(0,"") };
        if let Some(slot)=s.args.get_mut(7) { *slot=f64::NAN; } assert_eq!(run(&mut s,43),100); assert_eq!(s.out.len(),0);
        if let Some(slot)=s.args.get_mut(7) { *slot=8.0; }
        if let Some(slot)=s.args.get_mut(5) { *slot=f64::from_bits(0); }
        let err=Padic::new(2,0,0,8).unwrap_err(); let name=match &err { Error::InvalidInput { name, .. } => *name, _ => "" };
        let d=c::fault_of(&err,&["",name]).detail();
        assert_eq!(run(&mut s,43),d.code); assert_eq!(s.detail,d); assert_eq!(s.out.len(),0);
    }
    // Given one core error per added module, when run, then C status and details agree and results clear.
    #[test] fn added_module_errors() {
        use ricemath_padic::{roots,logexp,gamma,valuation as v};
        for (f,args,err,inputs) in [
            (12,vec![f64::from_bits(4),f64::from_bits(1),4.0],roots::teichmuller(4,1,4).unwrap_err(),vec!["p","a","prec"]),
            (40,vec![f64::from_bits(7),f64::from_bits(0)],logexp::nth_root_count(7,0).unwrap_err(),vec!["p","n"]),
            (20,vec![f64::from_bits(7),f64::from_bits(2),f64::from_bits(3)],v::binomial_valuation(7,2,3).unwrap_err(),vec!["p","n","k"]),
            (34,vec![f64::from_bits(4),f64::from_bits(2),4.0],gamma::factorial_unit(4,2,4).unwrap_err(),vec!["p","n","prec"]),
        ] { let mut s=State { rejected:false,args,out:vec![1.0],detail:detail(0,"") }; let d=c::fault_of(&err,&inputs).detail();
            assert_eq!(run(&mut s,f),d.code); assert_eq!(s.detail,d); assert_eq!(s.out.len(),0); }
    }
    // Given wrong counts or unknown numbers, when run after success, then status is 100 and no result remains.
    #[test] fn added_counts_and_unknown_numbers() {
        for (f,count) in [(6,4),(7,4),(8,4),(9,4),(11,4),(12,3),(17,3),(18,5),(19,2),(20,3),(21,5),
            (34,3),(35,3),(36,4),(37,4),(38,8),(39,5),(40,2),(41,5),(42,5),(43,8),(44,4)] {
            for n in 0..10 { if n==count { continue; } let mut s=State { rejected:false,args:vec![0.0;n],out:vec![1.0],detail:detail(0,"") };
                assert_eq!(run(&mut s,f),100,"function {f}, count {n}"); assert_eq!(s.out.len(),0); }
        }
        for f in [45,46,47] { for n in [1,2,3,5,6,7] { let mut s=State { rejected:false,args:vec![0.0;n],out:vec![1.0],detail:detail(0,"") };
            assert_eq!(run(&mut s,f),100); assert_eq!(s.out.len(),0); } }
        for f in [48,u32::MAX] { let mut s=State { rejected:false,args:vec![0.0;4],out:vec![1.0],detail:detail(0,"") };
            assert_eq!(run(&mut s,f),100); assert_eq!(s.out.len(),0); }
    }
    // Given malformed lists or core errors, when run, then status/detail agree and results are empty.
    #[test] fn framing_and_details() { let mut s=State { rejected:false, args:vec![],out:vec![1.0],detail:detail(0, "") };
        for f in 0..49 { assert_eq!(run(&mut s,f),if matches!(f,28|29|45..=47) { 257 } else { 100 }); assert_eq!(s.out.len(),0); }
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
        assert_eq!(rm_padic_wasm_args(16_777_217),0); assert_eq!(rm_padic_wasm_call(28),100); rm_padic_wasm_args(0); }
    #[test] fn wrong_fixed_counts() { for f in [0,4,10,13,14,22,24] { for n in 0..10 { let args=vec![0.0;n];
                let required=match f { 0=>8, 10=>5, 14=>6, _=>4 };
                if n!=required { let mut out=vec![1.0]; assert!(matches!(call(f,&args,&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0); } } }
        assert_eq!(rm_padic_wasm_function_name(48),0); }
    #[test] fn names_match_exports() { let header=include_str!("../../capi/include/ricemath_padic.h");
        let exported: Vec<_>=header.lines().filter(|s| s.starts_with("int32_t rm_padic_") && !s.contains("error_kind(")).collect();
        assert_eq!(exported.len(),FUNCTION_NAMES.len()); assert_eq!(rm_padic_wasm_function_count(),48);
        for (name,line) in FUNCTION_NAMES.iter().zip(exported) { assert!(line.contains(&format!("rm_padic_{}(",name.to_str().unwrap()))); } } }
