plugins {
    id("com.android.application")
}

android {
    namespace = "io.github.noureldin.francox.app"
    compileSdk = 37

    defaultConfig {
        applicationId = "io.github.noureldin.francox"
        minSdk = 28
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":keyboard"))
}
