import Dispatch
import Foundation
import RiceMathPadic
import XCTest

private final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var good = 0
    func add() { lock.lock(); good += 1; lock.unlock() }
    var count: Int { lock.lock(); defer { lock.unlock() }; return good }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let tally = Tally()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                guard let x = try? Padic.fromRational(p: 5, num: 1, den: 3, prec: 4),
                      let d = try? Padic.digits(x), d == [2, 3, 1, 3] else { return }
                if (try? Padic.valuation(p: 5, n: 0)) != nil { return }
            }
            tally.add()
        }
        XCTAssertEqual(tally.count, 4)
    }
}
