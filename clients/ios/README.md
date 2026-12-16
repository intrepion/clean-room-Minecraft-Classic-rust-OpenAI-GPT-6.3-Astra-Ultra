# Windkiln for iOS

Use macOS with Xcode 16 or newer, XcodeGen, Rust stable and Python 3. The app targets iOS 17. SwiftUI owns controls and lifecycle. Rust owns the simulation, save format and Metal rendering through wgpu.

```sh
brew install xcodegen
rustup target add aarch64-apple-ios-sim
./build.sh
```

On an Intel Mac install `x86_64-apple-ios` for the simulator. For an unsigned device build install `aarch64-apple-ios` and run `SDK=iphoneos ./build.sh`. Signing requires a development team in Xcode. The generated project and library stay local. Rebuild after Rust changes.

## Verification

Run `swift test` for movement and storage checks on macOS or Linux. Run `./check-bridge.sh` to exercise the production C API against a headless Rust world, including a save round trip and rejection of damaged input. The build script runs both before generating the Xcode project.

On a simulator and physical device, try the movement pad while dragging the scenery. Fly up and down, choose a material and place it, then undo and redo. Test rotation and background/resume. Reopen the game with the network off and verify that the app restores the previous location and edits. A failed load protects the existing file from autosave. Surface rendering and touch behavior require an Apple runtime.
