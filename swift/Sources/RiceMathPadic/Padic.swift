import CRiceMathPadic

func withArr<T, R>(_ a: [T], _ f: (UnsafePointer<T>, Int) -> R) -> R {
    a.withUnsafeBufferPointer { b in
        if let base = b.baseAddress { return f(base, b.count) }
        return withUnsafeTemporaryAllocation(of: T.self, capacity: 1) { f(UnsafePointer($0.baseAddress!), 0) }
    }
}

/// Calls for the p-adic library. Each function calls the C library and does no calculation.
/// A failed call throws ``PadicError``. All inputs and results are dimensionless.
public enum Padic {
    // MARK: arithmetic
    public static func add(_ a: PadicValue, _ b: PadicValue) throws(PadicError) -> PadicValue {
        var x = a.c, y = b.c
        return try value { rm_padic_add(&x, &y, $0, $1) }
    }
    public static func sub(_ a: PadicValue, _ b: PadicValue) throws(PadicError) -> PadicValue {
        var x = a.c, y = b.c
        return try value { rm_padic_sub(&x, &y, $0, $1) }
    }
    public static func mul(_ a: PadicValue, _ b: PadicValue) throws(PadicError) -> PadicValue {
        var x = a.c, y = b.c
        return try value { rm_padic_mul(&x, &y, $0, $1) }
    }
    public static func div(_ a: PadicValue, _ b: PadicValue) throws(PadicError) -> PadicValue {
        var x = a.c, y = b.c
        return try value { rm_padic_div(&x, &y, $0, $1) }
    }
    public static func neg(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_neg(&a, $0, $1) }
    }
    public static func inverse(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_inverse(&a, $0, $1) }
    }
    public static func log(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_log(&a, $0, $1) }
    }
    public static func exp(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_exp(&a, $0, $1) }
    }
    public static func moritaGamma(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_morita_gamma(&a, $0, $1) }
    }
    public static func sqrt(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_sqrt(&a, $0, $1) }
    }
    public static func pow(_ x: PadicValue, _ e: Int64) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_pow(&a, e, $0, $1) }
    }
    public static func isSquare(_ x: PadicValue) throws(PadicError) -> Bool {
        var a = x.c
        let r: Int32 = try scalar { rm_padic_is_square(&a, $0, $1) }
        return r != 0
    }

    // MARK: construction
    public static func teichmuller(p: UInt64, a: UInt64, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { rm_padic_teichmuller(p, a, prec, $0, $1) }
    }
    public static func fromInteger(p: UInt64, n: Int128, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        var c = cInt(n)
        return try value { rm_padic_from_integer(p, &c, prec, $0, $1) }
    }
    public static func fromRational(p: UInt64, num: Int128, den: Int128 = 1, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        var a = cInt(num), b = cInt(den)
        return try value { rm_padic_from_rational(p, &a, &b, prec, $0, $1) }
    }
    public static func newValue(p: UInt64, val: Int32, unit: UInt64, prec: UInt32) throws(PadicError) -> PadicValue {
        try value { rm_padic_new(p, val, unit, prec, $0, $1) }
    }
    public static func zero(p: UInt64, absolutePrecision: Int32) throws(PadicError) -> PadicValue {
        try value { rm_padic_zero(p, absolutePrecision, $0, $1) }
    }

    // MARK: valuation
    public static func valuation(p: UInt64, n: Int128) throws(PadicError) -> UInt32 {
        var c = cInt(n)
        return try scalar { rm_padic_valuation(p, &c, $0, $1) }
    }
    public static func rationalValuation(p: UInt64, num: Int128, den: Int128) throws(PadicError) -> Int32 {
        var a = cInt(num), b = cInt(den)
        return try scalar { rm_padic_rational_valuation(p, &a, &b, $0, $1) }
    }
    public static func factorialValuation(p: UInt64, n: UInt64) throws(PadicError) -> UInt64 {
        try scalar { rm_padic_factorial_valuation(p, n, $0, $1) }
    }
    public static func binomialValuation(p: UInt64, n: UInt64, k: UInt64) throws(PadicError) -> UInt64 {
        try scalar { rm_padic_binomial_valuation(p, n, k, $0, $1) }
    }
    public static func padicAbs(p: UInt64, num: Int128, den: Int128) throws(PadicError) -> PadicAbsolute {
        var a = cInt(num), b = cInt(den)
        var n = CInt128(), d = CInt128()
        try call { rm_padic_padic_abs(p, &a, &b, &n, &d, $0) }
        return PadicAbsolute(numerator: unsigned128(n), denominator: unsigned128(d))
    }

    // MARK: expansion
    public static func digits(_ x: PadicValue, capacity: Int = 62) throws(PadicError) -> [UInt64] {
        var a = x.c
        return try array(capacity, zero: UInt64(0)) { rm_padic_digits(&a, $0, $1, $2, $3) }
    }
    public static func fromDigits(p: UInt64, val: Int32, digits: [UInt64]) throws(PadicError) -> PadicValue {
        try value { out, d in withArr(digits) { rm_padic_from_digits(p, val, $0, $1, out, d) } }
    }
    public static func toRational(_ x: PadicValue) throws(PadicError) -> PadicRational {
        var a = x.c
        var n = CInt128(), d = CInt128()
        try call { rm_padic_to_rational(&a, &n, &d, $0) }
        return PadicRational(numerator: signed128(n), denominator: signed128(d))
    }

    // MARK: polynomials
    public static func rootsModP(p: UInt64, coeffs: [Int64], capacity: Int? = nil) throws(PadicError) -> [UInt64] {
        try array(capacity ?? coeffs.count, zero: UInt64(0)) { out, cap, count, d in
            withArr(coeffs) { rm_padic_roots_mod_p(p, $0, $1, out, cap, count, d) }
        }
    }
    public static func henselLift(p: UInt64, coeffs: [Int64], a0: UInt64, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { out, d in withArr(coeffs) { rm_padic_hensel_lift(p, $0, $1, a0, prec, out, d) } }
    }
    public static func simpleRoots(p: UInt64, coeffs: [Int64], prec: UInt32 = 20, capacity: Int? = nil) throws(PadicError) -> [PadicValue] {
        let r = try array(capacity ?? coeffs.count, zero: CValue()) { out, cap, count, d in
            withArr(coeffs) { rm_padic_simple_roots(p, $0, $1, prec, out, cap, count, d) }
        }
        return r.map(PadicValue.init)
    }
    public static func mahlerCoefficients(_ values: [PadicValue], capacity: Int? = nil) throws(PadicError) -> [PadicValue] {
        let r = try array(capacity ?? values.count, zero: CValue()) { out, cap, count, d in
            withArr(values.map(\.c)) { rm_padic_mahler_coefficients($0, $1, out, cap, count, d) }
        }
        return r.map(PadicValue.init)
    }
    public static func mahlerValues(_ values: [PadicValue], capacity: Int? = nil) throws(PadicError) -> [PadicValue] {
        let r = try array(capacity ?? values.count, zero: CValue()) { out, cap, count, d in
            withArr(values.map(\.c)) { rm_padic_mahler_values($0, $1, out, cap, count, d) }
        }
        return r.map(PadicValue.init)
    }
    public static func henselLiftGeneral(p: UInt64, coeffs: [Int64], a0: UInt64, k: UInt32, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { out, d in withArr(coeffs) { rm_padic_hensel_lift_general(p, $0, $1, a0, k, prec, out, d) } }
    }
    public static func newtonPolygon(p: UInt64, coeffs: [Int64], capacity: Int? = nil) throws(PadicError) -> [PadicVertex] {
        let r = try array(capacity ?? coeffs.count, zero: rm_padic_vertex()) { out, cap, count, d in
            withArr(coeffs) { rm_padic_newton_polygon(p, $0, $1, out, cap, count, d) }
        }
        return r.map { PadicVertex(degree: $0.degree, valuation: $0.valuation) }
    }
    public static func rootValuations(p: UInt64, coeffs: [Int64], capacity: Int? = nil) throws(PadicError) -> [PadicRootValuation] {
        let r = try array(capacity ?? coeffs.count, zero: rm_padic_root_valuation()) { out, cap, count, d in
            withArr(coeffs) { rm_padic_root_valuations(p, $0, $1, out, cap, count, d) }
        }
        return r.map { PadicRootValuation(numerator: $0.numerator, denominator: $0.denominator, multiplicity: $0.multiplicity) }
    }
    public static func rootsInZp(p: UInt64, coeffs: [Int64], prec: UInt32 = 20, capacity: Int? = nil) throws(PadicError) -> [PadicValue] {
        let r = try array(capacity ?? coeffs.count, zero: CValue()) { out, cap, count, d in
            withArr(coeffs) { rm_padic_roots_in_zp(p, $0, $1, prec, out, cap, count, d) }
        }
        return r.map(PadicValue.init)
    }

    // MARK: factorials, roots, forms
    public static func factorialUnit(p: UInt64, n: UInt64, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { rm_padic_factorial_unit(p, n, prec, $0, $1) }
    }
    public static func factorialPadic(p: UInt64, n: UInt64, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { rm_padic_factorial_padic(p, n, prec, $0, $1) }
    }
    public static func binomialPadic(p: UInt64, n: UInt64, k: UInt64, prec: UInt32 = 20) throws(PadicError) -> PadicValue {
        try value { rm_padic_binomial_padic(p, n, k, prec, $0, $1) }
    }
    public static func principalUnit(_ x: PadicValue) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_principal_unit(&a, $0, $1) }
    }
    public static func unitPower(_ x: PadicValue, _ a: PadicValue) throws(PadicError) -> PadicValue {
        var u = x.c, v = a.c
        return try value { rm_padic_unit_power(&u, &v, $0, $1) }
    }
    public static func principalRoot(_ x: PadicValue, n: UInt64) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_principal_root(&a, n, $0, $1) }
    }
    public static func nthRootCount(p: UInt64, n: UInt64) throws(PadicError) -> UInt64 {
        try scalar { rm_padic_nth_root_count(p, n, $0, $1) }
    }
    public static func isNthPower(_ x: PadicValue, n: UInt64) throws(PadicError) -> Bool {
        var a = x.c
        let r: Int32 = try scalar { rm_padic_is_nth_power(&a, n, $0, $1) }
        return r != 0
    }
    public static func nthRoot(_ x: PadicValue, n: UInt64) throws(PadicError) -> PadicValue {
        var a = x.c
        return try value { rm_padic_nth_root(&a, n, $0, $1) }
    }
    public static func hilbertSymbol(_ a: PadicValue, _ b: PadicValue) throws(PadicError) -> Int32 {
        var x = a.c, y = b.c
        return try scalar { rm_padic_hilbert_symbol(&x, &y, $0, $1) }
    }
    public static func squareClass(_ x: PadicValue) throws(PadicError) -> Int128 {
        var a = x.c
        var out = CInt128()
        try call { rm_padic_square_class(&a, &out, $0) }
        return signed128(out)
    }
    public static func formDiscriminant(_ diag: [PadicValue]) throws(PadicError) -> Int128 {
        var out = CInt128()
        try call { d in withArr(diag.map(\.c)) { rm_padic_form_discriminant($0, $1, &out, d) } }
        return signed128(out)
    }
    public static func hasseInvariant(_ diag: [PadicValue]) throws(PadicError) -> Int32 {
        try scalar { out, d in withArr(diag.map(\.c)) { rm_padic_hasse_invariant($0, $1, out, d) } }
    }
    public static func isIsotropic(_ diag: [PadicValue]) throws(PadicError) -> Bool {
        let r: Int32 = try scalar { out, d in withArr(diag.map(\.c)) { rm_padic_is_isotropic($0, $1, out, d) } }
        return r != 0
    }

    // MARK: status
    public static func errorKind(code: Int32) -> PadicErrorKind {
        PadicErrorKind(rawValue: rm_padic_error_kind(code)) ?? .unknownError
    }
    public static func errorKindName(code: Int32) -> String {
        String(cString: rm_padic_error_kind_name(code))
    }
    public static func version() -> String { String(cString: rm_padic_version()) }
}
