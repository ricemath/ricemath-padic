// Source-generated P/Invoke declarations of ricemath_padic_capi.
using System.Runtime.InteropServices;

namespace RiceMath.Padic;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_padic_capi";

    [LibraryImport(Lib, EntryPoint = "rm_padic_version")]
    internal static partial nint Version();

    [LibraryImport(Lib, EntryPoint = "rm_padic_add")]
    internal static partial int Add(PadicValue* a, PadicValue* b, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_sub")]
    internal static partial int Sub(PadicValue* a, PadicValue* b, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_mul")]
    internal static partial int Mul(PadicValue* a, PadicValue* b, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_div")]
    internal static partial int Div(PadicValue* a, PadicValue* b, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_neg")]
    internal static partial int Neg(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_inverse")]
    internal static partial int Inverse(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_log")]
    internal static partial int Log(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_exp")]
    internal static partial int Exp(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_morita_gamma")]
    internal static partial int MoritaGamma(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_sqrt")]
    internal static partial int Sqrt(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_pow")]
    internal static partial int Pow(PadicValue* x, long e, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_is_square")]
    internal static partial int IsSquare(PadicValue* x, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_teichmuller")]
    internal static partial int Teichmuller(ulong p, ulong a, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_from_integer")]
    internal static partial int FromInteger(ulong p, NativeInt128* n, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_from_rational")]
    internal static partial int FromRational(ulong p, NativeInt128* num, NativeInt128* den, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_new")]
    internal static partial int New(ulong p, int val, ulong unit, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_zero")]
    internal static partial int Zero(ulong p, int absolutePrecision, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_valuation")]
    internal static partial int Valuation(ulong p, NativeInt128* n, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_rational_valuation")]
    internal static partial int RationalValuation(ulong p, NativeInt128* num, NativeInt128* den, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_factorial_valuation")]
    internal static partial int FactorialValuation(ulong p, ulong n, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_binomial_valuation")]
    internal static partial int BinomialValuation(ulong p, ulong n, ulong k, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_padic_abs")]
    internal static partial int PadicAbs(ulong p, NativeInt128* num, NativeInt128* den, NativeInt128* resultNum, NativeInt128* resultDen, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_digits")]
    internal static partial int Digits(PadicValue* x, ulong* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_from_digits")]
    internal static partial int FromDigits(ulong p, int val, ulong* digits, nuint digitsLen, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_to_rational")]
    internal static partial int ToRational(PadicValue* x, NativeInt128* resultNum, NativeInt128* resultDen, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_roots_mod_p")]
    internal static partial int RootsModP(ulong p, long* coeffs, nuint coeffsLen, ulong* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_hensel_lift")]
    internal static partial int HenselLift(ulong p, long* coeffs, nuint coeffsLen, ulong a0, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_simple_roots")]
    internal static partial int SimpleRoots(ulong p, long* coeffs, nuint coeffsLen, uint prec, PadicValue* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_mahler_coefficients")]
    internal static partial int MahlerCoefficients(PadicValue* values, nuint valuesLen, PadicValue* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_mahler_values")]
    internal static partial int MahlerValues(PadicValue* values, nuint valuesLen, PadicValue* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_hensel_lift_general")]
    internal static partial int HenselLiftGeneral(ulong p, long* coeffs, nuint coeffsLen, ulong a0, uint k, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_newton_polygon")]
    internal static partial int NewtonPolygon(ulong p, long* coeffs, nuint coeffsLen, Vertex* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_root_valuations")]
    internal static partial int RootValuations(ulong p, long* coeffs, nuint coeffsLen, RootValuation* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_roots_in_zp")]
    internal static partial int RootsInZp(ulong p, long* coeffs, nuint coeffsLen, uint prec, PadicValue* result, nuint resultLen, nuint* count, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_factorial_unit")]
    internal static partial int FactorialUnit(ulong p, ulong n, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_factorial_padic")]
    internal static partial int FactorialPadic(ulong p, ulong n, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_binomial_padic")]
    internal static partial int BinomialPadic(ulong p, ulong n, ulong k, uint prec, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_principal_unit")]
    internal static partial int PrincipalUnit(PadicValue* x, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_unit_power")]
    internal static partial int UnitPower(PadicValue* x, PadicValue* a, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_principal_root")]
    internal static partial int PrincipalRoot(PadicValue* x, ulong n, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_nth_root_count")]
    internal static partial int NthRootCount(ulong p, ulong n, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_is_nth_power")]
    internal static partial int IsNthPower(PadicValue* x, ulong n, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_nth_root")]
    internal static partial int NthRoot(PadicValue* x, ulong n, PadicValue* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_hilbert_symbol")]
    internal static partial int HilbertSymbol(PadicValue* a, PadicValue* b, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_square_class")]
    internal static partial int SquareClass(PadicValue* x, NativeInt128* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_form_discriminant")]
    internal static partial int FormDiscriminant(PadicValue* diag, nuint diagLen, NativeInt128* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_hasse_invariant")]
    internal static partial int HasseInvariant(PadicValue* diag, nuint diagLen, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_padic_is_isotropic")]
    internal static partial int IsIsotropic(PadicValue* diag, nuint diagLen, int* result, NativeDetail* detail);

}
