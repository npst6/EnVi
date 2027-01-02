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
        versionName = "1.0.86"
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
        debug {
            // APK debug ký bằng khóa tạm của máy dựng: ghi rõ trong tên phiên bản để không ai nhầm với bản
            // phát hành (rà soát 02/01/2027).
            versionNameSuffix = "-debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            // Thu gọn mã mà không có luật giữ thì lớp và hàm JNI tra theo tên bị đổi tên hoặc xóa.
            // UNVERIFIED_ON_HOST: đường release chưa từng chạy (chưa có khóa ký ổn định).
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
}
