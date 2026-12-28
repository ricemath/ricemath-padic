import CRiceMathPadic

/// The kind of a failed call.
public enum PadicErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The detail that the library gives for a call. `set` has bit 1, 2, 4, 8 and 16 for
/// `expected`, `found`, `index`, `expectedValue` and `foundValue`.
public struct PadicErrorDetail: Sendable, Equatable {
    public let code: Int32
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    public let field: String
    public let reason: String
}

/// The error that a failed call throws.
public struct PadicError: Error, Sendable, Equatable, CustomStringConvertible {
    public let kind: PadicErrorKind
    public let detail: PadicErrorDetail
    public var description: String { "\(kind): \(detail.field): \(detail.reason) (code \(detail.code))" }
}

/// A p-adic number `p^val * unit + O(p^(val + prec))`. A zero has `unit = prec = 0`.
public struct PadicValue: Sendable, Equatable {
    public var p: UInt64
    public var unit: UInt64
    public var val: Int32
    public var prec: UInt32
    public init(p: UInt64, unit: UInt64, val: Int32, prec: UInt32) {
        self.p = p; self.unit = unit; self.val = val; self.prec = prec
    }
}

/// An exact fraction of two 128-bit integers.
public struct PadicRational: Sendable, Equatable {
    public let numerator: Int128
    public let denominator: Int128
    public init(numerator: Int128, denominator: Int128) { self.numerator = numerator; self.denominator = denominator }
}

/// The p-adic absolute value as an exact fraction of two unsigned 128-bit integers.
public struct PadicAbsolute: Sendable, Equatable {
    public let numerator: UInt128
    public let denominator: UInt128
    public init(numerator: UInt128, denominator: UInt128) { self.numerator = numerator; self.denominator = denominator }
}

/// A vertex of a Newton polygon.
public struct PadicVertex: Sendable, Equatable {
    public let degree: UInt32
    public let valuation: UInt32
    public init(degree: UInt32, valuation: UInt32) { self.degree = degree; self.valuation = valuation }
}

/// The valuation of a root, as `numerator / denominator`, with its multiplicity.
public struct PadicRootValuation: Sendable, Equatable {
    public let numerator: Int64
    public let denominator: UInt64
    public let multiplicity: UInt32
    public init(numerator: Int64, denominator: UInt64, multiplicity: UInt32) { self.numerator = numerator; self.denominator = denominator; self.multiplicity = multiplicity }
}

typealias CValue = rm_padic_value
typealias CInt128 = rm_padic_int128

extension PadicValue {
    var c: CValue { CValue(p: p, unit: unit, val: val, prec: prec) }
    init(_ v: CValue) { self.init(p: v.p, unit: v.unit, val: v.val, prec: v.prec) }
}

func cInt(_ n: Int128) -> CInt128 {
    let u = UInt128(truncatingIfNeeded: n)
    return CInt128(lo: UInt64(truncatingIfNeeded: u), hi: UInt64(truncatingIfNeeded: u >> 64))
}

func cInt(_ n: UInt128) -> CInt128 {
    CInt128(lo: UInt64(truncatingIfNeeded: n), hi: UInt64(truncatingIfNeeded: n >> 64))
}

func unsigned128(_ c: CInt128) -> UInt128 { (UInt128(c.hi) << 64) | UInt128(c.lo) }
func signed128(_ c: CInt128) -> Int128 { Int128(truncatingIfNeeded: unsigned128(c)) }

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func makeError(_ d: rm_padic_error_detail, _ code: Int32) -> PadicError {
    let kind = PadicErrorKind(rawValue: rm_padic_error_kind(code)) ?? .unknownError
    let detail = PadicErrorDetail(
        code: d.code, set: d.set, expected: d.expected, found: d.found, index: d.index,
        expectedValue: d.expected_value, foundValue: d.found_value,
        field: text(d.field), reason: text(d.reason))
    return PadicError(kind: kind, detail: detail)
}

/// Runs one C call with its own detail struct and throws when the code is not 0.
func call(_ body: (UnsafeMutablePointer<rm_padic_error_detail>) -> Int32) throws(PadicError) {
    var d = rm_padic_error_detail()
    let code = withUnsafeMutablePointer(to: &d) { body($0) }
    if code != 0 { throw makeError(d, code) }
}

func value(_ body: (UnsafeMutablePointer<CValue>, UnsafeMutablePointer<rm_padic_error_detail>) -> Int32) throws(PadicError) -> PadicValue {
    var out = CValue()
    try call { d in withUnsafeMutablePointer(to: &out) { body($0, d) } }
    return PadicValue(out)
}

func scalar<T: FixedWidthInteger>(_ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_padic_error_detail>) -> Int32) throws(PadicError) -> T {
    var out: T = 0
    try call { d in withUnsafeMutablePointer(to: &out) { body($0, d) } }
    return out
}

/// Collects an output array. `body` gets the buffer, its capacity, the count pointer and the detail.
func array<T>(_ capacity: Int, zero: T,
              _ body: (UnsafeMutablePointer<T>, Int, UnsafeMutablePointer<Int>, UnsafeMutablePointer<rm_padic_error_detail>) -> Int32) throws(PadicError) -> [T] {
    var buffer = [T](repeating: zero, count: max(capacity, 1))
    var count = 0
    try call { d in buffer.withUnsafeMutableBufferPointer { b in withUnsafeMutablePointer(to: &count) { body(b.baseAddress!, capacity, $0, d) } } }
    return Array(buffer.prefix(count))
}
