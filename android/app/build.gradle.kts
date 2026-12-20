plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.example.arelz"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.example.arelz"
        minSdk = 24
        targetSdk = 35
        versionCode = 1
        versionName = "1.0.0"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    // Gecko (Firefox's engine), not Chromium. Channel and version come from gradle.properties.
    implementation("org.mozilla.geckoview:geckoview-${project.property("geckoviewChannel")}:${project.property("geckoviewVersion")}")
}
