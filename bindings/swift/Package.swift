// swift-tools-version: 5.9
import PackageDescription

// 저장소 안에서 개발하고 시험하기 위한 패키지다. 먼저 scripts/generate-bindings.sh를 실행한다.
let package = Package(
    name: "Polyhangul",
    platforms: [.macOS(.v13), .iOS(.v16)],
    products: [.library(name: "Polyhangul", targets: ["Polyhangul"])],
    targets: [
        .target(name: "PolyhangulFFI"),
        .target(
            name: "PolyhangulInternal",
            dependencies: ["PolyhangulFFI"],
            linkerSettings: [
                .unsafeFlags([
                    "\(Context.packageDirectory)/../../target/release/libpolyhangul_ffi.a"
                ])
            ]
        ),
        .target(
            name: "Polyhangul",
            dependencies: ["PolyhangulInternal"]
        ),
        .testTarget(
            name: "PolyhangulTests",
            dependencies: ["Polyhangul"]
        ),
    ]
)
