import Foundation
import XCTest
@testable import RiceMathSky

final class ReplayTests: XCTestCase {
    private func parse(_ text: String) -> Double {
        if text == "nan" || text == "-nan" { return Double.nan }
        return Double(text) ?? Double.nan
    }

    func testReplayOfTheCReferenceRows() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_SKY_REPLAY"] else {
            XCTFail("RICEMATH_SKY_REPLAY is not set")
            return
        }
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var seen = Set<String>()
        var rows = 0
        for row in text.split(separator: "\n") {
            let columns = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            XCTAssertEqual(columns.count, 4, "bad row: \(row)")
            guard columns.count == 4 else { continue }
            guard let call = replayTable[columns[0]] else {
                XCTFail("no Swift call for the row \(columns[0])")
                continue
            }
            let inputs = columns[1].split(separator: ",").map { parse(String($0)) }
            let status = Int32(columns[2]) ?? -1
            seen.insert(columns[0])
            rows += 1
            if status != 0 {
                XCTAssertThrowsError(try call(inputs), "\(row)") { error in
                    XCTAssertEqual((error as? SkyError)?.code, status, "\(row)")
                }
                continue
            }
            let want = columns[3].split(separator: ",").map { parse(String($0)) }
            let got = try call(inputs)
            XCTAssertEqual(got.count, want.count, "\(row)")
            for (a, b) in zip(got, want) {
                XCTAssertTrue(a.bitPattern == b.bitPattern || (a.isNaN && b.isNaN),
                              "\(columns[0]): \(a) != \(b)")
            }
        }
        XCTAssertGreaterThan(rows, 0, "the replay data has no row")
        for name in replayTable.keys.sorted() where !seen.contains(name) {
            print("replay: \(name) has no replay data in the C reference output")
        }
        print("replay: \(rows) rows compared; Float forms have no replay data (the C reference prints Double values)")
    }
}
