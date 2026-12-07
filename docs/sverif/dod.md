SVERIF definitions of done, written from the inputs only, 2026-12-06, base e324b43

## Input limits

Read: AGENTS.md, PLAN.md (scope, design points C1 to C7, fixture format, lists of later items), PROVENANCE.md, every
file of spec/ (fields only), the `pub use` and `pub const` lines of src/lib.rs, the `pub fn` lines of src/*.rs, the
function names of capi/include/ricemath_padic.h, wasm/js/padic.d.ts, the `func [A-Z]` lines of go/*.go and the file
list of python/ricemath_padic/. Not read: bodies of src/, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/.
No test was run. No download was tried.

- SKIPPED: upstream crates `padic` and `adic`. PROVENANCE.md says "not checked" and they are not on the machine, so
  their public function lists are not available. D1.12 asks SVERIF-2 to compare when a copy exists; the row DISC-7
  names Gouvea as the textbook source. No upstream route X value exists for p-adic functions: the specs say route X is
  `none` for most functions (sympy has none), so D2 uses routes O, S and P.
- Books and papers (Gouvea, Koblitz, Robert, Cohen, Serre, Morita, Wang, Mahler, Granville) were not read; every
  citation is `read: none` with locator `missing`. D6 is checked against that rule, not against the books.
- The crate has no float: every result is exact (u64, u128, i128). There is no f32 or f64 function, so the f32 rule
  of owner decision D45 has no function to apply to. D6.4 states how SVERIF-2 records that.
- Bindings present on the base: C (capi/), wasm (wasm/), Go pure (go/), Go cgo (go/cgo/), Python ctypes
  (python/ricemath_padic/). Also present and outside the five surfaces of D5: perl/, matlab/, excel/, excel-xll/
  (listed in AGENTS.md section 6). No pyo3 or SIMD directory exists on the base, so they are not findings.
- PLAN.md says calculator pages and other languages are later. That text is out of date for the bindings (owner
  decision, plans 13 and 41): at most a doc finding (D5.11).

## Statements

Check forms: CMD = a command whose output is yes or no; ORA = a fresh point drawn with the crate oracle (route O) or
by an independent route S; PROP = a property tested on drawn points; READ = a read of a named line or field.

### D1 Scope complete

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D1.1 | The 5 valuation functions `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs` exist with the spec/valuation.yaml signatures | PLAN.md scope, spec/valuation.yaml signatures | CMD: `grep -n 'pub fn' src/valuation.rs`, compare each signature with the spec |
| D1.2 | `from_integer(p, n, prec)` and `from_rational(p, num, den, prec)` exist with the spec/convert.yaml signatures | spec/convert.yaml | CMD: grep `pub fn` in src/convert.rs |
| D1.3 | The 7 arithmetic functions `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow(x, e: i64)` exist; `neg` returns `Padic` and the other 6 return `Result` | spec/arith.yaml | CMD: grep `pub fn` in src/arith.rs |
| D1.4 | `digits`, `from_digits`, `to_rational` exist with the spec/expansion.yaml signatures | spec/expansion.yaml | CMD: grep `pub fn` in src/expansion.rs |
| D1.5 | `mahler_coefficients` and `mahler_values` exist with the spec/mahler.yaml signatures | spec/mahler.yaml | CMD: grep in src/expansion.rs |
| D1.6 | `roots_mod_p`, `hensel_lift`, `simple_roots`, `hensel_lift_general`, `newton_polygon`, `root_valuations` exist with the signatures of spec/hensel.yaml, general_hensel.yaml, newton_polygon.yaml | those specs | CMD: grep `pub fn` in src/hensel.rs |
| D1.7 | `roots_in_zp` exists with the spec/roots_in_zp.yaml signature | spec/roots_in_zp.yaml | CMD: grep `roots_in_zp` in src/ |
| D1.8 | `sqrt`, `is_square`, `teichmuller`, `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic` exist with the specs' signatures | spec/roots.yaml, hilbert_symbol.yaml, quadratic_form.yaml | CMD: grep `pub fn` in src/roots.rs |
| D1.9 | `log` and `exp` exist; `nth_root`, `is_nth_power`, `nth_root_count`, `principal_unit`, `unit_power`, `principal_root` exist | spec/logexp.yaml, nth_root.yaml, unit_power.yaml | CMD: grep `pub fn` in src/logexp.rs |
| D1.10 | `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic` exist | spec/gamma.yaml, factorial_padic.yaml | CMD: grep `pub fn` in src/gamma.rs |
| D1.11 | The type `Padic` has `new`, `zero`, `prime`, `valuation`, `unit`, `precision`, `absolute_precision`, `is_zero`; the constants `MAX_MODULUS` (2^62), `MAX_VALUATION` (2^30) and `VERSION` exist; `Error` has the two variants `InvalidInput { name, reason }` and `NoValue { reason }`, is `#[non_exhaustive]`, has `Display` and `core::error::Error` | PLAN.md C1 to C3 | READ: src/padic.rs, src/error.rs `pub` lines; CMD: `cargo doc` lists them |
| D1.12 | Each public function of the upstream crates `padic` and `adic` is in scope or in the PLAN.md later list (arbitrary precision, extensions, L-functions, operator traits); any in neither is named | PLAN.md "Later, not in 0.1"; upstream not available (see input limits) | READ: upstream docs if a copy exists; otherwise record "not available" and mark D1.12 not checked |
| D1.13 | Every function of the scope list in D1.1 to D1.10 is reachable by a public path (module path or crate root) | PLAN.md C7 | CMD: a one-line crate using each name |
| D1.14 | The root re-export comment of src/lib.rs ("every public function of the function modules") is true, or the missing names are reported as a doc finding | src/lib.rs `pub use` lines (22 functions at the root; Mahler, Newton, nth-root, Hilbert, form, general Hensel, factorial functions are module paths only) | CMD: compare `pub use` names with `pub fn` names of src/*.rs |
| D1.15 | The functions named in the PLAN.md "Later" list as later (Hilbert symbol, quadratic forms, non-simple roots, Newton polygons, Mahler, nth roots) exist anyway and PLAN.md is out of date: reported as a doc finding, not as a defect | PLAN.md lines of "Later, not in 0.1" against spec status | READ: PLAN.md and spec/*.yaml `status` |
| D1.16 | No `todo!`, `unimplemented!` or stub text remains in src/, capi/src, wasm/src, go/, python/ | AGENTS.md section 3.4 | CMD: `grep -rn 'todo!\|unimplemented!\|stub' src capi/src wasm/src go python` |
| D1.17 | All 17 spec files have `status: implemented` and a `functions` list that matches src/ | spec fields | CMD: `python3 tools/check_specs.py`; `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.18 | Every spec function has a test file named in its `validation` list and the file exists | spec `validation.test` | CMD: list the named files with `ls` |

### D2 Formula correct (all results are exact: the tolerance is zero, equality of `v:u:r`)

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D2.1 | `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation` equal Python: max k with p^k dividing n; v(a) - v(b); Legendre sum; v(n!) - v(k!) - v(n-k!) | spec/valuation.yaml formula | ORA: 200 fresh points outside tests/fixtures/ (p up to 2^63 for valuation) |
| D2.2 | `padic_abs(p, num, den)` returns the exact fraction p^(-v) reduced (num/den form) | spec/valuation.yaml formula | ORA: 100 fresh points with Python `Fraction` |
| D2.3 | `from_integer` and `from_rational` give p^v times the unit of num'/den' modulo p^prec | spec/convert.yaml formula | ORA: Python `pow(den', -1, p^prec)`, 150 fresh points; sympy `mod_inverse` as route X |
| D2.4 | `add`, `sub`, `mul`, `div` equal exact fractions of the representatives reduced to the capped precision of the module doc rules (sum: smaller absolute precision; product, quotient: smaller relative precision) | spec/arith.yaml formula | ORA: route S fractions, 200 fresh pairs per operation including cancellation |
| D2.5 | `inverse` and `pow` (e positive, zero, negative) equal repeated exact products; a power keeps the relative precision | spec/arith.yaml formula | ORA: 100 fresh points, e in -40..40 |
| D2.6 | `digits` equals the base-p digits of the unit (Python divmod; sympy `digits` as route S); `from_digits` inverts it | spec/expansion.yaml formula | ORA: 100 fresh points per p in {2, 3, 5, 7, 2^31 - 1} |
| D2.7 | `to_rational` returns the unique a/b with a = u b mod p^r, bounded by floor(sqrt((p^r-1)/2)), times p^v | spec/expansion.yaml formula | ORA: extended Euclid in Python; search over b for p^r <= 2^32 |
| D2.8 | `mahler_coefficients` and `mahler_values` equal the binomial sums a_k = sum (-1)^(k-j) C(k,j) f(j) at the capped precision | spec/mahler.yaml formula | ORA: route S in fractions, n in 1..64 |
| D2.9 | `roots_mod_p` returns exactly the roots in 0..p-1, ascending or in the stated order | spec/hensel.yaml | ORA: Horner trial in Python; sympy `polynomial_congruence` as route X |
| D2.10 | `hensel_lift` and `simple_roots` return roots r with f(r) = 0 mod p^prec and r = a0 mod p, equal to the Newton result | spec/hensel.yaml formula | ORA + PROP: evaluate f at the result modulo p^prec |
| D2.11 | `hensel_lift_general` agrees with Newton modulo p^(prec+2d), dividing p^d first, and the polynomial vanishes to p^prec | spec/general_hensel.yaml formula | ORA: independent digit refinement; PROP |
| D2.12 | `roots_in_zp` returns every root of Z_p of the polynomial to the stated precision, each once | spec/roots_in_zp.yaml formula | ORA: Python depth-first classes; compare as sets |
| D2.13 | `newton_polygon` equals the lower hull of (i, v_p(c_i)); `root_valuations` gives minus the slopes with their lengths; zero roots omitted | spec/newton_polygon.yaml formula | ORA: Python monotone hull; exhaustive chords for degree <= 8 |
| D2.14 | `sqrt`, `is_square`, `teichmuller` agree with the formulas: odd p root with y mod p <= (p-1)/2; p = 2 root y = 1 mod 4; omega(a) = lim a^(p^n) | spec/roots.yaml formula | ORA: brute force modulo p^r <= 10^5; sympy `sqrt_mod` as route X |
| D2.15 | `hilbert_symbol` and `square_class` follow the odd-p and p = 2 formulas of the spec | spec/hilbert_symbol.yaml formula | ORA: Python formula; sympy `legendre_symbol` as route X for odd p |
| D2.16 | `form_discriminant`, `hasse_invariant`, `is_isotropic` follow d = class(prod a_i), eps = prod (a_i, a_j) and the dimension rules n=1 .. n>=5 | spec/quadratic_form.yaml formula | ORA: Python formulas; n from 1 to 8 |
| D2.17 | `log` equals the Iwasawa series with log p = 0 (u^(p-1) for odd p; sign choice 1 mod 4 for p = 2); `exp` equals the series for v(x) >= 1 (>= 2 at p = 2) | spec/logexp.yaml formula | ORA: exact fractions of partial sums, 100 fresh points per p in {2, 3, 5, 7} |
| D2.18 | `nth_root`, `is_nth_power`, `nth_root_count` follow the spec: count gcd(n, p-1) (one at p = 2), root p^(v/n) omega(b) principal_root | spec/nth_root.yaml formula | ORA: exhaustive roots modulo p^r <= 10^5 |
| D2.19 | `principal_unit`, `unit_power`, `principal_root` follow u/omega(u), x^a = exp(a log x), x^(1/n); precision B = min(r_x, A_a + v_p(u-1)) for powers | spec/unit_power.yaml formula | ORA: fresh points; PROP: root^n = x |
| D2.20 | `morita_gamma` equals (-1)^n prod of j not divisible by p at n = x mod p^B, with the cap p^B <= 2^20 | spec/gamma.yaml formula | ORA: Python product; recursion Gamma(t+1) = -t Gamma(t) for p^B <= 2^14 |
| D2.21 | `factorial_unit`, `factorial_padic`, `binomial_padic` equal n! / p^v(n!) and C(n,k) modulo p^prec | spec/factorial_padic.yaml formula | ORA: `math.factorial`, `math.comb` for n <= 20000; block recursion for larger n |
| D2.22 | No test value of the draw is taken from tests/fixtures/exact.tsv or tests/data/ (a point already there is redrawn) | task rule D2 | CMD: grep each drawn point in the fixture files |

### D3 Edges

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D3.1 | Each limit of `p^prec <= 2^62` holds at both sides: p^prec = 2^62 works for p = 2 (62 digits); prec one above gives `InvalidInput` with name `prec` | PLAN.md C1, spec range_note | CMD: call each of the 49 functions with prec at the limit and above |
| D3.2 | A non-prime p (0, 1, 4, 2^64 - 1 composite) gives `InvalidInput` name `p` in every function that takes p; the largest prime below 2^64 is accepted by the valuation functions | PLAN.md C4 | CMD: loop over the functions |
| D3.3 | The checks run in the order of the arguments (p before prec before value); `nth_root_count` checks p before n | PLAN.md C3; spec/nth_root.yaml | CMD: call with two bad arguments, read the error name |
| D3.4 | Valuation results outside +-2^30 and integer results that do not fit give `NoValue`, never a wrapped value | PLAN.md C6 | CMD: `pow` with a large e, `from_digits` with val = i32::MAX, `to_rational` of a large value |
| D3.5 | Integer inputs 0, -1, i128::MIN, i128::MAX, u64::MAX work or give a named error in every function that takes i128 or u64 | spec range_notes | CMD: call each |
| D3.6 | The zero `O(p^a)` is accepted or refused as the spec says by each of the 49 functions (`inverse`, `div` by zero, `log`, `sqrt`, `hilbert_symbol`, `nth_root`: `NoValue`) | spec formulas and range_notes | CMD: loop with `Padic::zero(p, a)` |
| D3.7 | `add` of two values that cancel gives a zero of the absolute precision of the sum, not a nonzero value | spec/arith.yaml route P | CMD |
| D3.8 | Values of two different primes passed to a binary function give `InvalidInput` | spec/arith.yaml "values of one prime" | CMD: add, sub, mul, div, hilbert_symbol |
| D3.9 | `exp` at v(x) = 0 (odd p) and v(x) = 1 (p = 2) gives `NoValue`; at v = 1 (odd p) and v = 2 (p = 2) it succeeds | spec/logexp.yaml range_note | CMD |
| D3.10 | `log` of a value with unit not 1 mod p works for every nonzero value (log p = 0), including p = 2 with sign switch at 1 mod 4 | spec/logexp.yaml | CMD: p = 2, units 1, 3, 5, 7 mod 8 |
| D3.11 | `sqrt` at p = 2 with r < 3 gives `NoValue` and r = 3 decides; odd v gives not a square; the branch switch p = 2 against odd p is tested | spec/roots.yaml range_note | CMD |
| D3.12 | `hilbert_symbol`, `square_class`, quadratic form functions at p = 2 need r >= 3: r = 2 gives `NoValue`, r = 3 works | spec/hilbert_symbol.yaml, quadratic_form.yaml | CMD |
| D3.13 | `is_isotropic` at the dimension steps n = 1, 2, 3, 4, 5, 8 and n = 0 or 9 (error) | spec/quadratic_form.yaml formula, range_note | CMD |
| D3.14 | `morita_gamma` at p = 2 with B = 2 becomes 1; at p^B = 2^20 and above 2^20 the cap holds; at p > 2^20 `InvalidInput` | spec/gamma.yaml range_note | CMD |
| D3.15 | `factorial_unit` at n = 0, n = p - 1, n = p, n = p^prec, n = u64::MAX; `binomial_padic` at k = 0, k = n, k > n (error) | spec/factorial_padic.yaml range_note | CMD |
| D3.16 | `roots_mod_p` and `simple_roots` at p = 2^20 + 1 or above give `InvalidInput`; degree 0, a zero polynomial and 33 coefficients are handled as the spec says | spec/hensel.yaml range_note | CMD |
| D3.17 | `hensel_lift` at a double root gives `NoValue`; `hensel_lift_general` at a zero derivative gives `NoValue`; at e = 2d + 1 it works and at e = 2d it does not | spec/hensel.yaml route P; spec/general_hensel.yaml formula | CMD |
| D3.18 | `newton_polygon` with all coefficients zero, an output slice too small, a coefficient 0 at the front (zero roots) and i64::MIN as a coefficient | spec/newton_polygon.yaml range_note | CMD |
| D3.19 | `digits` with an output slice shorter than the precision, `from_digits` with a digit >= p, an empty digit list and `val` at i32 limits | spec/expansion.yaml signatures | CMD |
| D3.20 | `mahler_*` with 0 values, 1 value, 64 values and 65 values (error), and a shorter output slice | spec/mahler.yaml range_note | CMD |
| D3.21 | `nth_root` with n = 0, n divisible by p (error), n = 1 (identity), n = u64::MAX | spec/nth_root.yaml range_note | CMD |
| D3.22 | Both variants of `Error` are reachable by a public call: `InvalidInput` (bad p) and `NoValue` (`inverse` of zero); the `name` field is a real argument name | PLAN.md C3 | CMD: print both, check `Display` text |
| D3.23 | f32 and f64: no public function takes a float, so NaN, infinity and subnormals have no input path; SVERIF-2 confirms with the grep below and writes "not applicable" | crate has no float (AGENTS.md section 6.2) | CMD: `grep -n 'f32\|f64' src/*.rs` is empty outside comments |
| D3.24 | The C, wasm, Go, Python surfaces refuse NaN, infinity and a negative value where the binding takes a double (JS numbers): a non-integer JS number is an error, not a rounded value | wasm/js/padic.d.ts types | CMD: node script with 1.5, NaN, Infinity, 2^53 + 1 |

### D4 Properties

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D4.1 | `a + (-a)` is a zero of the absolute precision of a; `add` is commutative; `mul` is commutative | spec/arith.yaml route P | PROP: 200 pairs |
| D4.2 | `(a b) / b = a` to the smaller relative precision; `inverse(inverse(x)) = x` | spec/arith.yaml route P | PROP |
| D4.3 | `x^m x^n = x^(m+n)` for m, n of both signs | spec/arith.yaml route P | PROP |
| D4.4 | Precision never grows: the absolute precision (valuation plus relative precision) of a result is at most the minimum absolute precision of the inputs, as the absolute precision rule of exp states (no function returns a digit that the inputs do not fix) | PLAN.md adjustment 3 | PROP: over add, mul, div, pow, log, exp |
| D4.5 | Lower precision equals truncation: the result at prec = k is the result at prec = k + j reduced modulo p^k, for `hensel_lift`, `hensel_lift_general`, `from_integer`, `teichmuller` | spec/hensel.yaml, general_hensel.yaml route P | PROP |
| D4.6 | `from_digits(digits(x)) = x` and `from_rational(to_rational(x)) = x`; `to_rational(from_rational(a/b)) = a/b` for small a, b | spec/expansion.yaml route P | PROP |
| D4.7 | `log(ab) = log(a) + log(b)`; `log(exp(x)) = x`; `exp(a + b) = exp(a) exp(b)`; `log` of a Teichmuller value is 0; `log(p) = 0` as a value for all p | spec/logexp.yaml route P | PROP: p in {2, 3, 5, 7} |
| D4.8 | Gamma: `Gamma(x+1) = -x Gamma(x)` for a unit x, `-Gamma(x)` for p dividing x; `Gamma(0) = 1`, `Gamma(1) = -1`; `Gamma(x) Gamma(1-x) = +-1` | spec/gamma.yaml route P | PROP |
| D4.9 | `C(n,k) k! (n-k)! = n!` and `binomial_padic(n,k) = binomial_padic(n,n-k)` | spec/factorial_padic.yaml route P | PROP |
| D4.10 | Legendre and Kummer: `factorial_valuation(p, n)` equals (n - digit sum of n in base p) / (p - 1); `binomial_valuation` equals the number of carries when k and n - k are added in base p | spec/valuation.yaml formula (Legendre; Kummer is the field fact, not a spec line) | PROP: 200 fresh points |
| D4.11 | `valuation(p, ab) = valuation(p, a) + valuation(p, b)` and `padic_abs` is multiplicative and obeys the ultrametric inequality on fractions | field statement from spec formula |x| = p^(-v) | PROP |
| D4.12 | Hilbert symbol: symmetric, `(a, -a) = 1`, `(a, 1-a) = 1`, bilinear, `(a, b) = 1` when b is a square; the product formula is not checkable at one prime and is not claimed | spec/hilbert_symbol.yaml route P | PROP |
| D4.13 | `a` times its `square_class` representative is a square (`is_square` true); two values with the same class have the same class | spec/hilbert_symbol.yaml route P | PROP |
| D4.14 | `sqrt(x)^2 = x`; `is_square` agrees with success of `sqrt`; `nth_root(x, 2)` agrees with `sqrt` up to sign; `nth_root(x, n)^n = x`; `nth_root(x, 1) = x` | spec/roots.yaml, nth_root.yaml route P | PROP |
| D4.15 | `teichmuller(p, a, prec)` has `omega^(p-1) = 1`, is multiplicative, and the roots of x^(p-1) - 1 from `hensel_lift` are the Teichmuller values | spec/hensel.yaml route P | PROP |
| D4.16 | Mahler: `mahler_values(mahler_coefficients(f)) = f`; a polynomial of degree d has a_k = 0 for k > d; `f(j) = C(j, m)` gives `a_k = [k = m]`; linear in f | spec/mahler.yaml route P | PROP |
| D4.17 | Newton polygon: slopes increase; the lengths plus the count of zero roots sum to the degree; `f(px)` shifts the valuations by -1; `p f` keeps them; the product of (x - p^k) has the expected polygon | spec/newton_polygon.yaml route P | PROP |
| D4.18 | `unit_power(x, a) unit_power(x, b) = unit_power(x, a + b)`; `principal_root(x, n)^n = x` | spec/unit_power.yaml formula | PROP |
| D4.19 | Determinism: the same call twice gives the same value; no function stores state between calls (AGENTS.md C library note) | AGENTS.md section "C library error details" | CMD: repeat each call 2 times, also in the bindings |
| D4.20 | Isotropy: a form containing a hyperbolic plane (a, -a) is isotropic; n >= 5 always isotropic; the discriminant of a product is the product of the classes | spec/quadratic_form.yaml formula | PROP |

### D5 Bindings agree (surfaces present on the base)

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D5.1 | C library (capi/include/ricemath_padic.h) exports one `rm_padic_*` function for each of the 49 Rust functions plus `rm_padic_new`, `rm_padic_zero`, `rm_padic_version`, `rm_padic_error_kind`, `rm_padic_error_kind_name`, and the helpers `rm_padic_int128_from_i64`, `rm_padic_int128_from_u64` | header names (61 `rm_padic_` lines) | CMD: list header names, diff against the Rust list |
| D5.2 | The C codes `RM_PADIC_OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` are returned: the first three by a valid-argument call, `NULL_POINTER` by a null output, `PANIC` and `UNKNOWN_ERROR` only by contained faults; every Rust `Error` variant maps to a distinct code | header; AGENTS.md "C library error details" | CMD: C program with the 6 cases |
| D5.3 | The C detail struct names the argument (`name`) and the core field; a null detail is allowed; the check order is null checks, conversions, core call, outputs, detail write | AGENTS.md "C library error details" | CMD: C program |
| D5.4 | `RM_PADIC_MAX_MODULUS` and `RM_PADIC_MAX_VALUATION` equal the Rust constants | header | CMD: compare |
| D5.5 | wasm (wasm/js/padic.d.ts) exposes the 49 functions as methods or exports in camelCase (`add`, `moritaGamma`, `rootsInZp`, `isIsotropic`, ...), plus `new`, `zero`, `call` | padic.d.ts | CMD: node script lists the exports, diff against the Rust list |
| D5.6 | wasm maps `InvalidInput` and `NoValue` to two distinct JS error kinds with the name and reason | wasm/js | CMD: node script |
| D5.7 | Go pure (go/*.go) has one exported function for each Rust function (`Add`, `MoritaGamma`, `HenselLiftGeneral`, `NthRoot`, ...), and `NewPadic`, `Zero`; `ErrInvalidInput` and `ErrNoValue` are matched by `errors.Is` | go/errors.go; `func [A-Z]` lines | CMD: `grep -hn '^func [A-Z]' go/*.go` diff against the Rust list |
| D5.8 | Go cgo (go/cgo/padiccgo.go) has the same function set and error mapping as Go pure | go/cgo | CMD: diff the names |
| D5.9 | Python ctypes (python/ricemath_padic/) exports every function in `__all__` (built from `_EXPORTS`), `__version__` equals the crate version, and C error codes become Python exceptions for the two variants | `__init__.py`, `_errors.py`, `_functions.py` | CMD: `python3 -I -c` import and list |
| D5.10 | Each binding replays tests/fixtures/exact.tsv and the tests/data/*.tsv files with exact equality of the `v:u:r` text, and every route tolerance is zero | PLAN.md fixture format | CMD: the binding test commands of tools/gate.sh |
| D5.11 | The PLAN.md sentence "other languages ... later" is outdated for the five surfaces; reported as a doc finding only | task rule D5 | READ |
| D5.12 | The same five new points of D2 give the same text in Rust, C, wasm, Go, Go cgo and Python | D2 | ORA: one fresh point set run through every surface |
| D5.13 | A binding with a Rust function missing is a finding only when the surface is on the base and no open row adds it | task rule D5 | READ: the open binding rows |

### D6 Docs

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D6.1 | Every public item of src/ has a doc comment with its input range (the spec `range_note`) | spec range_note; AGENTS.md 3.2 | CMD: `RUSTDOCFLAGS='-D missing_docs' cargo doc` and READ |
| D6.2 | Every public function has one example that compiles and passes | task rule D6 | CMD: `cargo test --doc` and count examples against the 49 functions |
| D6.3 | Every doc states the precision rule of its result (relative or absolute) | PLAN.md adjustment 3 | READ: each module doc |
| D6.4 | The f32 rule is stated as not applicable: the crate has no float, and the docs say results are exact | AGENTS.md section 6.2; owner decision D45 | READ: crate doc; record "no float function" |
| D6.5 | Every spec has citations with `source`, `locator` and `read`; `locator: missing` is used when the source was not read; no equation, page or DOI is written for a book that was not read | AGENTS.md section 5 | CMD: `grep -n 'locator' spec/*.yaml` and check each non-missing locator for a `read: direct` or `via` |
| D6.6 | `PROVENANCE.md` lists every source named in a spec citation (Gouvea, Koblitz, Robert, Cohen, Serre, Morita, Wang; Mahler and Granville are named in specs: if not in PROVENANCE.md, a doc finding) | PROVENANCE.md; spec citations | CMD: grep each author |
| D6.7 | The docs of each binding (docs/c-api.md, wasm.md, go.md, python.md) name every function of the surface and the error mapping | docs/*.md names | CMD: grep each function name in each document |
| D6.8 | No document, code or comment names a build machine, a development branch or an absolute path of a machine | AGENTS.md section 1.5 | CMD: grep for `/home/`, `/Users/` and branch names in the tree |
| D6.9 | The README quick example compiles | README.md | CMD: extract and build |

### D7 Tests mean what they say

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D7.1 | tests/fixtures/exact.tsv and tests/data/*.tsv are made by the generators of tools/oracle; the MANIFEST sha256 values match | AGENTS.md section 2 | CMD: `python3 tools/check_fixtures.py` |
| D7.2 | No fixture or test expected value is produced by the crate itself; the oracle imports no crate code | AGENTS.md section 2.4 | CMD: grep imports of the generators (names only) |
| D7.3 | Every comparison in the test files is exact equality (the specs state no tolerance); no `abs_diff`, `epsilon` or "close" helper appears | PLAN.md fixture format | CMD: `grep -rn 'epsilon\|approx\|tol' tests` |
| D7.4 | No test is `#[ignore]` without a reason string; no `#[allow]` hides a lint | AGENTS.md section 4.2 | CMD: `grep -rn '#\[ignore\|#\[allow' tests src capi wasm` |
| D7.5 | Each spec has a test file with route O replay, route P properties and the error cases of its range_note | spec `validation` | READ: test names against spec routes (names only) |
| D7.6 | The fixture row count (4315 in exact.tsv, 26 functions) matches PLAN.md and the header | PLAN.md fixture format | CMD: `wc -l`; count distinct function names |
| D7.7 | Each fallible fixture function has both success rows and error rows (`error` column); infallible functions such as neg are excepted and need success rows only; each public error path of the range_notes has a row | spec range_notes | CMD: count `error` values per function |
| D7.8 | Mutation testing is at the bar named by the done record (docs/mutants/) and the surviving mutants have a reason | docs/mutants/ | READ: the summary file |
| D7.9 | The gate ends with `GATE GREEN` at the base | AGENTS.md section 6.4 | CMD: `tools/gate.sh` with run-local TMPDIR and XDG_CACHE_HOME |
| D7.10 | Each binding test replays through the binding, not through a Rust shortcut | task rule D5 | READ: test entry points (names) |
