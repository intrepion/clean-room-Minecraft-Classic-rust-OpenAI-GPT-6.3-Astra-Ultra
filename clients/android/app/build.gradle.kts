plugins {
    id("com.android.application") version "9.5.3"
}

android {
    namespace = "io.github.intrepion.windkiln"
    compileSdk = 37
    defaultConfig {
        applicationId = "io.github.intrepion.windkiln"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
    }
    testCoverage { jacocoVersion = "0.8.16" }
    buildTypes {
        debug { enableUnitTestCoverage = true }
        // Keep JNI names unchanged. Rust resolves them from the package and class.
        release { isMinifyEnabled = false }
    }
}

dependencies { testImplementation("junit:junit:4.13.2") }
