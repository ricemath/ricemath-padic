/* Given the C API in scope, when loaded, then every operation has a UDF. */
static void coverage(HMODULE dll) {
    const char *names[] = {"div", "inverse", "pow", "from_integer", "from_rational", "digits", "from_digits", "to_rational", "mahler_coefficients", "mahler_values", "roots_mod_p", "hensel_lift", "hensel_lift_general", "simple_roots", "newton_polygon", "root_valuations", "roots_in_zp", "sqrt", "is_square", "teichmuller", "hilbert_symbol", "square_class", "form_discriminant", "hasse_invariant", "is_isotropic", "log", "exp", "principal_unit", "unit_power", "principal_root", "nth_root_count", "is_nth_power", "nth_root", "valuation", "rational_valuation", "factorial_valuation", "binomial_valuation", "padic_abs", "morita_gamma", "factorial_unit", "factorial_padic", "binomial_padic"};
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        char symbol[80]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", names[i]);
        if (GetProcAddress(dll, symbol) == NULL) { (void)printf("missing C export UDF rm_padic_%s\n", names[i]); check(0); }
    }
}
