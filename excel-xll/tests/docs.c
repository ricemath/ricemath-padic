/* Given the guide, when the harness runs, then registered IDs and examples agree. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include "docs.h"
#include "xll_abi.h"
#include <stdio.h>
#include <stdint.h>
#include <limits.h>
#include <string.h>
static const char *const docs_ids[] = {
#define UDF(c, id, shape, help) "PADIC." #id,
#include "udf_list.h"
#undef UDF
};
typedef XLOPER12 *(WINAPI *DocsBinary)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *DocsS4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *DocsS24)(double, double);
static void docs_num(XLOPER12 *out, double n) { out->xltype = xltypeNum; out->val.num = n; }
static void docs_row(XLOPER12 *out, XLOPER12 *cells) {
    const double numbers[] = {5, -1, 3, 4};
    for (size_t i = 0; i < 4; ++i) { docs_num(&cells[i], numbers[i]); }
    out->xltype = xltypeMulti; out->val.array.lparray = cells;
    out->val.array.rows = 1; out->val.array.columns = 4;
}
static int docs_format(char *out, size_t capacity, const char *label, const XLOPER12 *value) {
    if (value == NULL) { return 0; }
    int length = -1;
    if (value->xltype == xltypeNum) {
        length = snprintf(out, capacity, "%s = %.12g", label, value->val.num);
    } else if (value->xltype == xltypeErr && value->val.err == xlerrNum) {
        length = snprintf(out, capacity, "%s = #NUM!", label);
    } else if (value->xltype == xltypeMulti && value->val.array.rows == 1 &&
               value->val.array.columns == 4 && value->val.array.lparray != NULL) {
        const XLOPER12 *data = value->val.array.lparray;
        for (size_t i = 0; i < 4; ++i) { if (data[i].xltype != xltypeNum) { return 0; } }
        length = snprintf(out, capacity, "%s = [%.12g, %.12g, %.12g, %.12g]", label,
                          data[0].val.num, data[1].val.num, data[2].val.num, data[3].val.num);
    }
    return length >= 0 && (size_t)length < capacity;
}
static int docs_example(HMODULE dll, char output[4][256]) {
    XLOPER12 cells[4] = {0}; XLOPER12 input = {0}; docs_row(&input, cells);
    FARPROC address = GetProcAddress(dll, "xll_add");
    DocsBinary add; DocsS4 from; DocsS24 val;
    if (address == NULL) { return 0; }
    memcpy((void *)&add, (const void *)&address, sizeof(add));
    if (!docs_format(output[0], 256, "PADIC.ADD({5,-1,3,4},{5,-1,3,4})", add(&input, &input))) { return 0; }
    address = GetProcAddress(dll, "xll_from_rational");
    if (address == NULL) { return 0; }
    memcpy((void *)&from, (const void *)&address, sizeof(from));
    if (!docs_format(output[1], 256, "PADIC.FROM_RATIONAL(5,1,3,4)", from(5, 1, 3, 4))) { return 0; }
    address = GetProcAddress(dll, "xll_valuation");
    if (address == NULL) { return 0; }
    memcpy((void *)&val, (const void *)&address, sizeof(val));
    if (!docs_format(output[2], 256, "PADIC.VALUATION(5,3125)", val(5, 3125))) { return 0; }
    if (!docs_format(output[3], 256, "PADIC.VALUATION(5,0)", val(5, 0))) { return 0; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(output[i]); }
    return 1;
}
static int docs_readline(FILE *file, char *line, size_t capacity) {
    if (capacity > INT_MAX || fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strlen(line);
    if (length > 0 && line[length - 1] != '\n' && !feof(file)) { return 0; }
    size_t end = strcspn(line, "\r\n");
    if (end >= capacity) { return 0; }
    line[end] = '\0'; return 1;
}
static int docs_id(const char *line, uint64_t *seen) {
    if (strncmp(line, "| `PADIC.", 9) != 0) { return 1; }
    for (size_t i = 0; i < sizeof(docs_ids) / sizeof(*docs_ids); ++i) {
        size_t length = strlen(docs_ids[i]);
        if (strncmp(line + 3, docs_ids[i], length) != 0 || strncmp(line + 3 + length, "` |", 3) != 0) { continue; }
        uint64_t bit = UINT64_C(1) << i;
        if ((*seen & bit) != 0) { return 0; }
        *seen |= bit; return 1;
    }
    return 0;
}
static int docs_compare(FILE *file, const char *const output[4], size_t *line_number) {
    char line[2048] = {0};
    const char *lines[] = {"```text", output[0], output[1], output[2], output[3], "```"};
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = lines[i];
        int read = docs_readline(file, line, sizeof(line)); ++*line_number;
        if (!read || strcmp(line, expected) != 0) {
            (void)printf("docs/excel-xll.md:%llu: expected: %s\nfound: %s\n",
                         (unsigned long long)*line_number, expected, read ? line : "<end or invalid line>"); return 0;
        }
    }
    return 1;
}
/* Given a missing guide or changed example line, when checked, then fail with its location. */
int docs_check(HMODULE dll) {
    int failures = 0;
    char output[4][256] = {{0}};
    if (!docs_example(dll, output)) { (void)puts("XLL documentation example failed"); ++failures; return failures; }
    const char *lines[] = {output[0], output[1], output[2], output[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("docs/excel-xll.md: missing or unreadable"); ++failures; return failures; }
    char line[2048]; size_t line_number = 0; uint64_t seen = 0; unsigned examples = 0;
    while (docs_readline(file, line, sizeof(line))) {
        ++line_number;
        if (!docs_id(line, &seen)) {
            (void)printf("docs/excel-xll.md:%llu: unknown or duplicate function: %s\n", (unsigned long long)line_number, line);
            ++failures; break;
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples; if (!docs_compare(file, lines, &line_number)) { ++failures; break; }
        }
    }
    if (seen != (UINT64_C(1) << (sizeof(docs_ids) / sizeof(*docs_ids))) - 1 || examples != 1) {
        (void)puts("docs/excel-xll.md: incomplete function table or missing/duplicate example"); ++failures;
    }
    if (!feof(file) || ferror(file)) { ++failures; }
    if (fclose(file) != 0) { ++failures; }
    return failures;
}
