/* Given the Rust ABI, when C99 calls every export, then layouts and exact examples agree. */
#include "ricemath_padic.h"
#include <stdio.h>
#include <string.h>
static unsigned int checks = 0;
static int failed = 0;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
static int same(rm_padic_value a, rm_padic_value b) {
    return a.p == b.p && a.val == b.val && a.unit == b.unit && a.prec == b.prec;
}
#define CHECK(expr) check((expr), #expr)
static void check_layout(void) {
    rm_padic_int128 bits = rm_padic_int128_from_i64(-1);
    CHECK(sizeof(rm_padic_value) == 24); CHECK(offsetof(rm_padic_value, p) == 0);
    CHECK(offsetof(rm_padic_value, unit) == 8); CHECK(offsetof(rm_padic_value, val) == 16);
    CHECK(offsetof(rm_padic_value, prec) == 20);
    CHECK(sizeof(rm_padic_int128) == 16); CHECK(offsetof(rm_padic_int128, lo) == 0);
    CHECK(offsetof(rm_padic_int128, hi) == 8);
    CHECK(bits.lo == UINT64_MAX && bits.hi == UINT64_MAX);
    bits = rm_padic_int128_from_u64(5);
    CHECK(bits.lo == 5 && bits.hi == 0);
}
static void check_detail(void) {
    rm_padic_error_detail d; rm_padic_value v = {0, 0, 0, 0}; const unsigned char *bytes = (const unsigned char *)&d; size_t i = 0; int zero = 1;
    CHECK(sizeof(rm_padic_error_detail) == 208); CHECK(offsetof(rm_padic_error_detail, code) == 0);
    CHECK(offsetof(rm_padic_error_detail, set) == 4); CHECK(offsetof(rm_padic_error_detail, expected) == 8);
    CHECK(offsetof(rm_padic_error_detail, found) == 16); CHECK(offsetof(rm_padic_error_detail, index) == 24);
    CHECK(offsetof(rm_padic_error_detail, expected_value) == 32); CHECK(offsetof(rm_padic_error_detail, found_value) == 40);
    CHECK(offsetof(rm_padic_error_detail, field) == 48); CHECK(offsetof(rm_padic_error_detail, reason) == 80);
    CHECK(rm_padic_new(4, 0, 1, 1, &v, &d) == 257);
    CHECK(d.code == 257 && d.set == 0); CHECK(strcmp(d.field, "p") == 0); CHECK(strcmp(d.reason, "must be a prime") == 0);
    CHECK(rm_padic_new(5, 0, 1, 1, &v, &d) == 0);
    for (i = 0; i < sizeof d; ++i) { if (bytes[i] != 0) { zero = 0; } }
    CHECK(zero);
}
static void check_added_exports(void) {
    const rm_padic_value xs[2] = {{7, 1, 0, 4}, {7, 2, 0, 4}};
    rm_padic_value ys[2]; rm_padic_value restored[2]; rm_padic_value root; const int64_t cs[3] = {-2, 0, 1};
    rm_padic_vertex vertices[3]; rm_padic_root_valuation slopes[3]; size_t n = 0;
    CHECK(rm_padic_mahler_coefficients(xs, 2, ys, 2, &n, NULL) == 0); CHECK(n == 2 && ys[1].unit == 1);
    CHECK(rm_padic_mahler_values(ys, 2, restored, 2, &n, NULL) == 0); CHECK(n == 2 && same(restored[1], xs[1]));
    CHECK(rm_padic_hensel_lift_general(7, cs, 3, 3, 1, 4, &root, NULL) == 0); CHECK(root.prec == 4);
    CHECK(rm_padic_newton_polygon(7, cs, 3, vertices, 3, &n, NULL) == 0); CHECK(n == 2 && vertices[1].degree == 2);
    CHECK(rm_padic_root_valuations(7, cs, 3, slopes, 3, &n, NULL) == 0); CHECK(n == 1 && slopes[0].numerator == 0 && slopes[0].multiplicity == 2);
    CHECK(rm_padic_roots_in_zp(7, cs, 3, 4, ys, 2, &n, NULL) == 0); CHECK(n == 2);
}
/* Given valid calls, when the added C exports run, then each succeeds with typed output. */
static void check_remaining_exports(void) {
    rm_padic_value x = {7, 8, 0, 5}; rm_padic_value y = {7, 1, 2, 5}; rm_padic_value out = x;
    rm_padic_value diag[2] = {x, y}; rm_padic_int128 cls = {0, 0};
    int32_t result = 0; uint64_t count = 0; rm_padic_error_detail detail;
    CHECK(rm_padic_factorial_unit(7, 20, 5, &out, NULL) == 0);
    CHECK(rm_padic_factorial_padic(7, 20, 5, &out, NULL) == 0);
    CHECK(rm_padic_binomial_padic(7, 20, 6, 5, &out, NULL) == 0);
    CHECK(rm_padic_principal_unit(&x, &out, NULL) == 0);
    CHECK(rm_padic_unit_power(&x, &y, &out, NULL) == 0);
    CHECK(rm_padic_principal_root(&x, 2, &out, NULL) == 0);
    CHECK(rm_padic_nth_root_count(7, 2, &count, NULL) == 0);
    CHECK(rm_padic_is_nth_power(&x, 2, &result, NULL) == 0);
    CHECK(rm_padic_nth_root(&x, 2, &out, NULL) == 0);
    CHECK(rm_padic_hilbert_symbol(&x, &y, &result, NULL) == 0);
    CHECK(rm_padic_square_class(&x, &cls, NULL) == 0);
    CHECK(rm_padic_form_discriminant(diag, 2, &cls, NULL) == 0);
    CHECK(rm_padic_hasse_invariant(diag, 2, &result, NULL) == 0);
    CHECK(rm_padic_is_isotropic(diag, 2, &result, NULL) == 0);
    out = x;
    CHECK(rm_padic_nth_root(&x, 0, &out, &detail) == 513);
    CHECK(detail.code == 513 && strcmp(detail.field, "n") == 0 && same(out, x));
    CHECK(rm_padic_unit_power(&x, NULL, &out, &detail) == 515);
    CHECK(strcmp(detail.field, "a") == 0 && same(out, x));
    CHECK(rm_padic_form_discriminant(diag, 0, &cls, &detail) == 257);
    CHECK(strcmp(detail.field, "diag") == 0);
}
int main(void) {
    rm_padic_value a = {5, 417, -1, 4}; rm_padic_value b = {5, 2, -1, 4}; rm_padic_value out = a; rm_padic_value temp = a;
    rm_padic_value values[2] = {{0, 0, 0, 0}, {0, 0, 0, 0}};
    rm_padic_value square = {5, 4, 0, 6}; rm_padic_value logarithm = {5, 6, 0, 8};
    rm_padic_value exponential = {5, 1, 1, 8}; rm_padic_value gamma = {5, 3, 0, 6};
    rm_padic_int128 n = rm_padic_int128_from_i64(-96); rm_padic_int128 zero = rm_padic_int128_from_i64(0);
    rm_padic_int128 two = rm_padic_int128_from_i64(2); rm_padic_int128 den = rm_padic_int128_from_i64(27);
    rm_padic_int128 num = rm_padic_int128_from_i64(-2); rm_padic_int128 three = rm_padic_int128_from_i64(3);
    rm_padic_int128 rn = zero; rm_padic_int128 rd = zero;
    uint32_t valuation = 99;
    int32_t signed_out = 99;
    uint64_t integer_out = 99; uint64_t digits[4] = {99, 99, 99, 99};
    const uint64_t input_digits[3] = {0, 2, 1};
    const int64_t coeffs[3] = {-2, 0, 1};
    const char *const names[6] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    size_t count = 99;
    check_layout();
    check_added_exports();
    check_remaining_exports();
    CHECK(rm_padic_new(5, -1, 417, 4, &out, NULL) == 0);
    CHECK(same(out, a));
    CHECK(rm_padic_zero(7, 3, &out, NULL) == 0);
    CHECK(out.p == 7 && out.val == 3 && out.unit == 0 && out.prec == 0);
    CHECK(rm_padic_valuation(2, &n, &valuation, NULL) == 0); CHECK(valuation == 5);
    CHECK(rm_padic_rational_valuation(3, &two, &den, &signed_out, NULL) == 0); CHECK(signed_out == -3);
    CHECK(rm_padic_factorial_valuation(2, 10, &integer_out, NULL) == 0); CHECK(integer_out == 8);
    CHECK(rm_padic_binomial_valuation(2, 10, 3, &integer_out, NULL) == 0); CHECK(integer_out == 3);
    CHECK(rm_padic_padic_abs(3, &two, &den, &rn, &rd, NULL) == 0);
    CHECK(rn.lo == 27 && rn.hi == 0 && rd.lo == 1 && rd.hi == 0);
    CHECK(rm_padic_from_integer(5, &n, 4, &out, NULL) == 0);
    CHECK(rm_padic_from_rational(7, &num, &three, 5, &out, NULL) == 0);
    CHECK(rm_padic_to_rational(&out, &rn, &rd, NULL) == 0);
    CHECK(rn.lo == num.lo && rn.hi == num.hi && rd.lo == 3 && rd.hi == 0);
    out.p = 5; out.val = 0; out.unit = 7; out.prec = 3;
    CHECK(rm_padic_digits(&out, digits, 4, &count, NULL) == 0);
    CHECK(count == 3 && digits[0] == 2 && digits[1] == 1 && digits[2] == 0 && digits[3] == 99);
    CHECK(rm_padic_from_digits(5, -1, input_digits, 3, &out, NULL) == 0);
    CHECK(out.p == 5 && out.val == 0 && out.unit == 7 && out.prec == 2);
    CHECK(rm_padic_roots_mod_p(7, coeffs, 3, digits, 4, &count, NULL) == 0);
    CHECK(count == 2 && digits[0] == 3 && digits[1] == 4);
    CHECK(rm_padic_hensel_lift(7, coeffs, 3, 3, 2, &out, NULL) == 0); CHECK(out.unit == 10);
    CHECK(rm_padic_simple_roots(7, coeffs, 3, 2, values, 2, &count, NULL) == 0);
    CHECK(count == 2 && values[0].unit == 10 && values[1].unit == 39);
    CHECK(rm_padic_add(&a, &b, &temp, NULL) == 0);
    CHECK(rm_padic_sub(&temp, &b, &out, NULL) == 0);
    CHECK(same(out, a));
    CHECK(rm_padic_inverse(&a, &temp, NULL) == 0);
    CHECK(rm_padic_mul(&a, &temp, &out, NULL) == 0);
    CHECK(out.unit == 1 && out.val == 0);
    CHECK(rm_padic_div(&a, &b, &out, NULL) == 0);
    CHECK(rm_padic_neg(&a, &out, NULL) == 0);
    CHECK(rm_padic_pow(&a, -3, &out, NULL) == 0);
    CHECK(rm_padic_log(&logarithm, &out, NULL) == 0);
    CHECK(rm_padic_exp(&exponential, &out, NULL) == 0);
    CHECK(rm_padic_morita_gamma(&gamma, &out, NULL) == 0);
    CHECK(rm_padic_sqrt(&square, &out, NULL) == 0);
    CHECK(rm_padic_is_square(&square, &signed_out, NULL) == 0);
    CHECK(signed_out == 1);
    CHECK(rm_padic_teichmuller(5, 2, 6, &out, NULL) == 0);
    check_detail();
    out = a;
    CHECK(rm_padic_new(4, 0, 1, 1, &out, NULL) == 257);
    CHECK(same(out, a));
    CHECK(rm_padic_error_kind(257) == 1);
    CHECK(strcmp(rm_padic_error_kind_name(257), "invalid_input") == 0);
    CHECK(rm_padic_valuation(2, &zero, &valuation, NULL) == 2);
    CHECK(valuation == 5);
    CHECK(rm_padic_valuation(2, &n, NULL, NULL) == 771);
    b.p = 7;
    CHECK(rm_padic_add(&a, &b, &out, NULL) == 513);
    CHECK(same(out, a));
    for (int32_t code = 0; code <= 5; ++code) {
        CHECK(rm_padic_error_kind(code) == code);
        CHECK(strcmp(rm_padic_error_kind_name(code), names[code]) == 0);
    }
    CHECK(strcmp(rm_padic_error_kind_name(99), "unknown") == 0);
    CHECK(rm_padic_version()[0] != '\0');
    (void)printf("%u checks\n", checks);
    return failed;
}
