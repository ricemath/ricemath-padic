/* Given the C API in scope, when loaded, then every operation has a UDF. */
static void coverage(HMODULE dll) {
    const char *names[] = {"div", "inverse", "pow", "from_integer", "from_rational", "digits", "from_digits", "to_rational", "mahler_coefficients", "mahler_values", "roots_mod_p", "hensel_lift", "hensel_lift_general", "simple_roots", "newton_polygon", "root_valuations", "roots_in_zp", "sqrt", "is_square", "teichmuller", "hilbert_symbol", "square_class", "form_discriminant", "hasse_invariant", "is_isotropic", "log", "exp", "principal_unit", "unit_power", "principal_root", "nth_root_count", "is_nth_power", "nth_root", "valuation", "rational_valuation", "factorial_valuation", "binomial_valuation", "padic_abs", "morita_gamma", "factorial_unit", "factorial_padic", "binomial_padic"};
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", names[i]);
        if (GetProcAddress(dll, symbol) == NULL) { (void)printf("missing C export UDF rm_padic_%s\n", names[i]); check(0); }
    }
}
static size_t slots(char *field, uint64_t *out) {
    if (strcmp(field, "-") == 0) { return 0; }
    size_t n = 0; char *context = NULL;
    for (char *p = strtok_s(field, ",", &context); p != NULL && n < 2048; p = strtok_s(NULL, ",", &context)) {
        char *end = NULL; out[n++] = strtoull(p, &end, 16); check(end != p && *end == '\0');
    }
    return n;
}
static double floating(uint64_t bits) { double n = 0; memcpy(&n, &bits, sizeof(n)); return n; }
static void num_cell(XLOPER12 *out, double n) { out->xltype = xltypeNum; out->val.num = n; }
static void multi_cell(XLOPER12 *out, XLOPER12 *data, size_t n, size_t width) {
    out->xltype = xltypeMulti; out->val.array.lparray = data; out->val.array.rows = (int32_t)(n / width); out->val.array.columns = (int32_t)width;
}
static int signed_number(uint64_t lo, uint64_t hi, double *out) {
    int64_t v = 0; memcpy(&v, &lo, sizeof(v));
    if (hi == 0 && lo <= UINT64_C(9007199254740992)) { *out = (double)lo; return 1; }
    if (hi == UINT64_MAX && v < 0 && v >= -INT64_C(9007199254740992)) { *out = (double)v; return 1; }
    return 0;
}
static void uint_cell(XLOPER12 *cell, uint64_t n, XCHAR *buffer) {
    if (n <= UINT64_C(9007199254740991)) { num_cell(cell, (double)n); return; }
    char text[21]; int length = snprintf(text, sizeof(text), "%llu", (unsigned long long)n); check(length > 0 && length <= 20);
    buffer[0] = (XCHAR)length; for (int j = 0; j < length; ++j) { buffer[j + 1] = (XCHAR)(unsigned char)text[j]; }
    cell->xltype = xltypeStr; cell->val.str = buffer;
}
static size_t decode_values(const uint64_t *bits, size_t n, XLOPER12 *out, XCHAR text[][21]) {
    check(n % 4 == 0);
    for (size_t i = 0; i + 3 < n; i += 4) {
        uint_cell(&out[i], bits[i], text[i]); num_cell(&out[i + 1], floating(bits[i + 2]));
        uint_cell(&out[i + 2], bits[i + 1], text[i + 2]); num_cell(&out[i + 3], floating(bits[i + 3]));
    }
    return n;
}
/* Exempt precisely scalar integers outside [-2^53,2^53], independently of case names. */
static int decode_args(const char *layout, const uint64_t *bits, size_t n, XLOPER12 *args, XLOPER12 *data, XCHAR text[][21]) {
    size_t pos = 0; size_t used = 0;
    for (size_t i = 0; layout[i] != '\0'; ++i) {
        char kind = layout[i]; size_t count = kind == 'v' ? 4 : 1; double value = 0;
        if (kind == 'C' || kind == 'D' || kind == 'V') { count = n - pos; }
        if (pos + count > n) { check(0); return 0; }
        if (kind == 'v' || kind == 'V') {
            (void)decode_values(bits + pos, count, data + used, text + used); multi_cell(&args[i], data + used, count, 4); used += count;
        } else if (kind == 'C' || kind == 'D') {
            for (size_t j = 0; j < count; ++j) {
                int64_t signed_value = 0; memcpy(&signed_value, &bits[pos + j], sizeof(signed_value));
                value = kind == 'C' ? (double)signed_value : (double)bits[pos + j];
                if (fabs(value) > 9007199254740992.0) { return 0; } num_cell(&data[used + j], value);
            }
            multi_cell(&args[i], data + used, count, count == 0 ? 1 : count); used += count;
        } else {
            if (kind == 'j') { if (pos + 2 > n || !signed_number(bits[pos], bits[pos + 1], &value)) { return 0; } count = 2; }
            else if (kind == 's') { value = floating(bits[pos]); }
            else if (kind == 'i') { int64_t v = 0; memcpy(&v, &bits[pos], sizeof(v)); value = (double)v; }
            else { value = (double)bits[pos]; }
            if (fabs(value) > 9007199254740992.0) { return 0; } num_cell(&args[i], value);
        }
        pos += count;
    }
    check(pos == n); return pos == n;
}
static XLOPER12 *invoke_BINARY(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0], &args[1]); }
static XLOPER12 *invoke_UNARY(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S2(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S3(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S4(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num); }
static XLOPER12 *invoke_S5(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S6(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, &args[2]); }
static XLOPER12 *invoke_S7(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S8(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S9(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S10(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num, args[3].val.num); }
static XLOPER12 *invoke_S11(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num, args[3].val.num, args[4].val.num); }
static XLOPER12 *invoke_S12(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1], args[2].val.num); }
static XLOPER12 *invoke_S13(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S14(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, &args[1]); }
static XLOPER12 *invoke_S15(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S16(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S17(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0], &args[1]); }
static XLOPER12 *invoke_S18(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S19(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S20(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0]); }
static XLOPER12 *invoke_S21(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S22(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num); }
static XLOPER12 *invoke_S23(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, double); Call call; memcpy(&call, &address, sizeof(call)); return call(&args[0], args[1].val.num); }
static XLOPER12 *invoke_S24(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num); }
static XLOPER12 *invoke_S25(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S26(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S27(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num); }
static XLOPER12 *invoke_S28(FARPROC address, XLOPER12 *args) { typedef XLOPER12 *(WINAPI *Call)(double, double, double, double); Call call; memcpy(&call, &address, sizeof(call)); return call(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num); }
static const struct { const char *name; const char *layout; char output; } replay_functions[] = {
    {"add", "vv", 'v'},
    {"sub", "vv", 'v'},
    {"mul", "vv", 'v'},
    {"div", "vv", 'v'},
    {"neg", "v", 'v'},
    {"inverse", "v", 'v'},
    {"log", "v", 'v'},
    {"exp", "v", 'v'},
    {"morita_gamma", "v", 'v'},
    {"sqrt", "v", 'v'},
    {"pow", "vi", 'v'},
    {"is_square", "v", 'b'},
    {"teichmuller", "uus", 'v'},
    {"from_integer", "ujs", 'v'},
    {"from_rational", "ujjs", 'v'},
    {"new", "", 0},
    {"zero", "", 0},
    {"valuation", "uj", 's'},
    {"rational_valuation", "ujj", 'b'},
    {"factorial_valuation", "uu", 'u'},
    {"binomial_valuation", "uuu", 'u'},
    {"padic_abs", "ujj", 'J'},
    {"digits", "v", 'D'},
    {"from_digits", "uiD", 'v'},
    {"to_rational", "v", 'J'},
    {"roots_mod_p", "uC", 'D'},
    {"hensel_lift", "uusC", 'v'},
    {"simple_roots", "usC", 'V'},
    {"mahler_coefficients", "V", 'V'},
    {"mahler_values", "V", 'V'},
    {"hensel_lift_general", "uussC", 'v'},
    {"newton_polygon", "uC", 'N'},
    {"root_valuations", "uC", 'R'},
    {"roots_in_zp", "usC", 'V'},
    {"factorial_unit", "uus", 'v'},
    {"factorial_padic", "uus", 'v'},
    {"binomial_padic", "uuus", 'v'},
    {"principal_unit", "v", 'v'},
    {"unit_power", "vv", 'v'},
    {"principal_root", "vu", 'v'},
    {"nth_root_count", "uu", 'u'},
    {"is_nth_power", "vu", 'b'},
    {"nth_root", "vu", 'v'},
    {"hilbert_symbol", "vv", 'b'},
    {"square_class", "v", 'j'},
    {"form_discriminant", "V", 'j'},
    {"hasse_invariant", "V", 'b'},
    {"is_isotropic", "V", 'b'},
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
    return NULL;
}
static int equal_cell(const XLOPER12 *a, const XLOPER12 *b) {
    if (a->xltype != b->xltype) { return 0; }
    if (b->xltype == xltypeStr) { size_t n = b->val.str[0]; return a->val.str != NULL && memcmp(a->val.str, b->val.str, (n + 1) * sizeof(XCHAR)) == 0; }
    uint64_t ab = 0; uint64_t bb = 0; memcpy(&ab, &a->val.num, sizeof(ab)); memcpy(&bb, &b->val.num, sizeof(bb)); return ab == bb;
}
static int compare_result(const XLOPER12 *got, char kind, const uint64_t *bits, size_t n) {
    XLOPER12 expected[2048] = {0}; XCHAR text[2048][21]; size_t count = n; int domain = 1;
    if (kind == 'v' || kind == 'V') { (void)decode_values(bits, n, expected, text); }
    else {
        for (size_t i = 0; i < n; ++i) {
            double value = floating(bits[i]);
            if (kind == 'j' || kind == 'J') { domain &= i + 1 < n && signed_number(bits[i], bits[i + 1], &value); num_cell(&expected[i / 2], value); ++i; }
            else if (kind == 'D') { uint_cell(&expected[i], bits[i], text[i]); }
            else {
                if (kind == 'u') { value = (double)bits[i]; }
                if (kind == 'R' && i % 3 == 0) { int64_t v = 0; memcpy(&v, &bits[i], sizeof(v)); value = (double)v; }
                if (kind == 'R' && i % 3 == 1) { value = (double)bits[i]; }
                num_cell(&expected[i], value); if (fabs(value) > 9007199254740992.0) { domain = 0; }
            }
        }
    }
    if (!domain) { return got->xltype == xltypeErr && got->val.err == xlerrNum; }
    if (kind == 'j' || kind == 'J') { count /= 2; }
    if (kind == 'b' || kind == 's' || kind == 'u' || kind == 'j') { return count == 1 && equal_cell(got, expected); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count || got->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!equal_cell(&got->val.array.lparray[i], &expected[i])) { return 0; } } return 1;
}
/* Given fixture R lines, when replayed via exports, then bits and mapped errors agree. */
static void replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)printf("missing results file: %s\n", path); check(0); return; }
    char line[65536]; unsigned rows = 0; unsigned skipped = 0; unsigned unregistered = 0; unsigned differences = 0; unsigned end = 0; unsigned valid[48] = {0};
    while (fgets(line, sizeof(line), file) != NULL) {
        if (sscanf(line, "END %u", &end) == 1) { continue; } if (strncmp(line, "R\t", 2) != 0) { continue; }
        char *fields[8]; char *context = NULL; size_t columns = 0;
        for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && columns < 8; p = strtok_s(NULL, "\t\r\n", &context)) { fields[columns++] = p; }
        check(columns == 8); if (columns != 8) { continue; } ++rows;
        unsigned f = (unsigned)strtoul(fields[2], NULL, 10); if (f >= 48) { check(0); continue; }
        const char *name = replay_functions[f].name; if (replay_functions[f].output == 0) { ++unregistered; continue; }
        uint64_t input[2048]; uint64_t output[2048]; size_t ni = slots(fields[4], input); size_t no = slots(fields[5], output);
        XLOPER12 args[5] = {0}; XLOPER12 data[2048] = {0}; XCHAR text[2048][21];
        if (!decode_args(replay_functions[f].layout, input, ni, args, data, text)) { ++skipped; continue; }
        /* Polynomial wire scalars precede the coefficient slice; C/Excel put it second. */
        size_t length = strlen(replay_functions[f].layout);
        if (length > 2 && replay_functions[f].layout[length - 1] == 'C') { XLOPER12 slice = args[length - 1]; for (size_t j = length - 1; j > 1; --j) { args[j] = args[j - 1]; } args[1] = slice; }
        const XLOPER12 *got = invoke(dll, name, args); int status = (int)strtol(fields[6], NULL, 10); int ok = 0;
        if (got != NULL) { if (status == 0) { ok = compare_result(got, replay_functions[f].output, output, no); if (ok) { ++valid[f]; } }
            else { int kind = status & 255; ok = got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); } }
        if (!ok) { if (differences < 10) { (void)printf("replay difference %s case %s status %d\n", name, fields[3], status); } ++differences; }
    }
    check(ferror(file) == 0); check(fclose(file) == 0); check(rows == end && rows > 0); check(differences == 0);
    for (size_t i = 0; i < 48; ++i) { if (replay_functions[i].output != 0 && valid[i] == 0) { (void)printf("no valid replay: rm_padic_%s\n", replay_functions[i].name); check(0); } }
    (void)printf("XLL replay: %u lines, %u scalar-domain exemptions, %u unregistered, %u differences\n", rows, skipped, unregistered, differences);
}
