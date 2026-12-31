/* Given the C API in scope, when loaded, then every operation has a UDF. */
static void coverage(HMODULE dll) {
    const char *names[] = {"new", "zero", "version", "div", "inverse", "pow", "from_integer", "from_rational", "digits", "from_digits", "to_rational", "mahler_coefficients", "mahler_values", "roots_mod_p", "hensel_lift", "hensel_lift_general", "simple_roots", "newton_polygon", "root_valuations", "roots_in_zp", "sqrt", "is_square", "teichmuller", "hilbert_symbol", "square_class", "form_discriminant", "hasse_invariant", "is_isotropic", "log", "exp", "principal_unit", "unit_power", "principal_root", "nth_root_count", "is_nth_power", "nth_root", "valuation", "rational_valuation", "factorial_valuation", "binomial_valuation", "padic_abs", "morita_gamma", "factorial_unit", "factorial_padic", "binomial_padic"};
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", names[i]); if (GetProcAddress(dll, symbol) == NULL) { (void)printf("missing C export UDF rm_padic_%s\n", names[i]); check(0); } } }
static size_t slots(char *field, uint64_t *out) {
    if (strcmp(field, "-") == 0) { return 0; } size_t n = 0; char *context = NULL; for (const char *p = strtok_s(field, ",", &context); p != NULL && n < 2048; p = strtok_s(NULL, ",", &context)) {
        char *end = NULL; out[n++] = strtoull(p, &end, 16); check(end != p && *end == '\0'); } return n; }
static double floating(uint64_t bits) { double n = 0; memcpy(&n, &bits, sizeof(n)); return n; }
static void num_cell(XLOPER12 *out, double n) { out->xltype = xltypeNum; out->val.num = n; }
static void multi_cell(XLOPER12 *out, XLOPER12 *data, size_t n, size_t width) {
    out->xltype = xltypeMulti; out->val.array.lparray = data; out->val.array.rows = (int32_t)(n / width); out->val.array.columns = (int32_t)width; }
static int signed_number(uint64_t lo, uint64_t hi, double *out) {
    int64_t v = 0; memcpy(&v, &lo, sizeof(v)); if (hi == 0 && lo <= UINT64_C(9007199254740992)) { *out = (double)lo; return 1; } if (hi == UINT64_MAX && v < 0 && v >= -INT64_C(9007199254740992)) { *out = (double)v; return 1; } return 0; }
static void uint_cell(XLOPER12 *cell, uint64_t n, XCHAR *buffer) {
    if (n <= UINT64_C(9007199254740991)) { num_cell(cell, (double)n); return; } char text[21]; int length = snprintf(text, sizeof(text), "%llu", (unsigned long long)n); check(length > 0 && length <= 20); buffer[0] = (XCHAR)length; for (int j = 0; j < length; ++j) { buffer[j + 1] = (XCHAR)(unsigned char)text[j]; } cell->xltype = xltypeStr; cell->val.str = buffer; }
static size_t decode_values(const uint64_t *bits, size_t n, XLOPER12 *out, XCHAR text[][21]) {
    check(n % 4 == 0); for (size_t i = 0; i + 3 < n; i += 4) {
        uint_cell(&out[i], bits[i], text[i]); num_cell(&out[i + 1], floating(bits[i + 2])); uint_cell(&out[i + 2], bits[i + 1], text[i + 2]); num_cell(&out[i + 3], floating(bits[i + 3])); } return n; }
static int scalar_bits(char kind, const uint64_t *bits, double *out) {
    if (kind == 'j') { return signed_number(bits[0], bits[1], out); } if (kind == 's') { *out = floating(bits[0]); return 1; } if (kind == 'i' || kind == 'C') { int64_t v = 0; memcpy(&v, bits, sizeof(v)); *out = (double)v; return v >= -INT64_C(9007199254740992) && v <= INT64_C(9007199254740992); } *out = (double)bits[0]; return bits[0] <= UINT64_C(9007199254740992); }
struct Decoder { const uint64_t *bits; size_t n; size_t pos; size_t used; XLOPER12 data[2048]; XCHAR text[2048][21]; };
static int decode_arg(struct Decoder *d, char kind, XLOPER12 *out) {
    size_t count = kind == 'v' ? 4 : 1; double value = 0; if (kind == 'C' || kind == 'D' || kind == 'V') { count = d->n - d->pos; } if (kind == 'j') { count = 2; } if (count > d->n - d->pos) { check(0); return 0; } const uint64_t *bits = d->bits + d->pos; XLOPER12 *data = d->data + d->used; if (kind == 'v' || kind == 'V') {
        (void)decode_values(bits, count, data, d->text + d->used); multi_cell(out, data, count, 4); d->used += count; } else if (kind == 'C' || kind == 'D') {
        for (size_t j = 0; j < count; ++j) { if (!scalar_bits(kind, bits + j, &value)) { return 0; } num_cell(&data[j], value); } multi_cell(out, data, count, count == 0 ? 1 : count); d->used += count; } else { if (!scalar_bits(kind, bits, &value)) { return 0; } num_cell(out, value); } d->pos += count; return 1; }
/* Exempt precisely scalar integers outside [-2^53,2^53], independently of case names. */
static int decode_args(const char *layout, const uint64_t *bits, size_t n, XLOPER12 *args) {
    struct Decoder d = {.bits = bits, .n = n};
    /* Storage must outlive the UDF call; copy the decoder into caller-owned thread storage. */
    static _Thread_local struct Decoder storage; storage = d;
    for (size_t i = 0; layout[i] != '\0'; ++i) { if (!decode_arg(&storage, layout[i], &args[i])) { return 0; } }
    check(storage.pos == n); return storage.pos == n; }
static XLOPER12 *invoke_BINARY(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0], &args[1]); }
static XLOPER12 *invoke_UNARY(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S2(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S3(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S4(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num); }
static XLOPER12 *invoke_S5(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S6(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, &args[2]); }
static XLOPER12 *invoke_S7(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S8(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S9(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S10(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num, args[3].val.num); }
static XLOPER12 *invoke_S11(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num, args[3].val.num, args[4].val.num); }
static XLOPER12 *invoke_S12(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num); }
static XLOPER12 *invoke_S13(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S14(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S15(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S16(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S17(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0], &args[1]); }
static XLOPER12 *invoke_S18(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S19(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S20(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S21(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S22(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num); }
static XLOPER12 *invoke_S23(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S24(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num); }
static XLOPER12 *invoke_S25(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S26(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S27(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S28(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double, double); Call call; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num); }
#include <math.h>
/* Given B scalars at and outside the domain, when converted, then exact bounds apply. */
static void scalar_boundaries(HMODULE dll) {
    FARPROC address = GetProcAddress(dll, "xll_from_integer"); if (address == NULL) { check(0); return; }
    XLOPER12 args[3] = {0}; num_cell(&args[0], 2); num_cell(&args[2], 3);
    const double invalid[] = {9007199254740994.0, -9007199254740994.0, 1.5, (double)NAN, (double)INFINITY};
    for (size_t i = 0; i < sizeof(invalid) / sizeof(*invalid); ++i) { num_cell(&args[1], invalid[i]); const XLOPER12 *got = invoke_S3(address, args); check(got->xltype == xltypeErr && got->val.err == xlerrNum); }
    num_cell(&args[1], 9007199254740992.0); check(invoke_S3(address, args)->xltype == xltypeMulti);
    num_cell(&args[1], -9007199254740992.0); check(invoke_S3(address, args)->xltype == xltypeMulti);
    double n = 0; check(!scalar_bits('u', (uint64_t[]){UINT64_C(9007199254740993)}, &n)); check(!scalar_bits('i', (uint64_t[]){(uint64_t)-INT64_C(9007199254740993)}, &n)); }
#define invoke_S29 invoke_S4
#define invoke_S30 invoke_S22
static XLOPER12 *invoke_S31(FARPROC address, XLOPER12 *args) {
    typedef XLOPER12 *(WINAPI *Call)(void); Call call;
    (void)args; memcpy((void *)&call, (const void *)&address, sizeof(call)); return call();
}
static const struct { const char *name; const char *layout; char output; } replay_functions[] = {
{"add", "vv", 'v'}, {"sub", "vv", 'v'}, {"mul", "vv", 'v'}, {"div", "vv", 'v'},
{"neg", "v", 'v'}, {"inverse", "v", 'v'}, {"log", "v", 'v'}, {"exp", "v", 'v'},
{"morita_gamma", "v", 'v'}, {"sqrt", "v", 'v'}, {"pow", "vi", 'v'}, {"is_square", "v", 'b'},
{"teichmuller", "uus", 'v'}, {"from_integer", "ujs", 'v'}, {"from_rational", "ujjs", 'v'}, {"new", "", 0},
{"zero", "", 0}, {"valuation", "uj", 's'}, {"rational_valuation", "ujj", 'b'}, {"factorial_valuation", "uu", 'u'},
{"binomial_valuation", "uuu", 'u'}, {"padic_abs", "ujj", 'J'}, {"digits", "v", 'D'}, {"from_digits", "uiD", 'v'},
{"to_rational", "v", 'J'}, {"roots_mod_p", "uC", 'D'}, {"hensel_lift", "uusC", 'v'}, {"simple_roots", "usC", 'V'},
{"mahler_coefficients", "V", 'V'}, {"mahler_values", "V", 'V'}, {"hensel_lift_general", "uussC", 'v'}, {"newton_polygon", "uC", 'N'},
{"root_valuations", "uC", 'R'}, {"roots_in_zp", "usC", 'V'}, {"factorial_unit", "uus", 'v'}, {"factorial_padic", "uus", 'v'},
{"binomial_padic", "uuus", 'v'}, {"principal_unit", "v", 'v'}, {"unit_power", "vv", 'v'}, {"principal_root", "vu", 'v'},
{"nth_root_count", "uu", 'u'}, {"is_nth_power", "vu", 'b'}, {"nth_root", "vu", 'v'}, {"hilbert_symbol", "vv", 'b'},
{"square_class", "v", 'j'}, {"form_discriminant", "V", 'j'}, {"hasse_invariant", "V", 'b'}, {"is_isotropic", "V", 'b'},
};
static const struct { const char *name; XLOPER12 *(*call)(FARPROC, XLOPER12 *); } invocations[] = {
#define UDF(c, id, shape, help) {#c, invoke_##shape},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 *invoke(HMODULE dll, const char *name, XLOPER12 *args) {
    for (size_t i = 0; i < sizeof(invocations) / sizeof(*invocations); ++i) {
        if (strcmp(name, invocations[i].name) == 0) { char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name); FARPROC address = GetProcAddress(dll, symbol); if (address != NULL) { return invocations[i].call(address, args); } }
    }
    return NULL; }
/* Given invalid constructor fields, when called, then return #NUM! before narrowing. */
static void constructor_boundaries(HMODULE dll) {
    const double bad[] = {-9007199254740994.0, 9007199254740994.0, 1.5, (double)NAN, (double)INFINITY};
    const double valid[] = {5, -1, 3, 4};
    XLOPER12 args[4] = {0};
    for (size_t field = 0; field < 4; ++field) {
        for (size_t i = 0; i < sizeof(bad) / sizeof(*bad); ++i) {
            for (size_t j = 0; j < 4; ++j) { num_cell(&args[j], valid[j]); }
            num_cell(&args[field], bad[i]);
            const XLOPER12 *got = invoke(dll, "new", args);
            check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum);
            if (field < 2) {
                got = invoke(dll, "zero", args);
                check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum);
            }
        }
    }
    const double invalid[][4] = {{4, 0, 1, 4}, {5, 0, 5, 4}, {5, 0, 625, 4},
        {5, 0, 0, 4}, {5, 0, 1, 0}, {2, 0, 1, 63}, {2, -1073741825, 1, 2}, {2, 1073741825, 1, 2}};
    for (size_t i = 0; i < sizeof(invalid) / sizeof(*invalid); ++i) {
        for (size_t j = 0; j < 4; ++j) { num_cell(&args[j], invalid[i][j]); }
        const XLOPER12 *got = invoke(dll, "new", args);
        check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum);
    }
}
static int equal_cell(const XLOPER12 *a, const XLOPER12 *b) {
    if (a->xltype != b->xltype) { return 0; }
    if (b->xltype == xltypeStr) { size_t n = b->val.str[0]; return a->val.str != NULL && memcmp(a->val.str, b->val.str, (n + 1) * sizeof(XCHAR)) == 0; }
    uint64_t ab = 0; uint64_t bb = 0; memcpy(&ab, &a->val.num, sizeof(ab)); memcpy(&bb, &b->val.num, sizeof(bb)); return ab == bb; }
static int expected_numbers(char kind, const uint64_t *bits, size_t n, XLOPER12 *out, XCHAR text[][21]) {
    for (size_t i = 0; i < n; ++i) {
        double value = floating(bits[i]);
        if (kind == 'j' || kind == 'J') { if (i + 1 >= n || !signed_number(bits[i], bits[i + 1], &value)) { return 0; } num_cell(&out[i / 2], value); ++i; continue; }
        if (kind == 'D') { uint_cell(&out[i], bits[i], text[i]); continue; }
        if (kind == 'u' && !scalar_bits('u', bits + i, &value)) { return 0; }
        if (kind == 'R' && i % 3 == 0 && !scalar_bits('i', bits + i, &value)) { return 0; }
        if (kind == 'R' && i % 3 == 1) { uint_cell(&out[i], bits[i], text[i]); continue; }
        num_cell(&out[i], value);
    }
    return 1; }
static int compare_result(const XLOPER12 *got, char kind, const uint64_t *bits, size_t n) {
    XLOPER12 expected[2048] = {0}; XCHAR text[2048][21]; size_t count = n;
    if (kind == 'v' || kind == 'V') { (void)decode_values(bits, n, expected, text); }
    else if (!expected_numbers(kind, bits, n, expected, text)) { return got->xltype == xltypeErr && got->val.err == xlerrNum; }
    if (kind == 'j' || kind == 'J') { count /= 2; }
    if (kind == 'b' || kind == 's' || kind == 'u' || kind == 'j') { return count == 1 && equal_cell(got, expected); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count || got->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!equal_cell(&got->val.array.lparray[i], &expected[i])) { return 0; } } return 1; }
/* Given fixture output values, when reconstructed, then constructors preserve their fields. */
static void replay_constructors(HMODULE dll, const uint64_t *bits, size_t n) {
    if (n != 4 || bits[0] > UINT64_C(9007199254740992) || bits[1] > UINT64_C(9007199254740992)) { return; }
    XLOPER12 args[4] = {0};
    num_cell(&args[0], (double)bits[0]); num_cell(&args[1], floating(bits[2]));
    num_cell(&args[2], (double)bits[1]); num_cell(&args[3], floating(bits[3]));
    const XLOPER12 *got = invoke(dll, "new", args);
    check(got != NULL && compare_result(got, 'v', bits, n));
    rm_padic_value expected = {0};
    check(rm_padic_zero(bits[0], (int32_t)floating(bits[2]), &expected, NULL) == RM_PADIC_OK);
    got = invoke(dll, "zero", args); if (got != NULL) { same(got, &expected); } else { check(0); }
}
struct Replay { unsigned rows; unsigned skipped; unsigned unregistered; unsigned differences; unsigned valid[48]; };
static int mapped_error(const XLOPER12 *got, int status) { int kind = status & 255; return got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); }
static void reorder_polynomial(const char *layout, XLOPER12 *args) {
    size_t length = strlen(layout); if (length <= 2 || layout[length - 1] != 'C') { return; }
    XLOPER12 slice = args[length - 1]; for (size_t j = length - 1; j > 1; --j) { args[j] = args[j - 1]; } args[1] = slice; }
static void replay_fields(HMODULE dll, char **fields, struct Replay *r) {
    unsigned f = (unsigned)strtoul(fields[2], NULL, 10); if (f >= 48) { check(0); return; }
    const char *name = replay_functions[f].name; if (replay_functions[f].output == 0) { ++r->unregistered; return; }
    uint64_t input[2048]; uint64_t output[2048]; size_t ni = slots(fields[4], input); size_t no = slots(fields[5], output); XLOPER12 args[5] = {0};
    if (!decode_args(replay_functions[f].layout, input, ni, args)) { ++r->skipped; return; }
    reorder_polynomial(replay_functions[f].layout, args);
    const XLOPER12 *got = invoke(dll, name, args); int status = (int)strtol(fields[6], NULL, 10); int ok = 0;
    if (got != NULL) { ok = status == 0 ? compare_result(got, replay_functions[f].output, output, no) : mapped_error(got, status); }
    if (ok && status == 0) { ++r->valid[f]; if (replay_functions[f].output == 'v') { replay_constructors(dll, output, no); } }
    if (ok) { return; }
    if (r->differences < 10) { (void)printf("replay difference %s case %s status %d\n", name, fields[3], status); } ++r->differences; }
static void replay_line(HMODULE dll, char *line, struct Replay *r) {
    char *fields[8]; char *context = NULL; size_t columns = 0;
    for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && columns < 8; p = strtok_s(NULL, "\t\r\n", &context)) { fields[columns++] = p; }
    check(columns == 8); if (columns != 8) { return; } ++r->rows; replay_fields(dll, fields, r); }
/* Given fixture R lines, when replayed via exports, then bits and mapped errors agree. */
static void replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)printf("missing results file: %s\n", path); check(0); return; }
    char line[65536]; struct Replay r = {0}; unsigned end = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); }
        if (strncmp(line, "R\t", 2) == 0) { replay_line(dll, line, &r); }
    }
    check(ferror(file) == 0); check(fclose(file) == 0); check(r.rows == end && r.rows > 0); check(r.differences == 0);
    for (size_t i = 0; i < 48; ++i) { if (replay_functions[i].output != 0 && r.valid[i] == 0) { (void)printf("no valid replay: rm_padic_%s\n", replay_functions[i].name); check(0); } }
    (void)printf("XLL replay: %u lines, %u scalar-domain exemptions, %u unregistered, %u differences\n", r.rows, r.skipped, r.unregistered, r.differences); }
