#ifndef XLL_SHAPES
#define XLL_SHAPES
#define BINARY_META BINARY_TYPE, BINARY_ARGS
#define UNARY_META UNARY_TYPE, UNARY_ARGS
#define S2_META "QQB$", "arg1,arg2"
#define S3_META "QBBB$", "arg1,arg2,arg3"
#define S4_META "QBBBB$", "arg1,arg2,arg3,arg4"
#define S5_META "QQ$", "arg1"
#define S6_META "QBBQ$", "arg1,arg2,arg3"
#define S7_META "QQ$", "arg1"
#define S8_META "QQ$", "arg1"
#define S9_META "QBQ$", "arg1,arg2"
#define S10_META "QBQBB$", "arg1,arg2,arg3,arg4"
#define S11_META "QBQBBB$", "arg1,arg2,arg3,arg4,arg5"
#define S12_META "QBQB$", "arg1,arg2,arg3"
#define S13_META "QBQ$", "arg1,arg2"
#define S14_META "QBQ$", "arg1,arg2"
#define S15_META "QQ$", "arg1"
#define S16_META "QBBB$", "arg1,arg2,arg3"
#define S17_META "QQQ$", "arg1,arg2"
#define S18_META "QQ$", "arg1"
#define S19_META "QQ$", "arg1"
#define S20_META "QQ$", "arg1"
#define S21_META "QQB$", "arg1,arg2"
#define S22_META "QBB$", "arg1,arg2"
#define S23_META "QQB$", "arg1,arg2"
#define S24_META "QBB$", "arg1,arg2"
#define S25_META "QBBB$", "arg1,arg2,arg3"
#define S26_META "QBBB$", "arg1,arg2,arg3"
#define S27_META "QBBB$", "arg1,arg2,arg3"
#define S28_META "QBBBB$", "arg1,arg2,arg3,arg4"
#define S29_META "QBBBB$", "p,val,unit,prec"
#define S30_META "QBB$", "p,absolute_precision"
#define S31_META "Q$", ""
#endif
/* C export, Excel id, argument shape, help (dimensionless normal-form units). */
UDF(add, ADD, BINARY, "add; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(sub, SUB, BINARY, "sub; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(neg, NEG, UNARY, "neg; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(mul, MUL, BINARY, "mul; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(div, DIV, BINARY, "div; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(inverse, INVERSE, UNARY, "inverse; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(pow, POW, S2, "pow; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(from_integer, FROM_INTEGER, S3, "from integer; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(from_rational, FROM_RATIONAL, S4, "from rational; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(digits, DIGITS, S5, "digits; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(from_digits, FROM_DIGITS, S6, "from digits; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(to_rational, TO_RATIONAL, S7, "to rational; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(mahler_coefficients, MAHLER_COEFFICIENTS, S8, "mahler coefficients; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(mahler_values, MAHLER_VALUES, S8, "mahler values; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(roots_mod_p, ROOTS_MOD_P, S9, "roots mod p; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(hensel_lift, HENSEL_LIFT, S10, "hensel lift; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(hensel_lift_general, HENSEL_LIFT_GENERAL, S11, "hensel lift general; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(simple_roots, SIMPLE_ROOTS, S12, "simple roots; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(newton_polygon, NEWTON_POLYGON, S13, "newton polygon; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(root_valuations, ROOT_VALUATIONS, S14, "root valuations; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(roots_in_zp, ROOTS_IN_ZP, S12, "roots in zp; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(sqrt, SQRT, UNARY, "sqrt; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(is_square, IS_SQUARE, S15, "is square; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(teichmuller, TEICHMULLER, S16, "teichmuller; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(hilbert_symbol, HILBERT_SYMBOL, S17, "hilbert symbol; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(square_class, SQUARE_CLASS, S18, "square class; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(form_discriminant, FORM_DISCRIMINANT, S19, "form discriminant; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(hasse_invariant, HASSE_INVARIANT, S20, "hasse invariant; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(is_isotropic, IS_ISOTROPIC, S20, "is isotropic; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(log, LOG, UNARY, "log; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(exp, EXP, UNARY, "exp; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(principal_unit, PRINCIPAL_UNIT, UNARY, "principal unit; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(unit_power, UNIT_POWER, BINARY, "unit power; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(principal_root, PRINCIPAL_ROOT, S21, "principal root; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(nth_root_count, NTH_ROOT_COUNT, S22, "nth root count; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(is_nth_power, IS_NTH_POWER, S23, "is nth power; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(nth_root, NTH_ROOT, S21, "nth root; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(valuation, VALUATION, S24, "valuation; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(rational_valuation, RATIONAL_VALUATION, S25, "rational valuation; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(factorial_valuation, FACTORIAL_VALUATION, S22, "factorial valuation; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(binomial_valuation, BINOMIAL_VALUATION, S26, "binomial valuation; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(padic_abs, PADIC_ABS, S27, "padic abs; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(morita_gamma, MORITA_GAMMA, UNARY, "morita gamma; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(factorial_unit, FACTORIAL_UNIT, S16, "factorial unit; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(factorial_padic, FACTORIAL_PADIC, S16, "factorial padic; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(binomial_padic, BINOMIAL_PADIC, S28, "binomial padic; dimensionless integers or normal-form rows [p, val, unit, prec].")
UDF(new, NEW, S29, "Construct a dimensionless normal-form row from p, val, unit, prec.")
UDF(zero, ZERO, S30, "Construct zero at dimensionless absolute precision for prime p.")
UDF(version, VERSION, S31, "Return the C library version as text; no arguments.")
