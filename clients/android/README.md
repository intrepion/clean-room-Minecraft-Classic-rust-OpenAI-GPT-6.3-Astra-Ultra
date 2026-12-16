# Windkiln for Android

Build on a host with JDK 21, Gradle 9.9.4, the Android SDK (API 37, Build Tools 36.0.0), NDK r28 or newer, Rust stable and cargo-ndk. Point ANDROID_HOME and ANDROID_NDK_HOME at those installations. Android Gradle Plugin 9.5.3 includes Kotlin support. JUnit 4.13.2 is test-only.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
./build.sh
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

This produces a debug APK and an unsigned release APK for arm64 and x86-64. The script generates the JNI libraries before running Gradle. Use it again whenever Rust changes.

The build runs JUnit and checks the debug JaCoCo 0.8.16 XML with Python 3. The JVM gate requires full line and branch coverage of movement and save logic. It fails on missing reports. GardenActivity and Native need the Android runtime and remain outside this gate. Follow the [Android coverage guide](https://developer.android.com/studio/test/coverage-report) for separate device reports.

## Device checks

Open the game with networking disabled. Move with the stick and drag the scenery to look. Choose a block, edit, undo and redo. Fly, rotate the device and return from the background. Reopen after stopping the process and verify the saved location and material. Repeat on a second GPU family. A JVM test has no surface or timing evidence.

The app uses an app-private local save and has no network permission. Surface callbacks and frame ticks run on the UI thread. A failed load leaves the previous save untouched. The launcher vector in app/src/main/res/drawable/windmill.xml adapts the original web pinwheel by Windkiln contributors under CC BY 4.0.
