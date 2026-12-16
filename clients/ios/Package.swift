// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "WindkilnControls",
    targets: [
        .target(name: "WindkilnControls", path: "Logic"),
        .testTarget(name: "WindkilnTests", dependencies: ["WindkilnControls"], path: "Tests")
    ]
)
