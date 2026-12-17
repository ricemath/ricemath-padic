# R wrappers over the C library of ricemath-padic.
# A p-adic value is a character vector c(p, val, unit, prec): p^val * unit + O(p^(val + prec)).
# Numbers above 2^53 are given and returned as text, so no digit is lost.

#' Make a p-adic value.
#' @param p A prime.
#' @param val The valuation.
#' @param unit The unit part, not divisible by p.
#' @param prec The relative precision, in digits.
#' @return A character vector of 4 items: p, val, unit, prec.
#' @export
padic_new <- function(p, val, unit, prec) .Call(C_new, p, val, unit, prec)

#' Make the zero known modulo p^absolute_precision.
#' @param p A prime.
#' @param absolute_precision The absolute precision.
#' @return A p-adic value.
#' @export
padic_zero <- function(p, absolute_precision) .Call(C_zero, p, absolute_precision)

#' Add, subtract, multiply or divide two p-adic values.
#' @param a,b P-adic values of the same prime.
#' @return A p-adic value.
#' @export
padic_add <- function(a, b) .Call(C_binary, "add", a, b)
#' @rdname padic_add
#' @export
padic_sub <- function(a, b) .Call(C_binary, "sub", a, b)
#' @rdname padic_add
#' @export
padic_mul <- function(a, b) .Call(C_binary, "mul", a, b)
#' @rdname padic_add
#' @export
padic_div <- function(a, b) .Call(C_binary, "div", a, b)

#' Negate, invert, take the logarithm, exponential, Morita gamma or square root of a value.
#' @param x A p-adic value.
#' @return A p-adic value.
#' @export
padic_neg <- function(x) .Call(C_unary, "neg", x)
#' @rdname padic_neg
#' @export
padic_inverse <- function(x) .Call(C_unary, "inverse", x)
#' @rdname padic_neg
#' @export
padic_log <- function(x) .Call(C_unary, "log", x)
#' @rdname padic_neg
#' @export
padic_exp <- function(x) .Call(C_unary, "exp", x)
#' @rdname padic_neg
#' @export
padic_morita_gamma <- function(x) .Call(C_unary, "morita_gamma", x)
#' @rdname padic_neg
#' @export
padic_sqrt <- function(x) .Call(C_unary, "sqrt", x)

#' Raise a value to a whole power.
#' @param x A p-adic value.
#' @param e A whole number.
#' @return A p-adic value.
#' @export
padic_pow <- function(x, e) .Call(C_pow, x, e)

#' Tell whether a value is a square.
#' @param x A p-adic value.
#' @return TRUE or FALSE.
#' @export
padic_is_square <- function(x) .Call(C_is_square, x)

#' Teichmuller representative of a residue.
#' @param p A prime.
#' @param a The residue.
#' @param prec The precision in digits.
#' @return A p-adic value.
#' @export
padic_teichmuller <- function(p, a, prec) .Call(C_teichmuller, p, a, prec)

#' Make a p-adic value from a whole number.
#' @param p A prime.
#' @param n A whole number (a number or decimal text).
#' @param prec The precision in digits.
#' @return A p-adic value.
#' @export
padic_from_integer <- function(p, n, prec) .Call(C_from_integer, p, n, prec)

#' Make a p-adic value from a fraction.
#' @param p A prime.
#' @param num,den Numerator and denominator (numbers or decimal text).
#' @param prec The precision in digits.
#' @return A p-adic value.
#' @export
padic_from_rational <- function(p, num, den, prec) .Call(C_from_rational, p, num, den, prec)

#' Valuation of a whole number.
#' @param p A prime.
#' @param n A whole number.
#' @return The valuation, as a number.
#' @export
padic_valuation <- function(p, n) .Call(C_valuation, p, n)

#' Valuation of a fraction.
#' @param p A prime.
#' @param num,den Numerator and denominator.
#' @return The valuation, as a number.
#' @export
padic_rational_valuation <- function(p, num, den) .Call(C_rational_valuation, p, num, den)

#' Valuation of a factorial.
#' @param p A prime.
#' @param n A whole number.
#' @return The valuation, as decimal text.
#' @export
padic_factorial_valuation <- function(p, n) .Call(C_factorial_valuation, p, n)

#' Valuation of a binomial coefficient.
#' @param p A prime.
#' @param n,k Whole numbers.
#' @return The valuation, as decimal text.
#' @export
padic_binomial_valuation <- function(p, n, k) .Call(C_binomial_valuation, p, n, k)

#' The p-adic absolute value of a fraction.
#' @param p A prime.
#' @param num,den Numerator and denominator.
#' @return Text of length 2: numerator and denominator of the result.
#' @export
padic_abs <- function(p, num, den) .Call(C_abs, p, num, den)

#' The digits of a value, lowest first.
#' @param x A p-adic value.
#' @return Decimal text, one item for each digit.
#' @export
padic_digits <- function(x) .Call(C_digits, x)

#' Make a value from its digits.
#' @param p A prime.
#' @param val The valuation.
#' @param digits The digits, lowest first.
#' @return A p-adic value.
#' @export
padic_from_digits <- function(p, val, digits) .Call(C_from_digits, p, val, digits)

#' The fraction a value stands for.
#' @param x A p-adic value.
#' @return Text of length 2: numerator and denominator.
#' @export
padic_to_rational <- function(x) .Call(C_to_rational, x)

#' Roots of a polynomial modulo p.
#' @param p A prime.
#' @param coeffs The coefficients from x^0 up.
#' @return Decimal text, one item for each root.
#' @export
padic_roots_mod_p <- function(p, coeffs) .Call(C_roots_mod_p, p, coeffs)

#' Lift a simple root modulo p by Hensel's method.
#' @param p A prime.
#' @param coeffs The coefficients from x^0 up.
#' @param a0 The root modulo p.
#' @param prec The precision in digits.
#' @return A p-adic value.
#' @export
padic_hensel_lift <- function(p, coeffs, a0, prec) .Call(C_hensel_lift, p, coeffs, a0, prec)

#' All simple roots in Zp of a polynomial.
#' @param p A prime.
#' @param coeffs The coefficients from x^0 up.
#' @param prec The precision in digits.
#' @return A list of p-adic values.
#' @export
padic_simple_roots <- function(p, coeffs, prec) .Call(C_simple_roots, p, coeffs, prec)

#' Version of the C library.
#' @return Text.
#' @export
padic_version <- function() .Call(C_version)

#' Kind of an error code (1 to 5).
#' @param code An error code.
#' @return The kind, a number.
#' @export
padic_error_kind <- function(code) .Call(C_error_kind, code)

#' Name of the kind of an error code.
#' @param code An error code.
#' @return Text such as "invalid_input".
#' @export
padic_error_kind_name <- function(code) .Call(C_error_kind_name, code)
