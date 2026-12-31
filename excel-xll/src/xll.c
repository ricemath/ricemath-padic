#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_padic.h"
#include <math.h>
#include <stdio.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
static MdCallBack12Fn callback;
static int excel(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(function, count, args, out); }
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[1024];
static _Thread_local XCHAR digits[1024][21];
static XLOPER12 *error_result(int32_t code) {
    int32_t kind = rm_padic_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = (kind == RM_PADIC_INVALID_INPUT || kind == RM_PADIC_NO_VALUE) ? xlerrNum : xlerrValue;
    return &result; }
static int integer(const XLOPER12 *cell, uint64_t *out) {
    if (cell->xltype == xltypeNum) {
        double n = cell->val.num;
        if (!(n >= 0 && n <= 9007199254740991.0) || floor(n) != n) { return 0; }
        *out = (uint64_t)n; return 1;
    }
    if (cell->xltype != xltypeStr || cell->val.str == NULL) { return 0; }
    size_t n = cell->val.str[0]; uint64_t value = 0;
    if (n == 0 || n > 20) { return 0; }
    for (size_t i = 1; i <= n; ++i) {
        unsigned digit = cell->val.str[i];
        if (digit < '0' || digit > '9') { return 0; }
        digit -= '0';
        if (value > (UINT64_MAX - digit) / 10) { return 0; }
        value = value * 10 + digit;
    }
    *out = value; return 1; }
static int read_value(XLOPER12 *input, rm_padic_value *out) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((coerced.xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) == xltypeMulti && coerced.val.array.rows == 1 &&
        coerced.val.array.columns == 4 && coerced.val.array.lparray != NULL) {
        const XLOPER12 *v = coerced.val.array.lparray;
        uint64_t p = 0; uint64_t unit = 0; uint64_t prec = 0;
        double val = v[1].val.num;
        if (integer(&v[0], &p) && v[1].xltype == xltypeNum &&
            val >= -RM_PADIC_MAX_VALUATION && val <= RM_PADIC_MAX_VALUATION && floor(val) == val &&
            integer(&v[2], &unit) && integer(&v[3], &prec) && prec <= 62) {
            *out = (rm_padic_value){p, unit, (int32_t)val, (uint32_t)prec}; ok = 1;
        }
    }
    XLOPER12 *owned[] = {&coerced}; (void)excel(xlFree, NULL, 1, owned); return ok; }
static void put_integer(size_t i, uint64_t n) {
    if (i >= 1024) { return; }
    cells[i].xltype = xltypeNum; cells[i].val.num = (double)n;
    if (n > UINT64_C(9007199254740991)) {
        char text[21]; int length = snprintf(text, sizeof(text), "%llu", (unsigned long long)n);
        if (length < 1 || length > 20) { return; }
        digits[i][0] = (XCHAR)length;
        for (size_t j = 0; j < (size_t)length && j < 20; ++j) { digits[i][j + 1] = (XCHAR)(unsigned char)text[j]; }
        cells[i].xltype = xltypeStr; cells[i].val.str = digits[i];
    } }
static XLOPER12 *value_result(int32_t code, const rm_padic_value *value) {
    if (code != RM_PADIC_OK) { return error_result(code); }
    put_integer(0, value->p); put_integer(2, value->unit); put_integer(3, value->prec);
    cells[1].xltype = xltypeNum; cells[1].val.num = value->val;
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 4; return &result; }
/* B scalars use the exactly representable integer domain, including 2^53. */
static int scalar(double n, int64_t low, uint64_t high, int64_t *out) {
    if (!(n >= (double)low && n <= (double)high) || floor(n) != n) { return 0; }
    *out = (int64_t)n; return 1; }
static int slice_item(XLOPER12 *cell, void *out, size_t i, char kind) {
    if (kind == 'V') { XLOPER12 row = {.xltype = xltypeMulti}; row.val.array.rows = 1; row.val.array.columns = 4; row.val.array.lparray = cell; return read_value(&row, &((rm_padic_value *)out)[i / 4]); }
    int64_t v = 0; int64_t low = kind == 'C' ? -INT64_C(9007199254740992) : 0;
    int ok = cell->xltype == xltypeNum && scalar(cell->val.num, low, UINT64_C(9007199254740992), &v);
    if (kind == 'C') { ((int64_t *)out)[i] = v; } else { ((uint64_t *)out)[i] = (uint64_t)v; } return ok; }
static int read_slice(XLOPER12 *input, void *out, size_t *len, char kind) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = 0; size_t n = 0;
    if ((coerced.xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) == xltypeMulti && coerced.val.array.rows >= 0 && coerced.val.array.columns >= 0) {
        n = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        ok = n <= 512 && (n == 0 || coerced.val.array.lparray != NULL) && (kind != 'V' || coerced.val.array.columns == 4);
    }
    size_t step = kind == 'V' ? 4 : 1;
    for (size_t i = 0; ok && i < n; i += step) { ok = slice_item(&coerced.val.array.lparray[i], out, i, kind); }
    XLOPER12 *owned[] = {&coerced}; (void)excel(xlFree, NULL, 1, owned); *len = kind == 'V' ? n / 4 : n; return ok; }
static XLOPER12 *row_result(size_t n) {
    result.xltype = xltypeMulti; result.val.array.rows = 1; result.val.array.columns = (int32_t)n; result.val.array.lparray = cells; return &result; }
static void put_value(size_t offset, const rm_padic_value *v) {
    put_integer(offset, v->p); put_integer(offset + 2, v->unit); put_integer(offset + 3, v->prec);
    cells[offset + 1].xltype = xltypeNum; cells[offset + 1].val.num = v->val; }
static int number128(rm_padic_int128 n, int is_signed, double *out) {
    int64_t v = 0; memcpy(&v, &n.lo, sizeof(v));
    if (n.hi == 0 && n.lo <= UINT64_C(9007199254740992)) { *out = (double)n.lo; return 1; }
    if (is_signed && n.hi == UINT64_MAX && v >= -INT64_C(9007199254740992) && v < 0) { *out = (double)v; return 1; }
    return 0; }
static XLOPER12 *numeric_result(int32_t code, double n) {
    if (code != 0) { return error_result(code); }
    if (!(n >= -9007199254740992.0 && n <= 9007199254740992.0)) { return error_result(RM_PADIC_NO_VALUE); }
    result.xltype = xltypeNum; result.val.num = n; return &result; }
typedef int32_t (*BINARY_Core)(const rm_padic_value *, const rm_padic_value *, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_BINARY(BINARY_Core fn, XLOPER12 *a0, XLOPER12 *a1) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value v1 = {0}; if (!read_value(a1, &v1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn(&v0, &v1, &out, NULL); return value_result(code, &out); }
#define BINARY(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, XLOPER12 *a1) { return shape_BINARY(rm_padic_##c, a0, a1); }
typedef int32_t (*UNARY_Core)(const rm_padic_value *, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_UNARY(UNARY_Core fn, XLOPER12 *a0) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn(&v0, &out, NULL); return value_result(code, &out); }
#define UNARY(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_UNARY(rm_padic_##c, a0); }
typedef int32_t (*S2_Core)(const rm_padic_value *, int64_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S2(S2_Core fn, XLOPER12 *a0, double a1) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn(&v0, t1, &out, NULL); return value_result(code, &out); }
#define S2(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1) { return shape_S2(rm_padic_##c, a0, a1); }
typedef int32_t (*S3_Core)(uint64_t, const rm_padic_int128 *, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S3(S3_Core fn, double a0, double a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v1 = rm_padic_int128_from_i64(t1); int64_t t2 = 0; if (!scalar(a2, 0, UINT32_MAX, &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, &v1, (uint32_t)t2, &out, NULL); return value_result(code, &out); }
#define S3(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2) { return shape_S3(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S4_Core)(uint64_t, const rm_padic_int128 *, const rm_padic_int128 *, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S4(S4_Core fn, double a0, double a1, double a2, double a3) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v1 = rm_padic_int128_from_i64(t1); int64_t t2 = 0; if (!scalar(a2, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v2 = rm_padic_int128_from_i64(t2); int64_t t3 = 0; if (!scalar(a3, 0, UINT32_MAX, &t3)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, &v1, &v2, (uint32_t)t3, &out, NULL); return value_result(code, &out); }
#define S4(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2, double a3); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2, double a3) { return shape_S4(rm_padic_##c, a0, a1, a2, a3); }
typedef int32_t (*S5_Core)(const rm_padic_value *, uint64_t *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S5(S5_Core fn, XLOPER12 *a0) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } uint64_t out[256] = {0}; size_t count = 0; int32_t code = fn(&v0, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { put_integer(i, out[i]); } return row_result(count * 1); }
#define S5(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S5(rm_padic_##c, a0); }
typedef int32_t (*S6_Core)(uint64_t, int32_t, const uint64_t *, size_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S6(S6_Core fn, double a0, double a1, XLOPER12 *a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, INT32_MIN, INT32_MAX, &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } uint64_t v2[512] = {0}; size_t n2 = 0; if (!read_slice(a2, v2, &n2, 'D')) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, (int32_t)t1, v2, n2, &out, NULL); return value_result(code, &out); }
#define S6(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, XLOPER12 *a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, XLOPER12 *a2) { return shape_S6(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S7_Core)(const rm_padic_value *, rm_padic_int128 *, rm_padic_int128 *, rm_padic_error_detail *); static XLOPER12 *shape_S7(S7_Core fn, XLOPER12 *a0) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 out = {0}; rm_padic_int128 den = {0}; int32_t code = fn(&v0, &out, &den, NULL); if (code != 0) { return error_result(code); } double n = 0; if (!number128(out, 1, &n)) { return error_result(RM_PADIC_NO_VALUE); } double d = 0; if (!number128(den, 1, &d)) { return error_result(RM_PADIC_NO_VALUE); } cells[0].xltype = xltypeNum; cells[0].val.num = n; cells[1].xltype = xltypeNum; cells[1].val.num = d; return row_result(2); }
#define S7(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S7(rm_padic_##c, a0); }
typedef int32_t (*S8_Core)(const rm_padic_value *, size_t, rm_padic_value *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S8(S8_Core fn, XLOPER12 *a0) { rm_padic_value v0[512] = {0}; size_t n0 = 0; if (!read_slice(a0, v0, &n0, 'V')) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out[256] = {0}; size_t count = 0; int32_t code = fn(v0, n0, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { put_value(i * 4, &out[i]); } return row_result(count * 4); }
#define S8(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S8(rm_padic_##c, a0); }
typedef int32_t (*S9_Core)(uint64_t, const int64_t *, size_t, uint64_t *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S9(S9_Core fn, double a0, XLOPER12 *a1) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } uint64_t out[256] = {0}; size_t count = 0; int32_t code = fn((uint64_t)t0, v1, n1, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { put_integer(i, out[i]); } return row_result(count * 1); }
#define S9(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1) { return shape_S9(rm_padic_##c, a0, a1); }
typedef int32_t (*S10_Core)(uint64_t, const int64_t *, size_t, uint64_t, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S10(S10_Core fn, double a0, XLOPER12 *a1, double a2, double a3) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t3 = 0; if (!scalar(a3, 0, UINT32_MAX, &t3)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, v1, n1, (uint64_t)t2, (uint32_t)t3, &out, NULL); return value_result(code, &out); }
#define S10(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2, double a3); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2, double a3) { return shape_S10(rm_padic_##c, a0, a1, a2, a3); }
typedef int32_t (*S11_Core)(uint64_t, const int64_t *, size_t, uint64_t, uint32_t, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S11(S11_Core fn, double a0, XLOPER12 *a1, double a2, double a3, double a4) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t3 = 0; if (!scalar(a3, 0, UINT32_MAX, &t3)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t4 = 0; if (!scalar(a4, 0, UINT32_MAX, &t4)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, v1, n1, (uint64_t)t2, (uint32_t)t3, (uint32_t)t4, &out, NULL); return value_result(code, &out); }
#define S11(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2, double a3, double a4); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2, double a3, double a4) { return shape_S11(rm_padic_##c, a0, a1, a2, a3, a4); }
typedef int32_t (*S12_Core)(uint64_t, const int64_t *, size_t, uint32_t, rm_padic_value *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S12(S12_Core fn, double a0, XLOPER12 *a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT32_MAX, &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out[256] = {0}; size_t count = 0; int32_t code = fn((uint64_t)t0, v1, n1, (uint32_t)t2, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { put_value(i * 4, &out[i]); } return row_result(count * 4); }
#define S12(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1, double a2) { return shape_S12(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S13_Core)(uint64_t, const int64_t *, size_t, rm_padic_vertex *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S13(S13_Core fn, double a0, XLOPER12 *a1) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_vertex out[256] = {0}; size_t count = 0; int32_t code = fn((uint64_t)t0, v1, n1, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { put_integer(i * 2, out[i].degree); put_integer(i * 2 + 1, out[i].valuation); } return row_result(count * 2); }
#define S13(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1) { return shape_S13(rm_padic_##c, a0, a1); }
typedef int32_t (*S14_Core)(uint64_t, const int64_t *, size_t, rm_padic_root_valuation *, size_t, size_t *, rm_padic_error_detail *); static XLOPER12 *shape_S14(S14_Core fn, double a0, XLOPER12 *a1) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t v1[512] = {0}; size_t n1 = 0; if (!read_slice(a1, v1, &n1, 'C')) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_root_valuation out[256] = {0}; size_t count = 0; int32_t code = fn((uint64_t)t0, v1, n1, out, 256, &count, NULL); if (code != 0) { return error_result(code); } for (size_t i = 0; i < count; ++i) { cells[i * 3].xltype = xltypeNum; cells[i * 3].val.num = (double)out[i].numerator; put_integer(i * 3 + 1, out[i].denominator); put_integer(i * 3 + 2, out[i].multiplicity); } return row_result(count * 3); }
#define S14(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##c(double a0, XLOPER12 *a1) { return shape_S14(rm_padic_##c, a0, a1); }
typedef int32_t (*S15_Core)(const rm_padic_value *, int32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S15(S15_Core fn, XLOPER12 *a0) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } int32_t out = {0}; int32_t code = fn(&v0, &out, NULL); return numeric_result(code, (double)out); }
#define S15(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S15(rm_padic_##c, a0); }
typedef int32_t (*S16_Core)(uint64_t, uint64_t, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S16(S16_Core fn, double a0, double a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT32_MAX, &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, (uint64_t)t1, (uint32_t)t2, &out, NULL); return value_result(code, &out); }
#define S16(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2) { return shape_S16(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S17_Core)(const rm_padic_value *, const rm_padic_value *, int32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S17(S17_Core fn, XLOPER12 *a0, XLOPER12 *a1) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value v1 = {0}; if (!read_value(a1, &v1)) { return error_result(RM_PADIC_INVALID_INPUT); } int32_t out = {0}; int32_t code = fn(&v0, &v1, &out, NULL); return numeric_result(code, (double)out); }
#define S17(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, XLOPER12 *a1) { return shape_S17(rm_padic_##c, a0, a1); }
typedef int32_t (*S18_Core)(const rm_padic_value *, rm_padic_int128 *, rm_padic_error_detail *); static XLOPER12 *shape_S18(S18_Core fn, XLOPER12 *a0) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 out = {0}; int32_t code = fn(&v0, &out, NULL); if (code != 0) { return error_result(code); } double n = 0; if (!number128(out, 1, &n)) { return error_result(RM_PADIC_NO_VALUE); } return numeric_result(0, n); }
#define S18(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S18(rm_padic_##c, a0); }
typedef int32_t (*S19_Core)(const rm_padic_value *, size_t, rm_padic_int128 *, rm_padic_error_detail *); static XLOPER12 *shape_S19(S19_Core fn, XLOPER12 *a0) { rm_padic_value v0[512] = {0}; size_t n0 = 0; if (!read_slice(a0, v0, &n0, 'V')) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 out = {0}; int32_t code = fn(v0, n0, &out, NULL); if (code != 0) { return error_result(code); } double n = 0; if (!number128(out, 1, &n)) { return error_result(RM_PADIC_NO_VALUE); } return numeric_result(0, n); }
#define S19(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S19(rm_padic_##c, a0); }
typedef int32_t (*S20_Core)(const rm_padic_value *, size_t, int32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S20(S20_Core fn, XLOPER12 *a0) { rm_padic_value v0[512] = {0}; size_t n0 = 0; if (!read_slice(a0, v0, &n0, 'V')) { return error_result(RM_PADIC_INVALID_INPUT); } int32_t out = {0}; int32_t code = fn(v0, n0, &out, NULL); return numeric_result(code, (double)out); }
#define S20(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0) { return shape_S20(rm_padic_##c, a0); }
typedef int32_t (*S21_Core)(const rm_padic_value *, uint64_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S21(S21_Core fn, XLOPER12 *a0, double a1) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn(&v0, (uint64_t)t1, &out, NULL); return value_result(code, &out); }
#define S21(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1) { return shape_S21(rm_padic_##c, a0, a1); }
typedef int32_t (*S22_Core)(uint64_t, uint64_t, uint64_t *, rm_padic_error_detail *); static XLOPER12 *shape_S22(S22_Core fn, double a0, double a1) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } uint64_t out = {0}; int32_t code = fn((uint64_t)t0, (uint64_t)t1, &out, NULL); if (code == 0 && out > UINT64_C(9007199254740992)) { return error_result(RM_PADIC_NO_VALUE); } return numeric_result(code, (double)out); }
#define S22(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1); XLOPER12 *WINAPI xll_##c(double a0, double a1) { return shape_S22(rm_padic_##c, a0, a1); }
typedef int32_t (*S23_Core)(const rm_padic_value *, uint64_t, int32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S23(S23_Core fn, XLOPER12 *a0, double a1) { rm_padic_value v0 = {0}; if (!read_value(a0, &v0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } int32_t out = {0}; int32_t code = fn(&v0, (uint64_t)t1, &out, NULL); return numeric_result(code, (double)out); }
#define S23(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1); XLOPER12 *WINAPI xll_##c(XLOPER12 *a0, double a1) { return shape_S23(rm_padic_##c, a0, a1); }
typedef int32_t (*S24_Core)(uint64_t, const rm_padic_int128 *, uint32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S24(S24_Core fn, double a0, double a1) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v1 = rm_padic_int128_from_i64(t1); uint32_t out = {0}; int32_t code = fn((uint64_t)t0, &v1, &out, NULL); return numeric_result(code, (double)out); }
#define S24(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1); XLOPER12 *WINAPI xll_##c(double a0, double a1) { return shape_S24(rm_padic_##c, a0, a1); }
typedef int32_t (*S25_Core)(uint64_t, const rm_padic_int128 *, const rm_padic_int128 *, int32_t *, rm_padic_error_detail *); static XLOPER12 *shape_S25(S25_Core fn, double a0, double a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v1 = rm_padic_int128_from_i64(t1); int64_t t2 = 0; if (!scalar(a2, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v2 = rm_padic_int128_from_i64(t2); int32_t out = {0}; int32_t code = fn((uint64_t)t0, &v1, &v2, &out, NULL); return numeric_result(code, (double)out); }
#define S25(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2) { return shape_S25(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S26_Core)(uint64_t, uint64_t, uint64_t, uint64_t *, rm_padic_error_detail *); static XLOPER12 *shape_S26(S26_Core fn, double a0, double a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } uint64_t out = {0}; int32_t code = fn((uint64_t)t0, (uint64_t)t1, (uint64_t)t2, &out, NULL); if (code == 0 && out > UINT64_C(9007199254740992)) { return error_result(RM_PADIC_NO_VALUE); } return numeric_result(code, (double)out); }
#define S26(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2) { return shape_S26(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S27_Core)(uint64_t, const rm_padic_int128 *, const rm_padic_int128 *, rm_padic_int128 *, rm_padic_int128 *, rm_padic_error_detail *); static XLOPER12 *shape_S27(S27_Core fn, double a0, double a1, double a2) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v1 = rm_padic_int128_from_i64(t1); int64_t t2 = 0; if (!scalar(a2, -INT64_C(9007199254740992), UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_int128 v2 = rm_padic_int128_from_i64(t2); rm_padic_int128 out = {0}; rm_padic_int128 den = {0}; int32_t code = fn((uint64_t)t0, &v1, &v2, &out, &den, NULL); if (code != 0) { return error_result(code); } double n = 0; if (!number128(out, 1, &n)) { return error_result(RM_PADIC_NO_VALUE); } double d = 0; if (!number128(den, 1, &d)) { return error_result(RM_PADIC_NO_VALUE); } cells[0].xltype = xltypeNum; cells[0].val.num = n; cells[1].xltype = xltypeNum; cells[1].val.num = d; return row_result(2); }
#define S27(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2) { return shape_S27(rm_padic_##c, a0, a1, a2); }
typedef int32_t (*S28_Core)(uint64_t, uint64_t, uint64_t, uint32_t, rm_padic_value *, rm_padic_error_detail *); static XLOPER12 *shape_S28(S28_Core fn, double a0, double a1, double a2, double a3) { int64_t t0 = 0; if (!scalar(a0, 0, UINT64_C(9007199254740992), &t0)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t1 = 0; if (!scalar(a1, 0, UINT64_C(9007199254740992), &t1)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t2 = 0; if (!scalar(a2, 0, UINT64_C(9007199254740992), &t2)) { return error_result(RM_PADIC_INVALID_INPUT); } int64_t t3 = 0; if (!scalar(a3, 0, UINT32_MAX, &t3)) { return error_result(RM_PADIC_INVALID_INPUT); } rm_padic_value out = {0}; int32_t code = fn((uint64_t)t0, (uint64_t)t1, (uint64_t)t2, (uint32_t)t3, &out, NULL); return value_result(code, &out); }
#define S28(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2, double a3); XLOPER12 *WINAPI xll_##c(double a0, double a1, double a2, double a3) { return shape_S28(rm_padic_##c, a0, a1, a2, a3); }
/* Constructors validate the scalar domain before narrowing to C arguments. */
typedef int32_t (*S29_Core)(uint64_t, int32_t, uint64_t, uint32_t, rm_padic_value *, rm_padic_error_detail *);
static XLOPER12 *shape_S29(S29_Core fn, double p, double val, double unit, double prec) {
    int64_t prime = 0; int64_t valuation = 0; int64_t residue = 0; int64_t precision = 0;
    if (!scalar(p, 0, UINT64_C(9007199254740992), &prime) ||
        !scalar(val, -RM_PADIC_MAX_VALUATION, RM_PADIC_MAX_VALUATION, &valuation) ||
        !scalar(unit, 0, UINT64_C(9007199254740992), &residue) ||
        !scalar(prec, 0, 62, &precision)) { return error_result(RM_PADIC_INVALID_INPUT); }
    rm_padic_value out = {0};
    int32_t code = fn((uint64_t)prime, (int32_t)valuation, (uint64_t)residue, (uint32_t)precision, &out, NULL);
    return value_result(code, &out);
}
#define S29(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double p, double val, double unit, double prec); XLOPER12 *WINAPI xll_##c(double p, double val, double unit, double prec) { return shape_S29(rm_padic_##c, p, val, unit, prec); }
typedef int32_t (*S30_Core)(uint64_t, int32_t, rm_padic_value *, rm_padic_error_detail *);
static XLOPER12 *shape_S30(S30_Core fn, double p, double absolute_precision) {
    int64_t prime = 0; int64_t precision = 0;
    if (!scalar(p, 0, UINT64_C(9007199254740992), &prime) ||
        !scalar(absolute_precision, -RM_PADIC_MAX_VALUATION, RM_PADIC_MAX_VALUATION, &precision)) {
        return error_result(RM_PADIC_INVALID_INPUT);
    }
    rm_padic_value out = {0};
    int32_t code = fn((uint64_t)prime, (int32_t)precision, &out, NULL);
    return value_result(code, &out);
}
#define S30(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double p, double absolute_precision); XLOPER12 *WINAPI xll_##c(double p, double absolute_precision) { return shape_S30(rm_padic_##c, p, absolute_precision); }
static void text_value(XLOPER12 *out, XCHAR *buffer, const char *text);
#define S31(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(void); XLOPER12 *WINAPI xll_##c(void) { static _Thread_local XCHAR text[256]; text_value(&result, text, rm_padic_##c()); return &result; }
#define UDF(c, id, shape, help) shape(c)
#include "udf_list.h"
#undef UDF
static void text_value(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = strlen(text); if (n > 255) { n = 255; } buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    out->xltype = xltypeStr; out->val.str = buffer; }
static const char *const registration_rows[][9] = {
#define UDF(c, id, shape, help) {"xll_" #c, shape##_META, "PADIC." #id, "1", "ricemath padic", "", "", help},
#include "udf_list.h"
#undef UDF
};
static int register_one(XLOPER12 name, const char *const *texts) {
    XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XLOPER12 registered = {0}; XCHAR buffers[9][256];
    values[0] = name; args[0] = &values[0];
    const size_t order[] = {0, 1, 3, 2, 4, 5, 6, 7, 8};
    for (size_t i = 0; i < 9; ++i) { text_value(&values[i + 1], buffers[i], texts[order[i]]); }
    values[5] = (XLOPER12){.val.num = 1, .xltype = xltypeNum}; for (size_t i = 1; i < 10; ++i) { args[i] = &values[i]; }
    return excel(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype != xltypeErr; }
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(address), "Windows function pointers");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 name = {0}; if (excel(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(registration_rows) / sizeof(*registration_rows); ++i) { if (!register_one(name, registration_rows[i])) { ok = 0; } }
    XLOPER12 *owned[] = {&name}; (void)excel(xlFree, NULL, 1, owned); return ok; }
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(RM_PADIC_UNKNOWN_ERROR); }
    text_value(&result, name, "ricemath padic"); return &result; }
