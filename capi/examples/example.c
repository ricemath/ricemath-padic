/* Example of docs/c-api.md: the gate compares its output with the document. */
#include "ricemath_padic.h"
#include <stdio.h>
#define LL(x) ((unsigned long long)(x))
int main(void) {
    rm_padic_int128 num = rm_padic_int128_from_i64(-2);
    rm_padic_int128 den = rm_padic_int128_from_i64(3);
    rm_padic_int128 two = rm_padic_int128_from_i64(2);
    rm_padic_int128 big = rm_padic_int128_from_i64(-96);
    rm_padic_int128 zero = rm_padic_int128_from_i64(0);
    rm_padic_int128 rn = zero;
    rm_padic_int128 rd = zero;
    rm_padic_value x = {0, 0, 0, 0};
    rm_padic_value roots[2] = {{0, 0, 0, 0}, {0, 0, 0, 0}};
    rm_padic_value s = x;
    rm_padic_value r = x;
    rm_padic_error_detail detail;
    const int64_t coeffs[3] = {-2, 0, 1};
    uint64_t digits[8] = {0, 0, 0, 0, 0, 0, 0, 0};
    uint32_t v = 0;
    size_t count = 0;
    size_t i = 0;
    int32_t code = rm_padic_from_rational(7, &num, &den, 5, &x, NULL);
    (void)printf("from_rational code=%d val=%d unit=%llu prec=%u\n", code, x.val, LL(x.unit), x.prec);
    code = rm_padic_digits(&x, digits, 8, &count, NULL);
    (void)printf("digits code=%d count=%llu:", code, LL(count));
    for (i = 0; i < count; ++i) { (void)printf(" %llu", LL(digits[i])); }
    (void)printf("\n");
    code = rm_padic_to_rational(&x, &rn, &rd, NULL);
    (void)printf("to_rational code=%d %llu/%llu\n", code, LL(rn.lo), LL(rd.lo));
    code = rm_padic_valuation(2, &big, &v, NULL);
    (void)printf("valuation code=%d value=%u\n", code, v);
    code = rm_padic_simple_roots(7, coeffs, 3, 3, roots, 2, &count, NULL);
    (void)printf("simple_roots code=%d count=%llu units=%llu %llu\n", code, LL(count), LL(roots[0].unit), LL(roots[1].unit));
    code = rm_padic_from_integer(7, &two, 4, &s, NULL);
    if (code == 0) { code = rm_padic_sqrt(&s, &r, NULL); }
    (void)printf("sqrt code=%d val=%d unit=%llu prec=%u\n", code, r.val, LL(r.unit), r.prec);
    code = rm_padic_valuation(2, &zero, &v, &detail);
    (void)printf("error code=%d kind=%s position=", code, rm_padic_error_kind_name(code));
    if (code / 256 == 0) { (void)printf("-"); } else { (void)printf("%d", code / 256 - 1); }
    (void)printf(" reason=%s\n", detail.reason);
    return 0;
}
