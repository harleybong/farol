plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "app.farol"
    compileSdk = 34

    defaultConfig {
        applicationId = "app.farol"
        minSdk = 26
        targetSdk = 34
        versionCode = 15
        versionName = "0.2.13"
        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

// Núcleo Rust via cargo-ndk, mesmo padrão dos outros projetos.
// A .so é gerada a cada build e não é commitada. Para validar só a
// interface sem o NDK, use -PskipRustBuild=true, sabendo que esse
// APK não abre o núcleo e não serve para uso.
val skipRustBuild = (findProperty("skipRustBuild") as String?) == "true"
val buildRustArm64 = tasks.register<Exec>("buildRustArm64") {
    workingDir = rootProject.projectDir.parentFile
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-o", "android/app/src/main/jniLibs",
        "build", "--release", "-p", "farol-android"
    )
    inputs.dir(file("../../core/src"))
    inputs.dir(file("../../android-jni/src"))
    inputs.file(file("../../Cargo.toml"))
    inputs.file(file("../../core/Cargo.toml"))
    inputs.file(file("../../android-jni/Cargo.toml"))
    outputs.dir(file("src/main/jniLibs/arm64-v8a"))
    onlyIf { !skipRustBuild }
}
tasks.named("preBuild") {
    dependsOn(buildRustArm64)
}
