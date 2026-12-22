# Android Build

## Target

The Android build matches Tower of Babylon's configuration:

| Setting | Value |
| --- | --- |
| Minimum Android API | 29 |
| Target SDK / platform | 34 |
| Android build-tools | 34.0.0 |
| Android NDK | r26d |
| Rust target | `armv7-linux-androideabi` |
| Android ABI | `armeabi-v7a` |
| Orientation | Landscape |
| Activity | NativeActivity |
| Build | Manually triggered, debug-signed APK |

This game uses Rust with Raylib, so Tower's C99 application build script is
not reused. `.github/workflows/android.yml` downloads the repository source
archive (the repository uses SHA-256 Git object IDs), installs the Android
toolchain, and runs `scripts/android_build.py`, which builds Raylib and the Rust
shared library, then packages and signs the APK. The workflow uploads it as
`rage-bait-simulator-armv7-debug-apk`. This game's build settings are in
`android/build.toml`, and the shared build is described in
[Android build](../../../docs/android-build.md).

## Raylib and NativeActivity

`sola-raylib` is pinned to 6.4.1, the version used by Sleigh Ramp. Its Android
support is not actively tested, and its bundled Android CMake setup currently
parses the standard Rust target triple incorrectly as an Android API level.
On Android, this package enables the binding's `nobuild` feature and builds
Raylib 6.0 directly with NDK CMake settings for API 29 and `armeabi-v7a`.
Desktop builds use the binding's normal bundled build.

The Android package compiles NDK `android_native_app_glue`, which starts
Raylib's `android_main`. The Rust `cdylib` exports the C `main` entry point
that Raylib invokes. It also exports `ANativeActivity_onCreate`, forwarding
Android's NativeActivity callback to the NDK glue. The build script verifies this
symbol in the shared library. Linker flags retain the callback and wrap
`fopen` for Raylib's Android asset handling.

## Running the Build

In the repository's Actions tab, select **Android APK**, pick
`rage-bait-simulator` in the **Game to build** list, and choose **Run
workflow**. The build uses a cached debug signing key so repeat APKs can update
the same installed app. Download the artifact and install the APK on an
`armeabi-v7a` Android device.

The initial app is a rendering and input spike, not the finished game. It
draws a graybox desert scene with a virtual floating movement stick, right-side
camera drag, a contextual action button, and keyboard movement for desktop
smoke tests.

## Known Verification Limits

The first successful workflow run is still required to verify the NDK build,
linking, and APK packaging end to end. A successful package/signature check
does not replace installation and touch testing on a device or emulator.
