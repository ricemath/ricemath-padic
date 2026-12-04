import { load } from "../../wasm/js/padic.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as fn from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare namespace CustomFunctions {
  function associate(id: string, fn: unknown): void;
  const ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
  class Error {
    constructor(code: string, message: string);
  }
}
export const functions = {
  ADD: fn.add,
  SUB: fn.sub,
  NEG: fn.neg,
  MUL: fn.mul,
  DIV: fn.div,
  INVERSE: fn.inverse,
  POW: fn.pow,
  FROM_INTEGER: fn.from_integer,
  FROM_RATIONAL: fn.from_rational,
  DIGITS: fn.digits,
  FROM_DIGITS: fn.from_digits,
  TO_RATIONAL: fn.to_rational,
  MAHLER_COEFFICIENTS: fn.mahler_coefficients,
  MAHLER_VALUES: fn.mahler_values,
  ROOTS_MOD_P: fn.roots_mod_p,
  HENSEL_LIFT: fn.hensel_lift,
  HENSEL_LIFT_GENERAL: fn.hensel_lift_general,
  SIMPLE_ROOTS: fn.simple_roots,
  NEWTON_POLYGON: fn.newton_polygon,
  ROOT_VALUATIONS: fn.root_valuations,
  ROOTS_IN_ZP: fn.roots_in_zp,
  SQRT: fn.sqrt,
  IS_SQUARE: fn.is_square,
  TEICHMULLER: fn.teichmuller,
  HILBERT_SYMBOL: fn.hilbert_symbol,
  SQUARE_CLASS: fn.square_class,
  LOG: fn.log,
  EXP: fn.exp,
  PRINCIPAL_UNIT: fn.principal_unit,
  MORITA_GAMMA: fn.morita_gamma,
  FORM_DISCRIMINANT: fn.form_discriminant,
  HASSE_INVARIANT: fn.hasse_invariant,
  IS_ISOTROPIC: fn.is_isotropic,
  UNIT_POWER: fn.unit_power,
  PRINCIPAL_ROOT: fn.principal_root,
  IS_NTH_POWER: fn.is_nth_power,
  NTH_ROOT: fn.nth_root,
  NTH_ROOT_COUNT: fn.nth_root_count,
  VALUATION: fn.valuation,
  RATIONAL_VALUATION: fn.rational_valuation,
  PADIC_ABS: fn.padic_abs,
  FACTORIAL_VALUATION: fn.factorial_valuation,
  BINOMIAL_VALUATION: fn.binomial_valuation,
  FACTORIAL_UNIT: fn.factorial_unit,
  FACTORIAL_PADIC: fn.factorial_padic,
  BINOMIAL_PADIC: fn.binomial_padic,
  NEW: fn.new_value,
  ZERO: fn.zero,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./padic.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${response.status}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(functions)) CustomFunctions.associate(id, fn);
});
