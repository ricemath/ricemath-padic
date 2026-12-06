/* Given the guide, when the harness runs, then registered IDs and examples agree. */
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
    XLOPER12 cells[4] = {0}; XLOPER12 input = {0}; row(&input, cells);
    XLOPER12 args[4] = {0};
    FARPROC address = GetProcAddress(dll, "xll_add");
    if (address == NULL || !docs_format(output[0], 256, "PADIC.ADD({5,-1,3,4},{5,-1,3,4})",
                                      invoke_BINARY(address, (XLOPER12[]){input, input}))) { return 0; }
    address = GetProcAddress(dll, "xll_from_rational");
    num_cell(&args[0], 5); num_cell(&args[1], 1); num_cell(&args[2], 3); num_cell(&args[3], 4);
    if (address == NULL || !docs_format(output[1], 256, "PADIC.FROM_RATIONAL(5,1,3,4)",
                                      invoke_S4(address, args))) { return 0; }
    address = GetProcAddress(dll, "xll_valuation");
    num_cell(&args[0], 5); num_cell(&args[1], 3125);
    if (address == NULL || !docs_format(output[2], 256, "PADIC.VALUATION(5,3125)",
                                      invoke_S24(address, args))) { return 0; }
    num_cell(&args[1], 0);
    if (!docs_format(output[3], 256, "PADIC.VALUATION(5,0)", invoke_S24(address, args))) { return 0; }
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
    for (size_t i = 0; i < sizeof(expected_rows) / sizeof(*expected_rows); ++i) {
        const char *id = expected_rows[i][3]; size_t length = strlen(id);
        if (strncmp(line + 3, id, length) != 0) {
            continue;
        }
        if (strncmp(line + 3 + length, "` |", 3) != 0) { continue; }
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
static void docs_check(HMODULE dll) {
    char output[4][256] = {{0}};
    if (!docs_example(dll, output)) { (void)puts("XLL documentation example failed"); check(0); return; }
    const char *lines[] = {output[0], output[1], output[2], output[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("docs/excel-xll.md: missing or unreadable"); check(0); return; }
    char line[2048]; size_t line_number = 0; uint64_t seen = 0; unsigned examples = 0;
    while (docs_readline(file, line, sizeof(line))) {
        ++line_number;
        if (!docs_id(line, &seen)) {
            (void)printf("docs/excel-xll.md:%llu: unknown or duplicate function: %s\n", (unsigned long long)line_number, line);
            check(0); break;
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples; if (!docs_compare(file, lines, &line_number)) { check(0); break; }
        }
    }
    if (seen != (UINT64_C(1) << (sizeof(expected_rows) / sizeof(*expected_rows))) - 1 || examples != 1) {
        (void)puts("docs/excel-xll.md: incomplete function table or missing/duplicate example"); check(0);
    }
    check(feof(file) && !ferror(file)); check(fclose(file) == 0);
}
