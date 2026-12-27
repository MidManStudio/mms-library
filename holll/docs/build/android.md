# Holll Android Build

| Setting | Value |
| --- | --- |
| Package | `com.midmanstudio.holll` |
| Minimum API | 29 |
| Target API | 34 |
| ABI | `armeabi-v7a` |
| Orientation | Portrait |

In the repository's Actions tab, select **Android APK**, pick `holll` in the
**Game to build** list, and choose **Run workflow**. The APK is uploaded as
`holll-armv7-debug-apk`.

The build settings are in `android/build.toml` and the shared script is described
in [Android build](../../../docs/android-build.md). Holll has its own debug
signing key, separate from other games.

The manifest asks for the `INTERNET` permission, which two-phone play needs.
