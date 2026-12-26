// Packs the game into an app. Cargo builds the game itself, one library per kind of processor.
import java.util.Properties

plugins { id("com.android.application") version "8.13.2" }

val cargo = file("../Cargo.toml").readText()
val name = Regex("(?m)^version = \"(\\d+)\\.(\\d+)\\.(\\d+)\"").find(cargo)!!.groupValues.drop(1)
// Phones are arm64. For the emulator on a computer: -Pabis=x86_64
val abis = (findProperty("abis") as String? ?: "arm64-v8a").split(",")
val quick = hasProperty("quick")

android {
    namespace = "io.github.mobereal.bloomfall"
    compileSdk = 36
    buildToolsVersion = "37.0.0"
    ndkVersion = "29.0.14206865"
    defaultConfig {
        applicationId = "io.github.mobereal.bloomfall"
        minSdk = 28
        targetSdk = 36
        versionName = name.joinToString(".")
        versionCode = name.fold(0) { n, part -> n * 100 + part.toInt() }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    sourceSets["main"].apply {
        manifest.srcFile("app/AndroidManifest.xml")
        java.setSrcDirs(listOf("app/java"))
        res.setSrcDirs(listOf("app/res"))
        jniLibs.setSrcDirs(listOf("jni"))
    }
    // signing.properties (never in the repository): file, password, alias. Without it the app is signed for testing only.
    val key = file("signing.properties").takeIf { it.exists() }?.let { f -> Properties().apply { f.inputStream().use { load(it) } } }
    if (key != null) signingConfigs.create("own") {
        storeFile = file(key.getProperty("file")); storePassword = key.getProperty("password")
        keyAlias = key.getProperty("alias"); keyPassword = key.getProperty("password")
    }
    buildTypes["release"].apply { isMinifyEnabled = false; signingConfig = signingConfigs.getByName(if (key != null) "own" else "debug") }
}

val game by tasks.registering(Exec::class) {
    description = "Builds the game for the phone's processor"
    workingDir = file("..")
    val home = System.getProperty("user.home")
    environment("ANDROID_NDK_HOME", android.ndkDirectory.path)
    // no folder names of this computer in the finished app
    environment("CARGO_ENCODED_RUSTFLAGS", listOf("--remap-path-prefix=$home=.", "--remap-path-prefix=${rootDir.parent}=.").joinToString("\u001f"))
    doFirst { delete("jni") }
    commandLine(listOf("cargo", "ndk") + abis.flatMap { listOf("-t", it) } + listOf("-P", "28", "-o", file("jni").path, "build", "--locked", "-p", "bloomfall-android", "--profile", if (quick) "quick" else "release"))
}
tasks.named("preBuild") { dependsOn(game) }
