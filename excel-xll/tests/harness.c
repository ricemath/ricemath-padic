/* Given an Excel host, when loaded, then registration and C arithmetic agree. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include "xll_abi.h"
#include "docs.h"
#include "ricemath_padic.h"
#include <stdio.h>
#include <stdlib.h>
#include <stddef.h>
#include <stdint.h>
#include <limits.h>
#include <string.h>
static uint64_t registrations;
static int failures;
static unsigned coerces;
static unsigned frees;
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
static const char *const expected_rows[][5] = {
#define UDF(c, id, shape, help) {"xll_" #c, shape##_META, "PADIC." #id, help},
#include "udf_list.h"
#undef UDF
};
static int register_row(XLOPER12 *out, XLOPER12 **args) {
    for (size_t i = 0; i < sizeof(expected_rows) / sizeof(*expected_rows); ++i) {
        if (!text_is(args[1], expected_rows[i][0])) { continue; }
        uint64_t bit = UINT64_C(1) << i; check((registrations & bit) == 0); registrations |= bit;
        check(text_is(args[2], expected_rows[i][1])); check(text_is(args[3], expected_rows[i][3])); check(text_is(args[4], expected_rows[i][2]));
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1); check(text_is(args[6], "ricemath padic")); check(text_is(args[9], expected_rows[i][4]));
        out->xltype = xltypeNum; out->val.num = 1; return xlretSuccess;
    }
    ++failures; return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    /* Literal host function numbers keep this check independent of the header. */
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == 0x4009 && count == 0 && out != NULL) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == 0x4000 && count == 1 && args != NULL && args[0] != NULL) { ++frees; return xlretSuccess; }
    if (fn == 0x4002 && count == 2 && args != NULL && out != NULL) {
        check(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti); ++coerces; *out = *args[0]; out->xltype |= 0x1000U; return xlretSuccess; }
    if (fn == 149 && count == 10 && args != NULL && out != NULL) { return register_row(out, args); }
    ++failures; return 1;
}
static void row(XLOPER12 *out, XLOPER12 *cells) {
    const double numbers[] = {5, -1, 3, 4};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = numbers[i]; }
    out->xltype = xltypeMulti; out->val.array.lparray = cells;
    out->val.array.rows = 1; out->val.array.columns = 4;
}
static void same(const XLOPER12 *actual, const rm_padic_value *expected) {
    check(actual != NULL);
    if (actual == NULL || actual->xltype != xltypeMulti) { check(0); return; }
    if (actual->val.array.rows != 1 || actual->val.array.columns != 4 ||
        actual->val.array.lparray == NULL) { check(0); return; }
    const double numbers[] = {(double)expected->p, (double)expected->val, (double)expected->unit, (double)expected->prec};
    for (size_t i = 0; i < 4; ++i) {
        check(actual->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &actual->val.array.lparray[i].val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &numbers[i], sizeof(expected_bits)); check(actual_bits == expected_bits);
    }
}
/* Given malformed rows, when added, then conversion returns #NUM! safely. */
static void invalid_cases(BINARY_FN call) {
    XLOPER12 cells[4] = {0}; XLOPER12 input = {0};
    for (unsigned i = 0; i < 5; ++i) {
        row(&input, cells);
        switch (i) {
            case 0: input.val.array.columns = 3; break;
            case 1: cells[2].val.num = 1.5; break;
            case 2: cells[3].val.num = 63; break;
            case 3: input.val.array.lparray = NULL; break;
            default: cells[0].val.num = 9007199254740992.0; break;
        }
        const XLOPER12 *bad = call(&input, &input);
        check(bad->xltype == xltypeErr && bad->val.err == xlerrNum);
    }
}
/* Given a 62-bit unit result, when negated, then decimal text preserves it. */
static void large_result(UNARY_FN call) {
    XLOPER12 cells[4] = {0}; XLOPER12 input = {0}; row(&input, cells);
    cells[0].val.num = 2; cells[1].val.num = 0; cells[2].val.num = 1; cells[3].val.num = 62;
    rm_padic_value x = {2, 1, 0, 62}; rm_padic_value expected = {0};
    check(rm_padic_neg(&x, &expected, NULL) == 0);
    const XLOPER12 *actual = call(&input); char text[21];
    check(snprintf(text, sizeof(text), "%llu", (unsigned long long)expected.unit) > 0);
    check(actual->xltype == xltypeMulti && actual->val.array.rows == 1 &&
          actual->val.array.columns == 4 && actual->val.array.lparray != NULL &&
          text_is(&actual->val.array.lparray[2], text));
}
#define EDGE_BINARY(call) invalid_cases(call)
#define EDGE_UNARY(call) large_result(call)
// replay_body.h is a fragment of this unit; it shares the static helpers and is not built alone.
#include "replay_body.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)printf("XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open; FARPROC address = GetProcAddress(dll, "xlAutoOpen");
    memcpy((void *)&open, (const void *)&address, sizeof(open));
    check(open != NULL && open() == 1); coverage(dll); scalar_boundaries(dll); constructor_boundaries(dll);
    XLOPER12 no_args = {0}; const XLOPER12 *version = invoke(dll, "version", &no_args);
    check(version != NULL && text_is(version, rm_padic_version()));
    XLOPER12 cells[4] = {0}; XLOPER12 input = {0}; row(&input, cells);
    rm_padic_value x = {5, 3, -1, 4}; rm_padic_value expected = {0};
    BINARY_FN call; address = GetProcAddress(dll, "xll_add"); memcpy((void *)&call, (const void *)&address, sizeof(call));
    check(call != NULL); if (call != NULL) { invalid_cases(call); check(rm_padic_add(&x, &x, &expected, NULL) == 0); same(call(&input, &input), &expected); }
    UNARY_FN neg; address = GetProcAddress(dll, "xll_neg"); memcpy((void *)&neg, (const void *)&address, sizeof(neg)); if (neg != NULL) { large_result(neg); }
    check(registrations == (UINT64_C(1) << 49) - 1); check(coerces > 0 && frees == coerces + 1);
    if (argc < 3) { check(0); } else { replay(dll, argv[2]); }
    failures += docs_check(dll);
    Lifecycle close; address = GetProcAddress(dll, "xlAutoClose"); memcpy((void *)&close, (const void *)&address, sizeof(close));
    check(close != NULL && close() == 1); check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 49 registrations and fixture checks, %d failures\n", failures);
    return failures != 0;
}
