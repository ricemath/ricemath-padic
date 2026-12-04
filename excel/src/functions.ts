import { call, engine, fromRow, toRow } from "./engine.ts";
import type { Row } from "./engine.ts";
import { PadicError } from "../../wasm/js/padic.js";
import type { Module, Padic } from "../../wasm/js/padic.js";

/**
 * Sum known to the smaller absolute precision.
 * @customfunction ADD
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @param b Dimensionless p-adic row with the same prime and bounds as a.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function add(a: Row, b: Row): Row {
  return call(() => toRow(engine().f64.add(fromRow(a, "a"), fromRow(b, "b"))));
}
/**
 * Difference known to the smaller absolute precision.
 * @customfunction SUB
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @param b Dimensionless p-adic row with the same prime and bounds as a.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function sub(a: Row, b: Row): Row {
  return call(() => toRow(engine().f64.sub(fromRow(a, "a"), fromRow(b, "b"))));
}
/**
 * Additive inverse with the same valuation and precision.
 * @customfunction NEG
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function neg(x: Row): Row {
  return call(() => toRow(engine().f64.neg(fromRow(x, "x"))));
}
/**
 * Product known to the smaller relative precision.
 * @customfunction MUL
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @param b Dimensionless p-adic row with the same prime and bounds as a.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function mul(a: Row, b: Row): Row {
  return call(() => toRow(engine().f64.mul(fromRow(a, "a"), fromRow(b, "b"))));
}

type Num = number | string;
const U64 = (1n << 64n) - 1n;
const I64 = 1n << 63n;
const I128 = 1n << 127n;
function whole(value: Num | undefined, input: string, min: bigint, max: bigint): bigint {
  const text = typeof value === "number" && Number.isSafeInteger(value) ? String(value) : value;
  if (typeof text !== "string" || !/^-?\d+$/u.test(text)) return refuse(input);
  const result = BigInt(text);
  return result < min || result > max ? refuse(input) : result;
}
function refuse(input: string): never {
  throw new PadicError(1, "invalid_input", input, "expected an exact integer in range");
}
const prime = (v: Num): bigint => whole(v, "p", 2n, U64);
const small = (v: Num, input = "prec"): number => Number(whole(v, input, 0n, 62n));
const cells = (r: Row, min: bigint, max: bigint): bigint[] =>
  r.flat().map((c) => whole(c, "range", min, max));
const poly = (r: Row): bigint[] => cells(r, -I64, I64 - 1n);
const u64 = (v: Num): bigint => whole(v, "u64", 0n, U64);
const big = (v: Num): bigint => whole(v, "big", -I128, I128 - 1n);
const val30 = (v: Num): number => Number(whole(v, "val", -(1n << 30n), 1n << 30n));
const padics = (r: Row): Padic[] => r.map((row) => fromRow([row], "values"));
const text = (n: bigint): Num => (BigInt.asIntN(54, n) === n ? Number(n) : n.toString());
const column = (v: readonly bigint[]): Row => v.map((n): Num[] => [text(n)]);
const stack = (v: readonly Padic[]): Row => v.flatMap((x): Row => toRow(x));
const F = (): Module["f64"] => engine().f64;
const px = (x: Row): Padic => fromRow(x, "x");
/**
 * Quotient known to the smaller relative precision.
 * @customfunction DIV
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @param b Dimensionless nonzero p-adic row with the same prime and bounds as a.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function div(a: Row, b: Row): Row {
  return call(() => toRow(F().div(fromRow(a, "a"), fromRow(b, "b"))));
}
/**
 * Multiplicative inverse of a nonzero p-adic number.
 * @customfunction INVERSE
 * @param x Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function inverse(x: Row): Row {
  return call(() => toRow(F().inverse(px(x))));
}
/**
 * Integer power of a p-adic number.
 * @customfunction POW
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @param e Dimensionless whole exponent, -2^63 to 2^63-1.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function pow(x: Row, e: Num): Row {
  return call(() => toRow(F().pow(px(x), whole(e, "e", -I64, I64 - 1n))));
}
/**
 * Exact integer as a p-adic number with the given absolute precision.
 * @customfunction FROM_INTEGER
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param n Dimensionless whole number, -2^127 to 2^127-1 (digit text above 2^53).
 * @param prec Dimensionless absolute precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function from_integer(p: Num, n: Num, prec: Num): Row {
  return call(() => toRow(F().fromInteger(prime(p), big(n), small(prec))));
}
/**
 * Fraction num/den as a p-adic number with the given precision.
 * @customfunction FROM_RATIONAL
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param num Dimensionless whole numerator, -2^127 to 2^127-1.
 * @param den Dimensionless whole nonzero denominator, -2^127 to 2^127-1.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function from_rational(p: Num, num: Num, den: Num, prec: Num): Row {
  return call(() => toRow(F().fromRational(prime(p), big(num), big(den), small(prec))));
}
/**
 * Digits of a p-adic number, lowest first.
 * @customfunction DIGITS
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless column of digits from 0 to p-1.
 */
export function digits(x: Row): Row {
  return call(() => column(F().digits(px(x))));
}
/**
 * P-adic number from its digits, lowest first.
 * @customfunction FROM_DIGITS
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param val Dimensionless valuation, |val| <= 2^30.
 * @param digits Dimensionless range of digits from 0 to p-1, row by row.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function from_digits(p: Num, val: Num, digits: Row): Row {
  return call(() => toRow(F().fromDigits(prime(p), val30(val), cells(digits, 0n, U64))));
}
/**
 * Rational number [num, den] that the p-adic number represents.
 * @customfunction TO_RATIONAL
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless row [num, den]; large integers are digit text.
 */
export function to_rational(x: Row): Row {
  return call(() => [
    F()
      .toRational(px(x))
      .map((n) => text(n)),
  ]);
}
/**
 * Mahler coefficients of a function given by its values at 0, 1, 2, and so on.
 * @customfunction MAHLER_COEFFICIENTS
 * @param values Dimensionless range, one p-adic row [p, val, unit, prec] per row.
 * @returns Dimensionless range, one p-adic row per coefficient.
 */
export function mahler_coefficients(values: Row): Row {
  return call(() => stack(F().mahlerCoefficients(padics(values))));
}
/**
 * Values of a function given by its Mahler coefficients.
 * @customfunction MAHLER_VALUES
 * @param coeffs Dimensionless range, one p-adic row [p, val, unit, prec] per row.
 * @returns Dimensionless range, one p-adic row per value.
 */
export function mahler_values(coeffs: Row): Row {
  return call(() => stack(F().mahlerValues(padics(coeffs))));
}
/**
 * Roots modulo p of an integer polynomial.
 * @customfunction ROOTS_MOD_P
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @returns Dimensionless column of roots from 0 to p-1.
 */
export function roots_mod_p(p: Num, coeffs: Row): Row {
  return call(() => column(F().rootsModP(prime(p), poly(coeffs))));
}
/**
 * Hensel lift of a simple root modulo p.
 * @customfunction HENSEL_LIFT
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @param a0 Dimensionless root modulo p, 0 to 2^64-1.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function hensel_lift(p: Num, coeffs: Row, a0: Num, prec: Num): Row {
  return call(() => toRow(F().henselLift(prime(p), u64(a0), small(prec), poly(coeffs))));
}
/**
 * Hensel lift of a root modulo p whose derivative may vanish to order k.
 * @customfunction HENSEL_LIFT_GENERAL
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @param a0 Dimensionless start value, 0 to 2^64-1.
 * @param k Dimensionless valuation of the derivative at a0, 0 to 62.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function hensel_lift_general(p: Num, coeffs: Row, a0: Num, k: Num, prec: Num): Row {
  return call(() =>
    toRow(F().henselLiftGeneral(prime(p), u64(a0), small(k, "k"), small(prec), poly(coeffs))),
  );
}
/**
 * All simple roots in the p-adic integers, lifted to the given precision.
 * @customfunction SIMPLE_ROOTS
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless range, one p-adic row [p, val, unit, prec] per root.
 */
export function simple_roots(p: Num, coeffs: Row, prec: Num): Row {
  return call(() => stack(F().simpleRoots(prime(p), small(prec), poly(coeffs))));
}
/**
 * Vertices of the Newton polygon of an integer polynomial.
 * @customfunction NEWTON_POLYGON
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @returns Dimensionless range, one row [degree, valuation] per vertex.
 */
export function newton_polygon(p: Num, coeffs: Row): Row {
  return call(() =>
    F()
      .newtonPolygon(prime(p), poly(coeffs))
      .map((v) => [v.degree, v.valuation]),
  );
}
/**
 * Valuations of the roots of an integer polynomial, as slopes of the Newton polygon.
 * @customfunction ROOT_VALUATIONS
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @returns Dimensionless range, one row [numerator, denominator, multiplicity] per slope.
 */
export function root_valuations(p: Num, coeffs: Row): Row {
  return call(() =>
    F()
      .rootValuations(prime(p), poly(coeffs))
      .map((v) => [text(v.numerator), text(v.denominator), v.multiplicity]),
  );
}
/**
 * All roots in the p-adic integers of an integer polynomial.
 * @customfunction ROOTS_IN_ZP
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless range, one p-adic row [p, val, unit, prec] per root.
 */
export function roots_in_zp(p: Num, coeffs: Row, prec: Num): Row {
  return call(() => stack(F().rootsInZp(prime(p), small(prec), poly(coeffs))));
}
/**
 * Square root of a p-adic number.
 * @customfunction SQRT
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function sqrt(x: Row): Row {
  return call(() => toRow(F().sqrt(px(x))));
}
/**
 * Test whether a p-adic number is a square.
 * @customfunction IS_SQUARE
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns TRUE when x is a square, else FALSE.
 */
export function is_square(x: Row): boolean {
  return call(() => F().isSquare(px(x)));
}
/**
 * Teichmuller representative of a residue.
 * @customfunction TEICHMULLER
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param a Dimensionless residue, 0 to 2^64-1.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function teichmuller(p: Num, a: Num, prec: Num): Row {
  return call(() => toRow(F().teichmuller(prime(p), u64(a), small(prec))));
}
/**
 * Hilbert symbol of two p-adic numbers.
 * @customfunction HILBERT_SYMBOL
 * @param a Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @param b Dimensionless nonzero p-adic row with the same prime as a.
 * @returns Dimensionless 1 or -1.
 */
export function hilbert_symbol(a: Row, b: Row): number {
  return call(() => F().hilbertSymbol(fromRow(a, "a"), fromRow(b, "b")));
}
/**
 * Square class representative of a nonzero p-adic number.
 * @customfunction SQUARE_CLASS
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Nonzero; at p=2, prec >= 3.
 * @returns Dimensionless class representative; large integers are digit text.
 */
export function square_class(x: Row): Num {
  return call(() => text(F().squareClass(px(x))));
}
/**
 * Iwasawa logarithm with log p = 0.
 * @customfunction LOG
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Nonzero.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function log(x: Row): Row {
  return call(() => toRow(F().log(px(x))));
}
/**
 * P-adic exponential on its convergence disc.
 * @customfunction EXP
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Valuation >= 1 for odd p, >= 2 for p=2.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function exp(x: Row): Row {
  return call(() => toRow(F().exp(px(x))));
}
/**
 * Principal factor of the unit part of a nonzero p-adic number.
 * @customfunction PRINCIPAL_UNIT
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Nonzero.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function principal_unit(x: Row): Row {
  return call(() => toRow(F().principalUnit(px(x))));
}
/**
 * Morita gamma on the p-adic integers, with capped precision.
 * @customfunction MORITA_GAMMA
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. p <= 2^20, val >= 0, absolute precision >= 1.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function morita_gamma(x: Row): Row {
  return call(() => toRow(F().moritaGamma(px(x))));
}
/**
 * Square class of the determinant of a diagonal quadratic form.
 * @customfunction FORM_DISCRIMINANT
 * @param diag Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2.
 * @returns Dimensionless determinant class; large integers are digit text.
 */
export function form_discriminant(diag: Row): Num {
  return call(() => text(F().formDiscriminant(padics(diag))));
}
/**
 * Product of Hilbert symbols over pairs of diagonal entries.
 * @customfunction HASSE_INVARIANT
 * @param diag Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2.
 * @returns Dimensionless 1 or -1.
 */
export function hasse_invariant(diag: Row): number {
  return call(() => F().hasseInvariant(padics(diag)));
}
/**
 * Test whether a diagonal quadratic form has a nonzero zero vector.
 * @customfunction IS_ISOTROPIC
 * @param diag Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2.
 * @returns TRUE for an isotropic form, else FALSE.
 */
export function is_isotropic(diag: Row): boolean {
  return call(() => F().isIsotropic(padics(diag)));
}
/**
 * Raise a principal unit to an integral p-adic exponent.
 * @customfunction UNIT_POWER
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Valuation zero; unit 1 mod p, or 1 mod 4 at p=2.
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Same prime as x; val >= 0.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function unit_power(x: Row, a: Row): Row {
  return call(() => toRow(F().unitPower(px(x), fromRow(a, "a"))));
}
/**
 * Unique principal-unit root of coprime order.
 * @customfunction PRINCIPAL_ROOT
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Principal unit: val=0, unit 1 mod p or 1 mod 4 at p=2.
 * @param n Dimensionless index, 1 to 2^64-1, coprime to p.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function principal_root(x: Row, n: Num): Row {
  return call(() => toRow(F().principalRoot(px(x), u64(n))));
}
/**
 * Test whether a nonzero p-adic number is an nth power.
 * @customfunction IS_NTH_POWER
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20.
 * @param n Dimensionless index, 1 to 2^64-1, coprime to p.
 * @returns TRUE for an nth power, else FALSE.
 */
export function is_nth_power(x: Row, n: Num): boolean {
  return call(() => F().isNthPower(px(x), u64(n)));
}
/**
 * An nth root with the input relative precision.
 * @customfunction NTH_ROOT
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20.
 * @param n Dimensionless index, 1 to 2^64-1, coprime to p.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function nth_root(x: Row, n: Num): Row {
  return call(() => toRow(F().nthRoot(px(x), u64(n))));
}
/**
 * Number of nth roots of unity in Q_p.
 * @customfunction NTH_ROOT_COUNT
 * @param p Dimensionless prime, 2 to 2^20.
 * @param n Dimensionless index, 1 to 2^64-1, coprime to p.
 * @returns Dimensionless root count; large integers are digit text.
 */
export function nth_root_count(p: Num, n: Num): Num {
  return call(() => text(F().nthRootCount(prime(p), u64(n))));
}
/**
 * Exponent of p in a nonzero integer.
 * @customfunction VALUATION
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param n Dimensionless nonzero integer, -2^127 to 2^127-1.
 * @returns Dimensionless nonnegative exponent.
 */
export function valuation(p: Num, n: Num): number {
  return call(() => F().valuation(prime(p), big(n)));
}
/**
 * P-adic valuation of an exact fraction.
 * @customfunction RATIONAL_VALUATION
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param num Dimensionless integer numerator, -2^127 to 2^127-1. Nonzero.
 * @param den Dimensionless nonzero integer denominator, -2^127 to 2^127-1.
 * @returns Dimensionless exponent.
 */
export function rational_valuation(p: Num, num: Num, den: Num): number {
  return call(() => F().rationalValuation(prime(p), big(num), big(den)));
}
/**
 * P-adic absolute value of an exact fraction.
 * @customfunction PADIC_ABS
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param num Dimensionless integer numerator, -2^127 to 2^127-1.
 * @param den Dimensionless nonzero integer denominator, -2^127 to 2^127-1.
 * @returns Dimensionless exact row [num, den]; large integers are digit text.
 */
export function padic_abs(p: Num, num: Num, den: Num): Row {
  return call(() => [F().padicAbs(prime(p), big(num), big(den)).map(text)]);
}
/**
 * Exponent of p in n!.
 * @customfunction FACTORIAL_VALUATION
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param n Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.
 * @returns Dimensionless nonnegative exponent; large integers are digit text.
 */
export function factorial_valuation(p: Num, n: Num): Num {
  return call(() => text(F().factorialValuation(prime(p), u64(n))));
}
/**
 * Exponent of p in C(n, k).
 * @customfunction BINOMIAL_VALUATION
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param n Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.
 * @param k Dimensionless whole number, 0 <= k <= n.
 * @returns Dimensionless nonnegative exponent; large integers are digit text.
 */
export function binomial_valuation(p: Num, n: Num, k: Num): Num {
  return call(() => text(F().binomialValuation(prime(p), u64(n), u64(k))));
}
/**
 * Unit part of n! at valuation zero.
 * @customfunction FACTORIAL_UNIT
 * @param p Dimensionless prime, 2 to 2^20.
 * @param n Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.
 * @param prec Dimensionless relative precision, 1 to 20 with p^prec <= 2^20.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function factorial_unit(p: Num, n: Num, prec: Num): Row {
  return call(() => toRow(F().factorialUnit(prime(p), u64(n), small(prec))));
}
/**
 * Factorial n! with relative precision prec.
 * @customfunction FACTORIAL_PADIC
 * @param p Dimensionless prime, 2 to 2^20.
 * @param n Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.
 * @param prec Dimensionless relative precision, 1 to 20 with p^prec <= 2^20.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function factorial_padic(p: Num, n: Num, prec: Num): Row {
  return call(() => toRow(F().factorialPadic(prime(p), u64(n), small(prec))));
}
/**
 * Binomial coefficient C(n, k) with relative precision prec.
 * @customfunction BINOMIAL_PADIC
 * @param p Dimensionless prime, 2 to 2^20.
 * @param n Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.
 * @param k Dimensionless whole number, 0 <= k <= n.
 * @param prec Dimensionless relative precision, 1 to 20 with p^prec <= 2^20.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function binomial_padic(p: Num, n: Num, k: Num, prec: Num): Row {
  return call(() => toRow(F().binomialPadic(prime(p), u64(n), u64(k), small(prec))));
}
/**
 * Reserved wrapper constructor; reports an Excel error.
 * @customfunction NEW
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param val Dimensionless valuation, |val| <= 2^30.
 * @param unit Dimensionless unit, 0 to 2^64-1.
 * @param prec Dimensionless precision, 0 to 62.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function new_value(p: Num, val: Num, unit: Num, prec: Num): Row {
  return call(() =>
    toRow(F().call("new", [prime(p), val30(val), u64(unit), small(prec)]) as Padic),
  );
}
/**
 * Reserved wrapper zero constructor; reports an Excel error.
 * @customfunction ZERO
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param abs_prec Dimensionless absolute precision, |abs_prec| <= 2^30.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function zero(p: Num, abs_prec: Num): Row {
  return call(() => toRow(F().zero(prime(p), val30(abs_prec))));
}
export { new_value as new };
