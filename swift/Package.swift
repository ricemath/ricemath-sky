// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathSky",
    products: [
        .library(name: "RiceMathSky", targets: ["RiceMathSky"]),
        .executable(name: "RiceMathSkyExample", targets: ["RiceMathSkyExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSky", path: "Sources/CRiceMathSky"),
        .target(name: "RiceMathSky", dependencies: ["CRiceMathSky"]),
        .executableTarget(name: "RiceMathSkyExample", dependencies: ["RiceMathSky"]),
        .testTarget(
            name: "RiceMathSkyTests",
            dependencies: ["RiceMathSky"],
            path: "tests/RiceMathSkyTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
