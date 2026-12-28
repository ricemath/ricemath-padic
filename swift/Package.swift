// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathPadic",
    products: [
        .library(name: "RiceMathPadic", targets: ["RiceMathPadic"]),
        .executable(name: "RiceMathPadicExample", targets: ["RiceMathPadicExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathPadic", path: "Sources/CRiceMathPadic"),
        .target(name: "RiceMathPadic", dependencies: ["CRiceMathPadic"]),
        .executableTarget(name: "RiceMathPadicExample", dependencies: ["RiceMathPadic"]),
        .testTarget(
            name: "RiceMathPadicTests",
            dependencies: ["RiceMathPadic"],
            path: "tests/RiceMathPadicTests"),
    ],
    swiftLanguageModes: [.v6]
)
