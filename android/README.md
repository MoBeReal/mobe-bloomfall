# Bloomfall for Android

The same game as the Windows version, from the same Rust code: `src/` one folder up. This folder holds only what Android needs.

Needs Android 9 or later, a 64-bit phone and Vulkan graphics. It plays without internet. The two permissions, internet and installing
apps, are only for updates.

## Build

Needs Rust with the `aarch64-linux-android` target, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), a JDK (17 or later) and the
Android SDK with platform 36, build tools 37.0.0 and NDK 29.0.14206865. `ANDROID_HOME` says where the SDK is.

```
cd android
./gradlew assembleRelease                        # build/outputs/apk/release/
./gradlew assembleDebug -Pabis=x86_64 -Pquick    # for the emulator, quicker to build
```

`signing.properties` (`file`, `password`, `alias`) names the key that signs a release. It and the key never go into the repository.
Without it the app is signed with this computer's test key. Android only installs an update signed with the same key as the app it replaces.

## Files

| | |
|---|---|
| `src/lib.rs` | The screen, touch, Back, pausing and returning |
| `app/java/…/MainActivity.java` | Full screen, the clipboard, messages and handing an update to Android |
| `app/AndroidManifest.xml`, `app/res/` | What Android shows about the app |
| `build.gradle.kts` | Runs Cargo, then packs the app. The version comes from `Cargo.toml` one folder up |

## Try the phone screens without a phone

The first step after the folder turns on the phone version: `touch:<dots per unit>,<dots covered at the top>`.

```
cargo run --profile quick --example tour -- 720 1560 pictures touch:1.83,70 wait:1 shot:menu open:4 start wait:1 shot:game
```
