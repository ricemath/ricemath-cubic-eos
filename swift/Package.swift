// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathCubicEos",
    products: [
        .library(name: "RiceMathCubicEos", targets: ["RiceMathCubicEos"]),
        .executable(name: "RiceMathCubicEosExample", targets: ["RiceMathCubicEosExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCubicEos", path: "Sources/CRiceMathCubicEos"),
        .target(name: "RiceMathCubicEos", dependencies: ["CRiceMathCubicEos"]),
        .executableTarget(name: "RiceMathCubicEosExample", dependencies: ["RiceMathCubicEos"]),
        .testTarget(
            name: "RiceMathCubicEosTests",
            dependencies: ["RiceMathCubicEos"],
            path: "tests/RiceMathCubicEosTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
