import { call, engine, fromRow, toRow } from "./engine.ts";
import type { Row } from "./engine.ts";
import { PadicError } from "../../wasm/js/padic.js";
import type { Padic } from "../../wasm/js/padic.js";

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
function prime(value: Num, input = "p"): bigint {
  return whole(value, input, 2n, U64);
}
function small(value: Num, input: string, max = 62): number {
  return Number(whole(value, input, 0n, BigInt(max)));
}
function cells(range: Row, input: string, min: bigint, max: bigint): bigint[] {
  return range.flat().map((cell): bigint => whole(cell, input, min, max));
}
function padics(range: Row, input: string): Padic[] {
  return range.map((row): Padic => fromRow([row], input));
}
function text(n: bigint): Num {
  return n > BigInt(Number.MAX_SAFE_INTEGER) || n < -BigInt(Number.MAX_SAFE_INTEGER)
    ? n.toString()
    : Number(n);
}
function column(values: readonly bigint[]): Row {
  return values.map((n): Num[] => [text(n)]);
}
function stack(values: readonly Padic[]): Row {
  return values.flatMap((x): Row => toRow(x));
}

/**
 * Quotient known to the smaller relative precision.
 * @customfunction DIV
 * @param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.
 * @param b Dimensionless nonzero p-adic row with the same prime and bounds as a.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function div(a: Row, b: Row): Row {
  return call(() => toRow(engine().f64.div(fromRow(a, "a"), fromRow(b, "b"))));
}
/**
 * Multiplicative inverse of a nonzero p-adic number.
 * @customfunction INVERSE
 * @param x Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function inverse(x: Row): Row {
  return call(() => toRow(engine().f64.inverse(fromRow(x, "x"))));
}
/**
 * Integer power of a p-adic number.
 * @customfunction POW
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @param e Dimensionless whole exponent, -2^63 to 2^63-1.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function pow(x: Row, e: Num): Row {
  return call(() => toRow(engine().f64.pow(fromRow(x, "x"), whole(e, "e", -I64, I64 - 1n))));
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
  return call(() =>
    toRow(
      engine().f64.fromInteger(prime(p), whole(n, "n", -I128, I128 - 1n), small(prec, "prec")),
    ),
  );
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
  return call(() =>
    toRow(
      engine().f64.fromRational(
        prime(p),
        whole(num, "num", -I128, I128 - 1n),
        whole(den, "den", -I128, I128 - 1n),
        small(prec, "prec"),
      ),
    ),
  );
}
/**
 * Digits of a p-adic number, lowest first.
 * @customfunction DIGITS
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless column of digits from 0 to p-1.
 */
export function digits(x: Row): Row {
  return call(() => column(engine().f64.digits(fromRow(x, "x"))));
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
  return call(() =>
    toRow(
      engine().f64.fromDigits(
        prime(p),
        Number(whole(val, "val", -(1n << 30n), 1n << 30n)),
        cells(digits, "digits", 0n, U64),
      ),
    ),
  );
}
/**
 * Rational number [num, den] that the p-adic number represents.
 * @customfunction TO_RATIONAL
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless row [num, den]; large integers are digit text.
 */
export function to_rational(x: Row): Row {
  return call(() => {
    const [num, den] = engine().f64.toRational(fromRow(x, "x"));
    return [[text(num), text(den)]];
  });
}
/**
 * Mahler coefficients of a function given by its values at 0, 1, 2, and so on.
 * @customfunction MAHLER_COEFFICIENTS
 * @param values Dimensionless range, one p-adic row [p, val, unit, prec] per row.
 * @returns Dimensionless range, one p-adic row per coefficient.
 */
export function mahler_coefficients(values: Row): Row {
  return call(() => stack(engine().f64.mahlerCoefficients(padics(values, "values"))));
}
/**
 * Values of a function given by its Mahler coefficients.
 * @customfunction MAHLER_VALUES
 * @param coeffs Dimensionless range, one p-adic row [p, val, unit, prec] per row.
 * @returns Dimensionless range, one p-adic row per value.
 */
export function mahler_values(coeffs: Row): Row {
  return call(() => stack(engine().f64.mahlerValues(padics(coeffs, "coeffs"))));
}
/**
 * Roots modulo p of an integer polynomial.
 * @customfunction ROOTS_MOD_P
 * @param p Dimensionless prime, 2 to 2^64-1.
 * @param coeffs Dimensionless range of whole coefficients, lowest degree first.
 * @returns Dimensionless column of roots from 0 to p-1.
 */
export function roots_mod_p(p: Num, coeffs: Row): Row {
  return call(() => column(engine().f64.rootsModP(prime(p), cells(coeffs, "coeffs", -I64, I64 - 1n))));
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
  return call(() =>
    toRow(
      engine().f64.henselLift(
        prime(p),
        whole(a0, "a0", 0n, U64),
        small(prec, "prec"),
        cells(coeffs, "coeffs", -I64, I64 - 1n),
      ),
    ),
  );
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
    toRow(
      engine().f64.henselLiftGeneral(
        prime(p),
        whole(a0, "a0", 0n, U64),
        small(k, "k"),
        small(prec, "prec"),
        cells(coeffs, "coeffs", -I64, I64 - 1n),
      ),
    ),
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
  return call(() =>
    stack(
      engine().f64.simpleRoots(
        prime(p),
        small(prec, "prec"),
        cells(coeffs, "coeffs", -I64, I64 - 1n),
      ),
    ),
  );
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
    engine()
      .f64.newtonPolygon(prime(p), cells(coeffs, "coeffs", -I64, I64 - 1n))
      .map((v): Num[] => [v.degree, v.valuation]),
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
    engine()
      .f64.rootValuations(prime(p), cells(coeffs, "coeffs", -I64, I64 - 1n))
      .map((v): Num[] => [text(v.numerator), text(v.denominator), v.multiplicity]),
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
  return call(() =>
    stack(
      engine().f64.rootsInZp(
        prime(p),
        small(prec, "prec"),
        cells(coeffs, "coeffs", -I64, I64 - 1n),
      ),
    ),
  );
}
/**
 * Square root of a p-adic number.
 * @customfunction SQRT
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns Dimensionless p-adic row [p, val, unit, prec]; large integers are digit text.
 */
export function sqrt(x: Row): Row {
  return call(() => toRow(engine().f64.sqrt(fromRow(x, "x"))));
}
/**
 * Test whether a p-adic number is a square.
 * @customfunction IS_SQUARE
 * @param x Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @returns TRUE when x is a square, else FALSE.
 */
export function is_square(x: Row): boolean {
  return call(() => engine().f64.isSquare(fromRow(x, "x")));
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
  return call(() =>
    toRow(engine().f64.teichmuller(prime(p), whole(a, "a", 0n, U64), small(prec, "prec"))),
  );
}
/**
 * Hilbert symbol of two p-adic numbers.
 * @customfunction HILBERT_SYMBOL
 * @param a Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30.
 * @param b Dimensionless nonzero p-adic row with the same prime as a.
 * @returns Dimensionless 1 or -1.
 */
export function hilbert_symbol(a: Row, b: Row): number {
  return call(() => engine().f64.hilbertSymbol(fromRow(a, "a"), fromRow(b, "b")));
}
