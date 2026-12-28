import Foundation
import XCTest

/// The root of the repository: this file is in swift/tests/RiceMathPadicTests/.
let repositoryRoot = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let header = try String(contentsOf: repositoryRoot.appendingPathComponent("capi/include/ricemath_padic.h"), encoding: .utf8)
        let names = try Self.names(in: header)
        XCTAssertFalse(names.isEmpty, "No function found in the C headers")
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathPadic")
        var source = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: folder.path) where file.hasSuffix(".swift") {
            source += try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
        }
        let absent = try Self.absent()
        let missing = names.filter { !source.contains($0 + "(") && !absent.contains($0) && !absent.contains($0.replacingOccurrences(of: "rm_padic_", with: "")) }
        XCTAssertTrue(missing.isEmpty, "No Swift call and no line in swift/not-in-this-package.tsv for: \(missing)")
        print("Swift header coverage: \(names.count - missing.count) names have a call or a reason")
    }

    func testMissingFunctionIsFound() throws {
        let missing = try Self.names(in: "int32_t rm_padic_bulk_new_thing(int x);").filter { !"rm_padic_add(".contains($0 + "(") }
        XCTAssertEqual(missing, ["rm_padic_bulk_new_thing"])
    }

    static func names(in header: String) throws -> [String] {
        let regex = try NSRegularExpression(pattern: "\\b(rm_padic_[a-z0-9_]+)\\(")
        var seen: [String] = []
        let range = NSRange(header.startIndex..., in: header)
        for m in regex.matches(in: header, range: range) {
            let name = String(header[Range(m.range(at: 1), in: header)!])
            if !seen.contains(name) { seen.append(name) }
        }
        return seen
    }

    static func absent() throws -> Set<String> {
        let tsv = try String(contentsOf: repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv"), encoding: .utf8)
        var out = Set<String>()
        for line in tsv.split(separator: "\n") where !line.hasPrefix("#") && !line.isEmpty {
            out.insert(String(line.split(separator: "\t", omittingEmptySubsequences: false)[0]))
        }
        return out
    }
}
