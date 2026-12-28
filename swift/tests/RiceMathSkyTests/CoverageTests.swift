import Foundation
import XCTest

/// Names of the C functions in a header text.
func headerFunctionNames(_ text: String) -> [String] {
    var names: [String] = []
    for line in text.split(separator: "\n") {
        guard line.hasPrefix("int32_t ") || line.hasPrefix("const char *"),
              let open = line.firstIndex(of: "(") else { continue }
        let head = line[..<open]
        if let name = head.split(whereSeparator: { $0 == " " || $0 == "*" }).last,
           name.hasPrefix("rm_sky_") {
            names.append(String(name))
        }
    }
    return names
}

/// The names that have no call in the wrapper text and no line in the table of reasons.
func missingFunctions(names: [String], wrapper: String, table: String) -> [String] {
    let listed = Set(table.split(separator: "\n").compactMap { line -> String? in
        line.hasPrefix("#") ? nil : line.split(separator: "\t").first.map(String.init)
    })
    return names.filter { !wrapper.contains("\($0)(") && !listed.contains($0) }
}

final class CoverageTests: XCTestCase {
    private func read(_ path: String) throws -> String {
        try String(contentsOf: repositoryRoot().appendingPathComponent(path), encoding: .utf8)
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames(read("capi/include/ricemath_sky.h"))
            + headerFunctionNames(read("capi/include/ricemath_sky_uncertain.h"))
        XCTAssertFalse(names.isEmpty, "the headers gave no function name")
        let dir = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathSky")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source")
        var wrapper = ""
        for file in files { wrapper += try read("swift/Sources/RiceMathSky/\(file)") }
        let missing = missingFunctions(
            names: names, wrapper: wrapper, table: try read("swift/not-in-this-package.tsv"))
        XCTAssertEqual(missing, [], "functions with no call and no reason: \(missing)")
    }

    func testAMissingFunctionIsNamed() {
        let missing = missingFunctions(
            names: ["rm_sky_a", "rm_sky_b", "rm_sky_c"],
            wrapper: "rm_sky_a(1)", table: "# note\nrm_sky_b\tno reason needed here\n")
        XCTAssertEqual(missing, ["rm_sky_c"])
    }

    func testHeaderNamesIncludeBothHeaders() throws {
        let plain = try headerFunctionNames(read("capi/include/ricemath_sky.h"))
        let uncertain = try headerFunctionNames(read("capi/include/ricemath_sky_uncertain.h"))
        XCTAssertTrue(plain.contains("rm_sky_julian_day"))
        XCTAssertTrue(uncertain.contains("rm_sky_julian_day_propagate"))
        XCTAssertTrue(uncertain.contains("rm_sky_julian_day_f32_u"))
    }
}
