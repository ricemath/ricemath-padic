import Foundation
import RiceMathPadic
import XCTest

/// Replays the rows that the Java replay test uses. Every result bit is equal (the same tolerance
/// as the Java test). The library has no `float` or uncertain form, so there is only the `double` pass.
final class ReplayTests: XCTestCase {
    struct Failure: Error, CustomStringConvertible { let description: String }

    /// The native slots of one row, read in the order of the input layout.
    struct Slots {
        var rest: [UInt64]
        mutating func raw() throws -> UInt64 {
            guard !rest.isEmpty else { throw Failure(description: "Missing native slot") }
            return rest.removeFirst()
        }
        mutating func small() throws -> Int { Int(Double(bitPattern: try raw())) }
        mutating func int128() throws -> Int128 {
            let lo = try raw(), hi = try raw()
            return Int128(truncatingIfNeeded: (UInt128(hi) << 64) | UInt128(lo))
        }
        mutating func value() throws -> PadicValue {
            let p = try raw(), unit = try raw()
            let val = Int32(try small()), prec = UInt32(try small())
            return PadicValue(p: p, unit: unit, val: val, prec: prec)
        }
        mutating func values() throws -> [PadicValue] {
            var out: [PadicValue] = []
            while !rest.isEmpty { out.append(try value()) }
            return out
        }
        mutating func all() -> [UInt64] { let r = rest; rest = []; return r }
    }

    static func slots(_ text: String) -> [UInt64] {
        text == "-" ? [] : text.split(separator: ",").map { UInt64($0, radix: 16)! }
    }

    static func small(_ n: Int) -> UInt64 { Double(n).bitPattern }
    static func bits(_ v: PadicValue) -> [UInt64] {
        [v.p, v.unit, small(Int(v.val)), small(Int(v.prec))]
    }
    static func bits(_ n: Int128) -> [UInt64] {
        let u = UInt128(truncatingIfNeeded: n)
        return [UInt64(truncatingIfNeeded: u), UInt64(truncatingIfNeeded: u >> 64)]
    }
    static func bits(_ n: UInt128) -> [UInt64] { [UInt64(truncatingIfNeeded: n), UInt64(truncatingIfNeeded: n >> 64)] }
    static func bits(_ b: Bool) -> [UInt64] { [small(b ? 1 : 0)] }

    static let names = [
        "add", "sub", "mul", "div", "neg", "inverse", "log", "exp", "moritaGamma", "sqrt", "pow", "isSquare",
        "teichmuller", "fromInteger", "fromRational", "valuation", "rationalValuation", "factorialValuation",
        "binomialValuation", "padicAbs", "digits", "fromDigits", "toRational", "rootsModP", "henselLift",
        "simpleRoots", "mahlerCoefficients", "mahlerValues", "henselLiftGeneral", "newtonPolygon",
        "rootValuations", "rootsInZp", "factorialUnit", "factorialPadic", "binomialPadic", "principalUnit",
        "unitPower", "principalRoot", "nthRootCount", "isNthPower", "nthRoot", "hilbertSymbol", "squareClass",
        "formDiscriminant", "hasseInvariant", "isIsotropic",
    ]
    /// Functions of the Swift package that no fixture row replays.
    static let noReplayData = ["zero", "newValue", "errorKind", "errorKindName", "version"]

    /// Runs one function number with the decoded input and gives the bits of the result.
    static func run(_ number: Int, _ s: inout Slots) throws(PadicError) -> [UInt64] {
        func v() -> PadicValue { (try? s.value()) ?? PadicValue(p: 0, unit: 0, val: 0, prec: 0) }
        func u() -> UInt64 { (try? s.raw()) ?? 0 }
        func sm() -> Int { (try? s.small()) ?? 0 }
        func j() -> Int128 { (try? s.int128()) ?? 0 }
        switch names[number < 15 ? number : number - 2] {
        case "add": let a = v(), b = v(); return bits(try Padic.add(a, b))
        case "sub": let a = v(), b = v(); return bits(try Padic.sub(a, b))
        case "mul": let a = v(), b = v(); return bits(try Padic.mul(a, b))
        case "div": let a = v(), b = v(); return bits(try Padic.div(a, b))
        case "neg": return bits(try Padic.neg(v()))
        case "inverse": return bits(try Padic.inverse(v()))
        case "log": return bits(try Padic.log(v()))
        case "exp": return bits(try Padic.exp(v()))
        case "moritaGamma": return bits(try Padic.moritaGamma(v()))
        case "sqrt": return bits(try Padic.sqrt(v()))
        case "pow": let x = v(); return bits(try Padic.pow(x, Int64(bitPattern: u())))
        case "isSquare": return bits(try Padic.isSquare(v()))
        case "teichmuller": let p = u(), a = u(), prec = UInt32(sm()); return bits(try Padic.teichmuller(p: p, a: a, prec: prec))
        case "fromInteger": let p = u(), n = j(), prec = UInt32(sm()); return bits(try Padic.fromInteger(p: p, n: n, prec: prec))
        case "fromRational": let p = u(), n = j(), d = j(), prec = UInt32(sm()); return bits(try Padic.fromRational(p: p, num: n, den: d, prec: prec))
        case "valuation": let p = u(), n = j(); return [small(Int(try Padic.valuation(p: p, n: n)))]
        case "rationalValuation": let p = u(), n = j(), d = j(); return [small(Int(try Padic.rationalValuation(p: p, num: n, den: d)))]
        case "factorialValuation": let p = u(), n = u(); return [try Padic.factorialValuation(p: p, n: n)]
        case "binomialValuation": let p = u(), n = u(), k = u(); return [try Padic.binomialValuation(p: p, n: n, k: k)]
        case "padicAbs":
            let p = u(), n = j(), d = j(); let r = try Padic.padicAbs(p: p, num: n, den: d)
            return bits(r.numerator) + bits(r.denominator)
        case "digits": return try Padic.digits(v(), capacity: 62)
        case "fromDigits": let p = u(), val = Int32(sm()); return bits(try Padic.fromDigits(p: p, val: val, digits: s.all()))
        case "toRational": let r = try Padic.toRational(v()); return bits(r.numerator) + bits(r.denominator)
        case "rootsModP": let p = u(); return try Padic.rootsModP(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, capacity: 32)
        case "henselLift":
            let p = u(), a0 = u(), prec = UInt32(sm())
            return bits(try Padic.henselLift(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, a0: a0, prec: prec))
        case "simpleRoots":
            let p = u(), prec = UInt32(sm())
            return try Padic.simpleRoots(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, prec: prec, capacity: 32).flatMap(bits)
        case "mahlerCoefficients":
            let xs = (try? s.values()) ?? []
            return try Padic.mahlerCoefficients(xs, capacity: xs.count).flatMap(bits)
        case "mahlerValues":
            let xs = (try? s.values()) ?? []
            return try Padic.mahlerValues(xs, capacity: xs.count).flatMap(bits)
        case "henselLiftGeneral":
            let p = u(), a0 = u(), k = UInt32(sm()), prec = UInt32(sm())
            return bits(try Padic.henselLiftGeneral(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, a0: a0, k: k, prec: prec))
        case "newtonPolygon":
            let p = u()
            return try Padic.newtonPolygon(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, capacity: 33)
                .flatMap { [small(Int($0.degree)), small(Int($0.valuation))] }
        case "rootValuations":
            let p = u()
            return try Padic.rootValuations(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, capacity: 33)
                .flatMap { [UInt64(bitPattern: $0.numerator), $0.denominator, small(Int($0.multiplicity))] }
        case "rootsInZp":
            let p = u(), prec = UInt32(sm())
            return try Padic.rootsInZp(p: p, coeffs: s.all().map { Int64(bitPattern: $0) }, prec: prec, capacity: 32).flatMap(bits)
        case "factorialUnit": let p = u(), n = u(), prec = UInt32(sm()); return bits(try Padic.factorialUnit(p: p, n: n, prec: prec))
        case "factorialPadic": let p = u(), n = u(), prec = UInt32(sm()); return bits(try Padic.factorialPadic(p: p, n: n, prec: prec))
        case "binomialPadic": let p = u(), n = u(), k = u(), prec = UInt32(sm()); return bits(try Padic.binomialPadic(p: p, n: n, k: k, prec: prec))
        case "principalUnit": return bits(try Padic.principalUnit(v()))
        case "unitPower": let a = v(), b = v(); return bits(try Padic.unitPower(a, b))
        case "principalRoot": let x = v(); return bits(try Padic.principalRoot(x, n: u()))
        case "nthRootCount": let p = u(), n = u(); return [try Padic.nthRootCount(p: p, n: n)]
        case "isNthPower": let x = v(); return bits(try Padic.isNthPower(x, n: u()))
        case "nthRoot": let x = v(); return bits(try Padic.nthRoot(x, n: u()))
        case "hilbertSymbol": let a = v(), b = v(); return [small(Int(try Padic.hilbertSymbol(a, b)))]
        case "squareClass": return bits(try Padic.squareClass(v()))
        case "formDiscriminant": return bits(try Padic.formDiscriminant((try? s.values()) ?? []))
        case "hasseInvariant": return [small(Int(try Padic.hasseInvariant((try? s.values()) ?? [])))]
        case "isIsotropic": return bits(try Padic.isIsotropic((try? s.values()) ?? []))
        default: return []
        }
    }

    func testReplayOfTheJavaData() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_PADIC_REPLAY"] else {
            return XCTFail("The variable RICEMATH_PADIC_REPLAY is not set")
        }
        let lines = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").map(String.init)
        var count = 0, end = -1
        var covered = Set<Int>()
        for line in lines {
            if line.hasPrefix("R\t") {
                let row = line.components(separatedBy: "\t")
                let number = Int(row[2])!
                covered.insert(number)
                var slots = Slots(rest: Self.slots(row[4]))
                let status = Int32(row[6])!
                do {
                    let bits = try Self.run(number, &slots)
                    XCTAssertEqual(status, 0, "Expected native failure in \(line)")
                    XCTAssertEqual(bits, Self.slots(row[5]), "Different result bits in \(line)")
                } catch {
                    let e = error
                    let field = e.detail.field.isEmpty ? "-" : e.detail.field
                    XCTAssertTrue(status != 0 && e.detail.code == status && field == row[7], "Different error \(e) in \(line)")
                }
                count += 1
            } else if line.hasPrefix("END ") { end = Int(line.dropFirst(4))! }
        }
        XCTAssertTrue(count != 0 && count == end && lines.last == "END \(count)", "Native replay count mismatch")
        let expected = Set((0..<48).filter { $0 != 15 && $0 != 16 })
        XCTAssertEqual(covered, expected, "Missing function replay")
        print("Swift exact replay: \(count) rows, \(covered.count) functions; double only, no float form exists")
        print("No replay data (reason: no fixture rows for these): \(Self.noReplayData.joined(separator: ", "))")
    }
}
