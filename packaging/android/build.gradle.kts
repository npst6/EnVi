plugins {
    id("com.android.application") version "8.7.0"
    id("org.jetbrains.kotlin.android") version "2.0.21"
}

android {
    namespace = "io.github.npst6.ev"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.github.npst6.ev"
        minSdk = 26
        targetSdk = 35
        versionCode = 12
        versionName = "1.0.85"
    }

    sourceSets {
        getByName("main") {
            manifest.srcFile("AndroidManifest.xml")
            kotlin.setSrcDirs(listOf("src/main/kotlin"))
            res.setSrcDirs(listOf("res"))
            jniLibs.srcDirs("jniLibs")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
        }
    }
}
