// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// The oldest Android version the app runs on. The Rust library is linked against it too.
val minAndroidApi = 35

android {
    namespace = "com.treviscloud.justoons"
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }
    ndkVersion = "27.1.12297006"

    defaultConfig {
        applicationId = "com.treviscloud.justoons"
        minSdk = minAndroidApi
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk {
            // Package only the ABIs the Rust library is built for.
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildFeatures {
        compose = true
        // The unit test compares the app version in BuildConfig with the core version.
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    // The generated bindings call the Rust library through JNA.
    implementation(variantOf(libs.jna) { artifactType("aar") })

    // On a computer the tests need the plain JNA jar, which carries the desktop loaders.
    testImplementation(libs.jna)
    testImplementation(libs.junit)

    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.test.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
}

// ---------------------------------------------------------------------------------------
// The Rust core
//
// Gradle runs Cargo for three things: the Kotlin bindings, the library for each Android
// ABI, and the library for this computer, which the unit tests load.
// ---------------------------------------------------------------------------------------

val coreRoot = rootProject.layout.projectDirectory.dir("../core")
val bindingsRoot = rootProject.layout.projectDirectory.dir("../bindings")

// Every file that can change what Cargo builds.
val rustFiles = files(
    fileTree(coreRoot) { exclude("target/**") },
    fileTree(bindingsRoot) { exclude("generated/**") },
)

/** Writes the Kotlin bindings with `cargo bindgen kotlin`. */
abstract class GenerateKotlinBindings @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val rustSources: ConfigurableFileCollection

    @get:Internal
    abstract val coreDir: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() {
        val out = outputDir.get().asFile
        out.deleteRecursively()
        execOperations.exec {
            workingDir = coreDir.get().asFile
            commandLine("cargo", "bindgen", "kotlin", out.absolutePath)
        }
    }
}

/** Builds `libjustoons.so` for each Android ABI and lays the files out as `<abi>/libjustoons.so`. */
abstract class BuildRustLibrary @Inject constructor(
    private val execOperations: ExecOperations,
) : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val rustSources: ConfigurableFileCollection

    @get:Internal
    abstract val coreDir: DirectoryProperty

    @get:Internal
    abstract val ndkDirectory: DirectoryProperty

    @get:Input
    abstract val ndkVersion: Property<String>

    @get:Input
    abstract val minApi: Property<Int>

    @get:Input
    abstract val release: Property<Boolean>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val os = System.getProperty("os.name").lowercase()
        val windows = os.contains("windows")
        val host = when {
            windows -> "windows-x86_64"
            os.contains("mac") -> "darwin-x86_64"
            else -> "linux-x86_64"
        }
        val clang = ndkDirectory.get()
            .file("toolchains/llvm/prebuilt/$host/bin/clang" + if (windows) ".exe" else "")
            .asFile
        check(clang.exists()) { "The NDK compiler is missing: $clang" }

        val out = outputDir.get().asFile
        out.deleteRecursively()
        val profile = if (release.get()) "release" else "debug"

        for ((abi, target) in ABIS) {
            // The NDK names the 32-bit ARM target differently from Rust.
            val clangTarget = (if (target.startsWith("armv7")) "armv7a-linux-androideabi" else target) + minApi.get()
            val env = target.uppercase().replace('-', '_')
            execOperations.exec {
                workingDir = coreDir.get().asFile
                environment("CARGO_TARGET_${env}_LINKER", clang.absolutePath)
                // 16 KB pages are required on new Android devices; this NDK still defaults to 4 KB.
                environment(
                    "CARGO_TARGET_${env}_RUSTFLAGS",
                    "-C link-arg=--target=$clangTarget -C link-arg=-Wl,-z,max-page-size=16384",
                )
                val args = mutableListOf(
                    "cargo", "build", "--locked", "--package", "justoons-bindings", "--lib", "--target", target,
                )
                if (release.get()) args += "--release"
                commandLine(args)
            }
            val built = coreDir.get().file("target/$target/$profile/libjustoons.so").asFile
            built.copyTo(out.resolve("$abi/libjustoons.so"), overwrite = true)
        }
    }

    companion object {
        /** Android ABI to Rust target. `x86_64` is for the emulator. */
        val ABIS = mapOf(
            "arm64-v8a" to "aarch64-linux-android",
            "armeabi-v7a" to "armv7-linux-androideabi",
            "x86_64" to "x86_64-linux-android",
        )
    }
}

androidComponents {
    onVariants { variant ->
        val name = variant.name.replaceFirstChar { it.uppercase() }

        val bindings = tasks.register<GenerateKotlinBindings>("generate${name}Bindings") {
            rustSources.from(rustFiles)
            coreDir.set(coreRoot)
        }
        variant.sources.kotlin?.addGeneratedSourceDirectory(bindings, GenerateKotlinBindings::outputDir)

        val library = tasks.register<BuildRustLibrary>("build${name}RustLibrary") {
            rustSources.from(rustFiles)
            coreDir.set(coreRoot)
            ndkDirectory.set(androidComponents.sdkComponents.ndkDirectory)
            ndkVersion.set(android.ndkVersion)
            minApi.set(minAndroidApi)
            release.set(variant.buildType == "release")
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(library, BuildRustLibrary::outputDir)
    }
}

// The unit tests run on this computer, so they load a library built for it.
val buildHostRustLibrary = tasks.register<Exec>("buildHostRustLibrary") {
    inputs.files(rustFiles).withPathSensitivity(PathSensitivity.RELATIVE)
    outputs.dir(coreRoot.dir("target/debug/deps"))
    workingDir = coreRoot.asFile
    commandLine("cargo", "build", "--locked", "--package", "justoons-bindings", "--lib")
}

tasks.withType<Test>().configureEach {
    dependsOn(buildHostRustLibrary)
    systemProperty("jna.library.path", coreRoot.dir("target/debug").asFile.absolutePath)
}
