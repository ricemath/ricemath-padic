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
    return callback(function, count, args, out);
}
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[4];
static _Thread_local XCHAR digits[4][21];
static XLOPER12 *error_result(int32_t code) {
    int32_t kind = rm_padic_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = (kind == RM_PADIC_INVALID_INPUT || kind == RM_PADIC_NO_VALUE) ? xlerrNum : xlerrValue;
    return &result;
}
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
    *out = value; return 1;
}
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
    XLOPER12 *owned[] = {&coerced}; (void)excel(xlFree, NULL, 1, owned); return ok;
}
static void put_integer(size_t i, uint64_t n) {
    if (i >= 4) { return; }
    cells[i].xltype = xltypeNum; cells[i].val.num = (double)n;
    if (n > UINT64_C(9007199254740991)) {
        char text[21]; int length = snprintf(text, sizeof(text), "%llu", (unsigned long long)n);
        if (length < 1 || length > 20) { return; }
        digits[i][0] = (XCHAR)length;
        for (size_t j = 0; j < (size_t)length && j < 20; ++j) { digits[i][j + 1] = (XCHAR)(unsigned char)text[j]; }
        cells[i].xltype = xltypeStr; cells[i].val.str = digits[i];
    }
}
static XLOPER12 *value_result(int32_t code, const rm_padic_value *value) {
    if (code != RM_PADIC_OK) { return error_result(code); }
    put_integer(0, value->p); put_integer(2, value->unit); put_integer(3, value->prec);
    cells[1].xltype = xltypeNum; cells[1].val.num = value->val;
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 4; return &result;
}
typedef int32_t (*BinaryCore)(const rm_padic_value *, const rm_padic_value *, rm_padic_value *, rm_padic_error_detail *);
typedef int32_t (*UnaryCore)(const rm_padic_value *, rm_padic_value *, rm_padic_error_detail *);
static XLOPER12 *binary(BinaryCore fn, XLOPER12 *a, XLOPER12 *b) {
    rm_padic_value x = {0}; rm_padic_value y = {0}; rm_padic_value out = {0};
    if (!read_value(a, &x) || !read_value(b, &y)) { return error_result(RM_PADIC_INVALID_INPUT); }
    int32_t code = fn(&x, &y, &out, NULL); return value_result(code, &out);
}
static XLOPER12 *unary(UnaryCore fn, XLOPER12 *a) {
    rm_padic_value x = {0}; rm_padic_value out = {0};
    if (!read_value(a, &x)) { return error_result(RM_PADIC_INVALID_INPUT); }
    int32_t code = fn(&x, &out, NULL); return value_result(code, &out);
}
#define BINARY(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a, XLOPER12 *b); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *a, XLOPER12 *b) { return binary(rm_padic_##c, a, b); }
#define UNARY(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *a); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *a) { return unary(rm_padic_##c, a); }
#define UDF(c, id, shape, help) shape(c)
#include "udf_list.h"
#undef UDF
static void text_value(XLOPER12 *out, XCHAR *buffer, const char *text) {
    size_t n = strlen(text); if (n > 255) { n = 255; } buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    out->xltype = xltypeStr; out->val.str = buffer;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(address), "Windows function pointers");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 name = {0}; if (excel(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(c, id, shape, help) { \
    const char *texts[] = {"xll_" #c, shape##_TYPE, "PADIC." #id, shape##_ARGS, "1", "ricemath padic", "", "", help}; \
    XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XLOPER12 registered = {0}; XCHAR buffers[9][256]; \
    values[0] = name; args[0] = &values[0]; \
    for (size_t i = 0; i < 9; ++i) { text_value(&values[i + 1], buffers[i], texts[i]); args[i + 1] = &values[i + 1]; } \
    values[5].xltype = xltypeNum; values[5].val.num = 1; \
    if (excel(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype == xltypeErr) { ok = 0; } }
#include "udf_list.h"
#undef UDF
    XLOPER12 *owned[] = {&name}; (void)excel(xlFree, NULL, 1, owned); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(RM_PADIC_UNKNOWN_ERROR); }
    text_value(&result, name, "ricemath padic"); return &result;
}
