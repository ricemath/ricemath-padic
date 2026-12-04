import { call, engine, fromRow, toRow } from "./engine.ts";
import type { Row } from "./engine.ts";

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
