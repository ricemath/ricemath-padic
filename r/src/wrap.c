/* .Call wrappers over the C library of ricemath-padic (capi/include/ricemath_padic.h).
 * A p-adic value is a character vector c(p, val, unit, prec): the 64-bit parts travel as text.
 * Large integers (128 bit) travel as decimal text. A library error becomes an R error. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_padic.h"

typedef int32_t (*unary_fn)(const rm_padic_value *, rm_padic_value *, rm_padic_error_detail *);
typedef int32_t (*binary_fn)(const rm_padic_value *, const rm_padic_value *, rm_padic_value *,
                             rm_padic_error_detail *);

static void check(int32_t code, const rm_padic_error_detail *d)
{
    if (code != 0) {
        error("%s (code %d): %s: %s", rm_padic_error_kind_name(code), (int)code, d->field, d->reason);
    }
}

static uint64_t u64(SEXP x)
{
    if (TYPEOF(x) == STRSXP && XLENGTH(x) == 1) {
        return strtoull(CHAR(STRING_ELT(x, 0)), NULL, 10);
    }
    double v = asReal(x);
    if (!(v >= 0 && v < 18446744073709551616.0)) {
        error("invalid_input: an unsigned number is needed");
    }
    return (uint64_t)v;
}

static int64_t i64(SEXP x)
{
    if (TYPEOF(x) == STRSXP && XLENGTH(x) == 1) {
        return strtoll(CHAR(STRING_ELT(x, 0)), NULL, 10);
    }
    double v = asReal(x);
    if (!(v >= -9223372036854775808.0 && v < 9223372036854775808.0)) {
        error("invalid_input: a whole number is needed");
    }
    return (int64_t)v;
}

static uint32_t u32(SEXP x)
{
    uint64_t v = u64(x);
    if (v > UINT32_MAX) {
        error("invalid_input: number too large");
    }
    return (uint32_t)v;
}

static int32_t i32(SEXP x)
{
    int64_t v = i64(x);
    if (v < INT32_MIN || v > INT32_MAX) {
        error("invalid_input: number out of range");
    }
    return (int32_t)v;
}

static rm_padic_int128 i128(SEXP x)
{
    if (TYPEOF(x) != STRSXP || XLENGTH(x) != 1) {
        return rm_padic_int128_from_i64(i64(x));
    }
    const char *s = CHAR(STRING_ELT(x, 0));
    int neg = (*s == '-');
    unsigned __int128 acc = 0;
    if (*s == '-' || *s == '+') {
        s++;
    }
    if (*s == '\0') {
        error("invalid_input: bad integer text");
    }
    for (; *s; s++) {
        if (*s < '0' || *s > '9' || acc > (~(unsigned __int128)0) / 10 - 1) {
            error("invalid_input: bad integer text");
        }
        acc = acc * 10 + (unsigned)(*s - '0');
    }
    if (neg) {
        acc = ~acc + 1;
    }
    rm_padic_int128 n = { (uint64_t)acc, (uint64_t)(acc >> 64) };
    return n;
}

static SEXP text128(const rm_padic_int128 *n, int is_signed)
{
    unsigned __int128 v = ((unsigned __int128)n->hi << 64) | n->lo;
    int neg = is_signed && (n->hi >> 63);
    char buf[48];
    int pos = 47;
    buf[pos] = '\0';
    if (neg) {
        v = ~v + 1;
    }
    do {
        buf[--pos] = (char)('0' + (int)(v % 10));
        v /= 10;
    } while (v != 0);
    if (neg) {
        buf[--pos] = '-';
    }
    return mkString(buf + pos);
}

static rm_padic_value value_in(SEXP x)
{
    if (TYPEOF(x) != STRSXP || XLENGTH(x) != 4) {
        error("invalid_input: a p-adic value is a character vector of 4 items");
    }
    rm_padic_value v;
    v.p = strtoull(CHAR(STRING_ELT(x, 0)), NULL, 10);
    v.val = (int32_t)strtol(CHAR(STRING_ELT(x, 1)), NULL, 10);
    v.unit = strtoull(CHAR(STRING_ELT(x, 2)), NULL, 10);
    v.prec = (uint32_t)strtoul(CHAR(STRING_ELT(x, 3)), NULL, 10);
    return v;
}

static SEXP value_out(const rm_padic_value *v)
{
    char b[4][32];
    snprintf(b[0], sizeof b[0], "%llu", (unsigned long long)v->p);
    snprintf(b[1], sizeof b[1], "%d", (int)v->val);
    snprintf(b[2], sizeof b[2], "%llu", (unsigned long long)v->unit);
    snprintf(b[3], sizeof b[3], "%u", (unsigned)v->prec);
    SEXP r = PROTECT(allocVector(STRSXP, 4));
    for (int i = 0; i < 4; i++) {
        SET_STRING_ELT(r, i, mkChar(b[i]));
    }
    UNPROTECT(1);
    return r;
}

static SEXP u64_text(uint64_t v)
{
    char b[32];
    snprintf(b, sizeof b, "%llu", (unsigned long long)v);
    return mkString(b);
}

static SEXP u64_vector(const uint64_t *v, size_t n)
{
    SEXP r = PROTECT(allocVector(STRSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        char b[32];
        snprintf(b, sizeof b, "%llu", (unsigned long long)v[i]);
        SET_STRING_ELT(r, (R_xlen_t)i, mkChar(b));
    }
    UNPROTECT(1);
    return r;
}

static int64_t *coeffs_in(SEXP x, size_t *n)
{
    R_xlen_t len = XLENGTH(x);
    int64_t *c = (int64_t *)R_alloc((size_t)len + 1, sizeof(int64_t));
    for (R_xlen_t i = 0; i < len; i++) {
        c[i] = (TYPEOF(x) == STRSXP) ? i64(ScalarString(STRING_ELT(x, i))) : i64(ScalarReal(REAL(coerceVector(x, REALSXP))[i]));
    }
    *n = (size_t)len;
    return c;
}

static const struct { const char *name; unary_fn fn; } UNARY[] = {
    {"neg", rm_padic_neg}, {"inverse", rm_padic_inverse}, {"log", rm_padic_log},
    {"exp", rm_padic_exp}, {"morita_gamma", rm_padic_morita_gamma}, {"sqrt", rm_padic_sqrt},
};
static const struct { const char *name; binary_fn fn; } BINARY[] = {
    {"add", rm_padic_add}, {"sub", rm_padic_sub}, {"mul", rm_padic_mul}, {"div", rm_padic_div},
};

static const char *name_in(SEXP s)
{
    if (TYPEOF(s) != STRSXP || XLENGTH(s) != 1) {
        error("invalid_input: a function name is needed");
    }
    return CHAR(STRING_ELT(s, 0));
}

SEXP rm_unary(SEXP name, SEXP x)
{
    const char *n = name_in(name);
    for (size_t i = 0; i < sizeof UNARY / sizeof UNARY[0]; i++) {
        if (strcmp(UNARY[i].name, n) == 0) {
            rm_padic_value a = value_in(x), out;
            rm_padic_error_detail d;
            check(UNARY[i].fn(&a, &out, &d), &d);
            return value_out(&out);
        }
    }
    error("invalid_input: unknown function");
}

SEXP rm_binary(SEXP name, SEXP x, SEXP y)
{
    const char *n = name_in(name);
    for (size_t i = 0; i < sizeof BINARY / sizeof BINARY[0]; i++) {
        if (strcmp(BINARY[i].name, n) == 0) {
            rm_padic_value a = value_in(x), b = value_in(y), out;
            rm_padic_error_detail d;
            check(BINARY[i].fn(&a, &b, &out, &d), &d);
            return value_out(&out);
        }
    }
    error("invalid_input: unknown function");
}

SEXP rm_pow(SEXP x, SEXP e)
{
    rm_padic_value a = value_in(x), out;
    rm_padic_error_detail d;
    check(rm_padic_pow(&a, i64(e), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_is_square(SEXP x)
{
    rm_padic_value a = value_in(x);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_is_square(&a, &out, &d), &d);
    return ScalarLogical(out != 0);
}

SEXP rm_new(SEXP p, SEXP val, SEXP unit, SEXP prec)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_new(u64(p), i32(val), u64(unit), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_zero(SEXP p, SEXP absolute_precision)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_zero(u64(p), i32(absolute_precision), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_teich(SEXP p, SEXP a, SEXP prec)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_teichmuller(u64(p), u64(a), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_from_integer(SEXP p, SEXP n, SEXP prec)
{
    rm_padic_int128 k = i128(n);
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_from_integer(u64(p), &k, u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_from_rational(SEXP p, SEXP num, SEXP den, SEXP prec)
{
    rm_padic_int128 a = i128(num), b = i128(den);
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_from_rational(u64(p), &a, &b, u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_valuation(SEXP p, SEXP n)
{
    rm_padic_int128 k = i128(n);
    uint32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_valuation(u64(p), &k, &out, &d), &d);
    return ScalarReal((double)out);
}

SEXP rm_rational_valuation(SEXP p, SEXP num, SEXP den)
{
    rm_padic_int128 a = i128(num), b = i128(den);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_rational_valuation(u64(p), &a, &b, &out, &d), &d);
    return ScalarReal((double)out);
}

SEXP rm_factorial_valuation(SEXP p, SEXP n)
{
    uint64_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_factorial_valuation(u64(p), u64(n), &out, &d), &d);
    return u64_text(out);
}

SEXP rm_binomial_valuation(SEXP p, SEXP n, SEXP k)
{
    uint64_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_binomial_valuation(u64(p), u64(n), u64(k), &out, &d), &d);
    return u64_text(out);
}

SEXP rm_abs(SEXP p, SEXP num, SEXP den)
{
    rm_padic_int128 a = i128(num), b = i128(den), on, od;
    rm_padic_error_detail d;
    check(rm_padic_padic_abs(u64(p), &a, &b, &on, &od, &d), &d);
    SEXP r = PROTECT(allocVector(STRSXP, 2));
    SET_STRING_ELT(r, 0, STRING_ELT(text128(&on, 0), 0));
    SET_STRING_ELT(r, 1, STRING_ELT(text128(&od, 0), 0));
    UNPROTECT(1);
    return r;
}

SEXP rm_digits(SEXP x)
{
    rm_padic_value a = value_in(x);
    size_t cap = (size_t)a.prec + 8, count = 0;
    uint64_t *buf = (uint64_t *)R_alloc(cap, sizeof(uint64_t));
    rm_padic_error_detail d;
    check(rm_padic_digits(&a, buf, cap, &count, &d), &d);
    return u64_vector(buf, count);
}

SEXP rm_from_digits(SEXP p, SEXP val, SEXP digits)
{
    R_xlen_t n = XLENGTH(digits);
    uint64_t *buf = (uint64_t *)R_alloc((size_t)n + 1, sizeof(uint64_t));
    for (R_xlen_t i = 0; i < n; i++) {
        buf[i] = (TYPEOF(digits) == STRSXP) ? u64(ScalarString(STRING_ELT(digits, i)))
                                            : u64(ScalarReal(REAL(coerceVector(digits, REALSXP))[i]));
    }
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_from_digits(u64(p), i32(val), buf, (size_t)n, &out, &d), &d);
    return value_out(&out);
}

SEXP rm_to_rational(SEXP x)
{
    rm_padic_value a = value_in(x);
    rm_padic_int128 on, od;
    rm_padic_error_detail d;
    check(rm_padic_to_rational(&a, &on, &od, &d), &d);
    SEXP r = PROTECT(allocVector(STRSXP, 2));
    SET_STRING_ELT(r, 0, STRING_ELT(text128(&on, 1), 0));
    SET_STRING_ELT(r, 1, STRING_ELT(text128(&od, 1), 0));
    UNPROTECT(1);
    return r;
}

SEXP rm_roots_mod_p(SEXP p, SEXP coeffs)
{
    size_t n, count = 0;
    int64_t *c = coeffs_in(coeffs, &n);
    /* the library asks for room for the degree; there is no more than that many roots */
    size_t cap = n + 1;
    uint64_t *buf = (uint64_t *)R_alloc(cap, sizeof(uint64_t));
    rm_padic_error_detail d;
    check(rm_padic_roots_mod_p(u64(p), c, n, buf, cap, &count, &d), &d);
    return u64_vector(buf, count);
}

SEXP rm_hensel_lift(SEXP p, SEXP coeffs, SEXP a0, SEXP prec)
{
    size_t n;
    int64_t *c = coeffs_in(coeffs, &n);
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_hensel_lift(u64(p), c, n, u64(a0), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_simple_roots(SEXP p, SEXP coeffs, SEXP prec)
{
    size_t n, count = 0;
    int64_t *c = coeffs_in(coeffs, &n);
    size_t cap = n + 1;
    rm_padic_value *buf = (rm_padic_value *)R_alloc(cap, sizeof(rm_padic_value));
    rm_padic_error_detail d;
    check(rm_padic_simple_roots(u64(p), c, n, u32(prec), buf, cap, &count, &d), &d);
    SEXP r = PROTECT(allocVector(VECSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) {
        SET_VECTOR_ELT(r, (R_xlen_t)i, value_out(&buf[i]));
    }
    UNPROTECT(1);
    return r;
}

SEXP rm_version(void)
{
    return mkString(rm_padic_version());
}

SEXP rm_error_kind(SEXP code)
{
    return ScalarInteger((int)rm_padic_error_kind(i32(code)));
}

SEXP rm_error_kind_name(SEXP code)
{
    return mkString(rm_padic_error_kind_name(i32(code)));
}

/* ---- functions added later: factorial, roots, quadratic forms, Mahler, Newton ---- */
static rm_padic_value *values_in(SEXP x, size_t *n)
{
    if (TYPEOF(x) != VECSXP) {
        error("invalid_input: a list of p-adic values is needed");
    }
    R_xlen_t len = XLENGTH(x);
    rm_padic_value *v = (rm_padic_value *)R_alloc((size_t)len + 1, sizeof(rm_padic_value));
    for (R_xlen_t i = 0; i < len; i++) {
        v[i] = value_in(VECTOR_ELT(x, i));
    }
    *n = (size_t)len;
    return v;
}

static SEXP values_out(const rm_padic_value *v, size_t n)
{
    SEXP r = PROTECT(allocVector(VECSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        SET_VECTOR_ELT(r, (R_xlen_t)i, value_out(&v[i]));
    }
    UNPROTECT(1);
    return r;
}

SEXP rm_factorial_unit(SEXP p, SEXP n, SEXP prec)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_factorial_unit(u64(p), u64(n), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_factorial_padic(SEXP p, SEXP n, SEXP prec)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_factorial_padic(u64(p), u64(n), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_binomial_padic(SEXP p, SEXP n, SEXP k, SEXP prec)
{
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_binomial_padic(u64(p), u64(n), u64(k), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_principal_unit(SEXP x)
{
    rm_padic_value a = value_in(x), out;
    rm_padic_error_detail d;
    check(rm_padic_principal_unit(&a, &out, &d), &d);
    return value_out(&out);
}

SEXP rm_unit_power(SEXP x, SEXP e)
{
    rm_padic_value a = value_in(x), b = value_in(e), out;
    rm_padic_error_detail d;
    check(rm_padic_unit_power(&a, &b, &out, &d), &d);
    return value_out(&out);
}

SEXP rm_principal_root(SEXP x, SEXP n)
{
    rm_padic_value a = value_in(x), out;
    rm_padic_error_detail d;
    check(rm_padic_principal_root(&a, u64(n), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_nth_root(SEXP x, SEXP n)
{
    rm_padic_value a = value_in(x), out;
    rm_padic_error_detail d;
    check(rm_padic_nth_root(&a, u64(n), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_nth_root_count(SEXP p, SEXP n)
{
    uint64_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_nth_root_count(u64(p), u64(n), &out, &d), &d);
    return u64_text(out);
}

SEXP rm_is_nth_power(SEXP x, SEXP n)
{
    rm_padic_value a = value_in(x);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_is_nth_power(&a, u64(n), &out, &d), &d);
    return ScalarLogical(out != 0);
}

SEXP rm_hilbert_symbol(SEXP x, SEXP y)
{
    rm_padic_value a = value_in(x), b = value_in(y);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_hilbert_symbol(&a, &b, &out, &d), &d);
    return ScalarInteger(out);
}

SEXP rm_square_class(SEXP x)
{
    rm_padic_value a = value_in(x);
    rm_padic_int128 out;
    rm_padic_error_detail d;
    check(rm_padic_square_class(&a, &out, &d), &d);
    return text128(&out, 1);
}

SEXP rm_form_discriminant(SEXP diag)
{
    size_t n;
    rm_padic_value *v = values_in(diag, &n);
    rm_padic_int128 out;
    rm_padic_error_detail d;
    check(rm_padic_form_discriminant(v, n, &out, &d), &d);
    return text128(&out, 1);
}

SEXP rm_hasse_invariant(SEXP diag)
{
    size_t n;
    rm_padic_value *v = values_in(diag, &n);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_hasse_invariant(v, n, &out, &d), &d);
    return ScalarInteger(out);
}

SEXP rm_is_isotropic(SEXP diag)
{
    size_t n;
    rm_padic_value *v = values_in(diag, &n);
    int32_t out = 0;
    rm_padic_error_detail d;
    check(rm_padic_is_isotropic(v, n, &out, &d), &d);
    return ScalarLogical(out != 0);
}

SEXP rm_mahler_coefficients(SEXP values)
{
    size_t n, count = 0;
    rm_padic_value *v = values_in(values, &n);
    rm_padic_value *buf = (rm_padic_value *)R_alloc(n + 1, sizeof(rm_padic_value));
    rm_padic_error_detail d;
    check(rm_padic_mahler_coefficients(v, n, buf, n + 1, &count, &d), &d);
    return values_out(buf, count);
}

SEXP rm_mahler_values(SEXP values)
{
    size_t n, count = 0;
    rm_padic_value *v = values_in(values, &n);
    rm_padic_value *buf = (rm_padic_value *)R_alloc(n + 1, sizeof(rm_padic_value));
    rm_padic_error_detail d;
    check(rm_padic_mahler_values(v, n, buf, n + 1, &count, &d), &d);
    return values_out(buf, count);
}

SEXP rm_hensel_lift_general(SEXP p, SEXP coeffs, SEXP a0, SEXP k, SEXP prec)
{
    size_t n;
    int64_t *c = coeffs_in(coeffs, &n);
    rm_padic_value out;
    rm_padic_error_detail d;
    check(rm_padic_hensel_lift_general(u64(p), c, n, u64(a0), u32(k), u32(prec), &out, &d), &d);
    return value_out(&out);
}

SEXP rm_roots_in_zp(SEXP p, SEXP coeffs, SEXP prec)
{
    size_t n, count = 0;
    int64_t *c = coeffs_in(coeffs, &n);
    rm_padic_value *buf = (rm_padic_value *)R_alloc(n + 1, sizeof(rm_padic_value));
    rm_padic_error_detail d;
    check(rm_padic_roots_in_zp(u64(p), c, n, u32(prec), buf, n + 1, &count, &d), &d);
    return values_out(buf, count);
}

SEXP rm_newton_polygon(SEXP p, SEXP coeffs)
{
    size_t n, count = 0;
    int64_t *c = coeffs_in(coeffs, &n);
    rm_padic_vertex *buf = (rm_padic_vertex *)R_alloc(n + 1, sizeof(rm_padic_vertex));
    rm_padic_error_detail d;
    check(rm_padic_newton_polygon(u64(p), c, n, buf, n + 1, &count, &d), &d);
    SEXP deg = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    SEXP val = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) {
        REAL(deg)[i] = (double)buf[i].degree;
        REAL(val)[i] = (double)buf[i].valuation;
    }
    SEXP r = PROTECT(allocVector(VECSXP, 2));
    SEXP names = PROTECT(allocVector(STRSXP, 2));
    SET_VECTOR_ELT(r, 0, deg);
    SET_VECTOR_ELT(r, 1, val);
    SET_STRING_ELT(names, 0, mkChar("degree"));
    SET_STRING_ELT(names, 1, mkChar("valuation"));
    setAttrib(r, R_NamesSymbol, names);
    UNPROTECT(4);
    return r;
}

SEXP rm_root_valuations(SEXP p, SEXP coeffs)
{
    size_t n, count = 0;
    int64_t *c = coeffs_in(coeffs, &n);
    rm_padic_root_valuation *buf = (rm_padic_root_valuation *)R_alloc(n + 1, sizeof(rm_padic_root_valuation));
    rm_padic_error_detail d;
    check(rm_padic_root_valuations(u64(p), c, n, buf, n + 1, &count, &d), &d);
    SEXP num = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    SEXP den = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    SEXP mul = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) {
        REAL(num)[i] = (double)buf[i].numerator;
        REAL(den)[i] = (double)buf[i].denominator;
        REAL(mul)[i] = (double)buf[i].multiplicity;
    }
    SEXP r = PROTECT(allocVector(VECSXP, 3));
    SEXP names = PROTECT(allocVector(STRSXP, 3));
    SET_VECTOR_ELT(r, 0, num);
    SET_VECTOR_ELT(r, 1, den);
    SET_VECTOR_ELT(r, 2, mul);
    SET_STRING_ELT(names, 0, mkChar("numerator"));
    SET_STRING_ELT(names, 1, mkChar("denominator"));
    SET_STRING_ELT(names, 2, mkChar("multiplicity"));
    setAttrib(r, R_NamesSymbol, names);
    UNPROTECT(5);
    return r;
}

static const R_CallMethodDef CALLS[] = {
    {"unary", (DL_FUNC)&rm_unary, 2}, {"binary", (DL_FUNC)&rm_binary, 3},
    {"pow", (DL_FUNC)&rm_pow, 2}, {"is_square", (DL_FUNC)&rm_is_square, 1},
    {"new", (DL_FUNC)&rm_new, 4}, {"zero", (DL_FUNC)&rm_zero, 2},
    {"teichmuller", (DL_FUNC)&rm_teich, 3}, {"from_integer", (DL_FUNC)&rm_from_integer, 3},
    {"from_rational", (DL_FUNC)&rm_from_rational, 4}, {"valuation", (DL_FUNC)&rm_valuation, 2},
    {"rational_valuation", (DL_FUNC)&rm_rational_valuation, 3},
    {"factorial_valuation", (DL_FUNC)&rm_factorial_valuation, 2},
    {"binomial_valuation", (DL_FUNC)&rm_binomial_valuation, 3}, {"abs", (DL_FUNC)&rm_abs, 3},
    {"digits", (DL_FUNC)&rm_digits, 1}, {"from_digits", (DL_FUNC)&rm_from_digits, 3},
    {"to_rational", (DL_FUNC)&rm_to_rational, 1}, {"roots_mod_p", (DL_FUNC)&rm_roots_mod_p, 2},
    {"hensel_lift", (DL_FUNC)&rm_hensel_lift, 4}, {"simple_roots", (DL_FUNC)&rm_simple_roots, 3},
    {"version", (DL_FUNC)&rm_version, 0}, {"error_kind", (DL_FUNC)&rm_error_kind, 1},
    {"error_kind_name", (DL_FUNC)&rm_error_kind_name, 1},
    {"factorial_unit", (DL_FUNC)&rm_factorial_unit, 3}, {"factorial_padic", (DL_FUNC)&rm_factorial_padic, 3},
    {"binomial_padic", (DL_FUNC)&rm_binomial_padic, 4}, {"principal_unit", (DL_FUNC)&rm_principal_unit, 1},
    {"unit_power", (DL_FUNC)&rm_unit_power, 2}, {"principal_root", (DL_FUNC)&rm_principal_root, 2},
    {"nth_root", (DL_FUNC)&rm_nth_root, 2}, {"nth_root_count", (DL_FUNC)&rm_nth_root_count, 2},
    {"is_nth_power", (DL_FUNC)&rm_is_nth_power, 2}, {"hilbert_symbol", (DL_FUNC)&rm_hilbert_symbol, 2},
    {"square_class", (DL_FUNC)&rm_square_class, 1}, {"form_discriminant", (DL_FUNC)&rm_form_discriminant, 1},
    {"hasse_invariant", (DL_FUNC)&rm_hasse_invariant, 1}, {"is_isotropic", (DL_FUNC)&rm_is_isotropic, 1},
    {"mahler_coefficients", (DL_FUNC)&rm_mahler_coefficients, 1}, {"mahler_values", (DL_FUNC)&rm_mahler_values, 1},
    {"hensel_lift_general", (DL_FUNC)&rm_hensel_lift_general, 5}, {"roots_in_zp", (DL_FUNC)&rm_roots_in_zp, 3},
    {"newton_polygon", (DL_FUNC)&rm_newton_polygon, 2}, {"root_valuations", (DL_FUNC)&rm_root_valuations, 2},
    {NULL, NULL, 0}
};

void R_init_ricemathpadic(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
