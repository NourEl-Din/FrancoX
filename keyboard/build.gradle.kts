import javax.inject.Inject

plugins {
    id("com.android.library")
}

android {
    namespace = "io.github.noureldin.francox.keyboard"
    compileSdk = 37
    ndkVersion = "30.0.16248370"

    defaultConfig {
        minSdk = 28
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
    }
}

/** Builds the Rust JNI library (native/android-jni) for every ABI with cargo-ndk. */
abstract class CargoNdkBuild : DefaultTask() {
    @get:Inject abstract val exec: ExecOperations

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:Internal abstract val crateDir: DirectoryProperty
    @get:Internal abstract val ndkDir: DirectoryProperty
    @get:Input abstract val cargo: Property<String>
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val minSdk: Property<Int>
    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val out = outputDir.get().asFile
        out.deleteRecursively()
        exec.exec {
            workingDir = crateDir.get().asFile
            executable = cargo.get()
            environment("ANDROID_NDK_HOME", ndkDir.get().asFile.absolutePath)
            args(listOf("ndk") + abis.get().flatMap { listOf("-t", it) } + listOf(
                "--platform", minSdk.get().toString(),
                "-o", out.absolutePath,
                "build", "--release", "--locked",
            ))
        }
    }
}

val cargoExecutable: String = run {
    val windows = System.getProperty("os.name").startsWith("Windows", ignoreCase = true)
    val exe = if (windows) "cargo.exe" else "cargo"
    val home = File(System.getProperty("user.home"), ".cargo/bin/$exe")
    if (home.exists()) home.absolutePath else "cargo"
}

androidComponents {
    onVariants { variant ->
        val task = tasks.register<CargoNdkBuild>("buildRustJni${variant.name.replaceFirstChar { it.uppercase() }}") {
            val root = rootProject.layout.projectDirectory
            crateDir.set(root.dir("native/android-jni"))
            ndkDir.set(sdkComponents.ndkDirectory)
            cargo.set(cargoExecutable)
            abis.set(listOf("arm64-v8a", "armeabi-v7a", "x86_64"))
            minSdk.set(28)
            sources.from(
                root.dir("native/android-jni").asFileTree.matching { include("Cargo.toml", "Cargo.lock", "src/**") },
                root.dir("core").asFileTree.matching { include("**/Cargo.toml", "Cargo.lock", "crates/*/src/**") },
                root.dir("data").asFileTree.matching { include("lexicon/**", "rules/**") },
            )
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(task, CargoNdkBuild::outputDir)
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
}
