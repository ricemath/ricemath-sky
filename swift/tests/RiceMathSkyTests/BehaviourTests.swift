import Foundation
import XCTest
import RiceMathSky

final class BehaviourTests: XCTestCase {
    func testErrorHasKindFieldAndReason() {
        XCTAssertThrowsError(try julianDay(year: 2000, month: 13, day: 1.0)) { error in
            guard let sky = error as? SkyError else { return XCTFail("not a SkyError") }
            XCTAssertEqual(sky.kind, .invalidInput)
            XCTAssertEqual(sky.field, "month")
            XCTAssertFalse(sky.reason.isEmpty)
            XCTAssertEqual(errorKind(code: sky.code), .invalidInput)
            XCTAssertEqual(errorKindName(code: sky.code), sky.kindName)
        }
    }

    func testDoubleAndFloatAgree() throws {
        let d = try deltaT(year: 2024.0)
        let f = try deltaT(year: Float(2024.0))
        XCTAssertEqual(Double(f), d, accuracy: 1e-3)
        XCTAssertFalse(version().isEmpty)
    }

    func testStructAndTupleResults() throws {
        let sun = try sunPosition(jdTt: 2451545.0)
        XCTAssertEqual(sun.distance, 0.98, accuracy: 0.01)
        let easter = try gregorianEaster(year: 2024)
        XCTAssertEqual(easter.month, 3)
        XCTAssertEqual(easter.day, 31)
    }

    func testMeasuredAndPropagate() throws {
        let m = try deltaT(year: Measured(value: 2024.0, stdDev: 0.5))
        XCTAssertEqual(m.value, try deltaT(year: 2024.0))
        XCTAssertGreaterThanOrEqual(m.stdDev, 0)
        let mf = try deltaT(year: MeasuredFloat(value: 2024.0, stdDev: 0.5))
        XCTAssertEqual(Double(mf.value), m.value, accuracy: 1e-3)
        let p = try sunPositionPropagate(value: [2451545.0], stdDev: [0.01], gradient: true)
        XCTAssertEqual(p.values.count, 5)
        XCTAssertEqual(p.gradient?.count, 5)
        XCTAssertEqual(p.notes.count, 5)
        let pf = try deltaTPropagate(value: [Float(2024)], stdDev: [Float(0.5)])
        XCTAssertEqual(pf.values.count, 1)
        XCTAssertNil(pf.gradient)
        XCTAssertFalse(noteText(note: 1).isEmpty)
    }

    func testWrongLengthIsAnErrorNotACrash() {
        XCTAssertThrowsError(try sunPositionPropagate(value: [1.0, 2.0], stdDev: [0.1, 0.1])) {
            XCTAssertEqual(($0 as? SkyError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try sunPositionPropagate(value: [1.0], stdDev: [0.1], corr: [1, 0])) {
            XCTAssertEqual(($0 as? SkyError)?.field, "corr")
        }
        XCTAssertThrowsError(try sunPositionPropagate(value: [2451545.0], stdDev: [-1.0])) {
            XCTAssertEqual(($0 as? SkyError)?.kind, .invalidInput)
        }
    }

    func testCallbackResultAndFailure() throws {
        struct Boom: Error {}
        let found = try nextApsisSearch(jdTt: 2451545.0, apsis: 0, stepDays: 1.0) { jd in
            1.0 + 0.5 * (1.0 - cos((jd - 2451545.0) * 2.0 * Double.pi / 100.0))
        }
        XCTAssertGreaterThan(found.jdTt, 2451545.0)
        XCTAssertThrowsError(
            try nextApsisSearch(jdTt: 2451545.0, apsis: 0, stepDays: 1.0) { _ in throw Boom() }
        ) { XCTAssertTrue($0 is Boom) }
    }

    func testRowArrayCall() throws {
        let rows = [ConstellationBoundary(raLow: 0, raHigh: 6.0, decLow: -1.0, abbreviation: [65, 66, 67])]
        let found = try constellationAtB1875(rightAscension: 1.0, declination: 0.5, boundaries: rows)
        XCTAssertEqual(found.hasMatch, 1)
        XCTAssertEqual(found.abbreviation, [65, 66, 67])
        let none = try constellationAtB1875(rightAscension: 1.0, declination: 0.5, boundaries: [])
        XCTAssertEqual(none.hasMatch, 0)
    }

    func testFourThreadsGiveTheSameAnswer() throws {
        let want = try sunPosition(jdTt: 2451545.0)
        let results = Results()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<500 {
                    if let got = try? sunPosition(jdTt: 2451545.0) { results.add(got == want) }
                    else { results.add(false) }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(results.count, 2000)
        XCTAssertEqual(results.failures, 0)
    }
}

final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var total = 0
    private var bad = 0
    func add(_ ok: Bool) { lock.lock(); total += 1; if !ok { bad += 1 }; lock.unlock() }
    var count: Int { lock.lock(); defer { lock.unlock() }; return total }
    var failures: Int { lock.lock(); defer { lock.unlock() }; return bad }
}
