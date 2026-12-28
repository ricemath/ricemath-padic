import RiceMathPadic
import XCTest

final class ErrorTests: XCTestCase {
    func testNoValueError() {
        XCTAssertThrowsError(try Padic.valuation(p: 5, n: 0)) { error in
            guard let e = error as? PadicError else { return XCTFail("wrong type \(error)") }
            XCTAssertEqual(e.kind, .noValue)
            XCTAssertEqual(e.detail.reason, "the valuation of 0 is infinite")
        }
    }

    func testInvalidInputError() {
        XCTAssertThrowsError(try Padic.fromInteger(p: 4, n: 10)) { error in
            guard let e = error as? PadicError else { return XCTFail("wrong type \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertNotEqual(e.detail.code, 0)
            XCTAssertFalse(e.detail.field.isEmpty)
        }
    }

    func testDefaultsAndStatusCalls() throws {
        let x = try Padic.fromRational(p: 5, num: 1, den: 3, prec: 4)
        XCTAssertEqual(try Padic.digits(x), [2, 3, 1, 3])
        XCTAssertEqual(try Padic.toRational(x), PadicRational(numerator: 1, denominator: 3))
        XCTAssertFalse(Padic.version().isEmpty)
        XCTAssertFalse(Padic.errorKindName(code: 1).isEmpty)
        XCTAssertEqual(Padic.errorKind(code: 2 + 256), .noValue)
        let zero = try Padic.zero(p: 5, absolutePrecision: 3)
        XCTAssertEqual(zero.unit, 0)
        let v = try Padic.newValue(p: 5, val: 1, unit: 2, prec: 3)
        XCTAssertEqual(v, PadicValue(p: 5, unit: 2, val: 1, prec: 3))
    }

    func testEmptyArraysAreNotNullPointers() throws {
        XCTAssertThrowsError(try Padic.formDiscriminant([])) { error in
            XCTAssertNotEqual((error as? PadicError)?.kind, .nullPointer)
        }
    }
}
