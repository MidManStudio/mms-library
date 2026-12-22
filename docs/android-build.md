# Android build

## Overview

Repository-wide Android build for the games in this workspace. One workflow
builds a debug-signed APK for the game picked from a list, and
`scripts/android_build.py` does the work. Each game keeps its Android settings
in `<game>/android/build.toml`. Target details such as API levels, the NDK, and
the native entry point stay in the game's own docs, for example
[Rage Bait Simulator](../rage-bait-simulator/docs/build/android.md).

## Running a build

In the repository's Actions tab, select **Android APK**, pick the game in the
**Game to build** list, and choose **Run workflow**. The APK is uploaded as the
artifact `<game>-armv7-debug-apk`.

To preview a build without running it, use `--dry-run`. It prints every command
and the cargo environment and writes nothing:

```sh
python3 scripts/android_build.py build --game rage-bait-simulator --dry-run
```

`python3 scripts/android_build.py list` prints the games that have Android
settings. `info --game <game>` prints one game's settings.

## Game settings

`<game>/android/build.toml` is optional per key. Missing keys use the defaults
below, where `<game>` is the directory name.

| Key | Default | Meaning |
| --- | --- | --- |
| `package` | `<game>` | Cargo package to build |
| `lib` | package with `_` for `-` | Shared library name without `lib` and `.so` |
| `manifest` | `<game>/android/AndroidManifest.xml` | Manifest passed to `aapt` |
| `rust_target` | `armv7-linux-androideabi` | Rust target triple |
| `min_api` | `29` | Android API level used for the NDK toolchain |
| `raylib_ref` | `6.0` | Raylib branch or tag cloned for the build |
| `keystore` | `build/android/<game>/debug.keystore` | Debug signing key path |
| `keystore_alias` | `<game>debug` without `-` and `_` | Key alias |
| `keystore_cache_key` | `<game>-android-debug-keystore-v1` | Actions cache key for the key |
| `keystore_dname` | `CN=<game> Debug,O=MidManStudio,C=US` | Distinguished name for a new key |

## Adding a game

1. Add `<game>/android/AndroidManifest.xml` and `<game>/android/build.toml`.
2. Add the game to the options of the `game` input in
   `.github/workflows/android.yml`.
3. Describe the game's Android target in its own `docs/build/android.md`.

## Modules

### `scripts/android_build.py`

**What it does:** Finds games with Android settings, reads one game's settings,
and builds its APK. `build` clones Raylib, runs cargo with the NDK toolchain
variables, copies the shared library into the package, checks that it exports
`ANativeActivity_onCreate`, then runs `aapt`, `zip`, `zipalign`, and
`apksigner`, creating the debug key first when it is missing.

**Decisions:**
- Standard library only. `tomllib` needs Python 3.11, and the runner image ships
  3.12.
- The workflow reads the key path and cache key through `info`, so the signing
  key settings live in one file per game and the workflow has no game names in
  its steps.
- Rage Bait Simulator sets its original key path, alias, and cache key in its
  `build.toml`. A cached key therefore still matches an APK already installed
  on a device.
- Cargo builds only the selected package (`-p`), so other workspace members are
  not compiled for Android.
- Only `armv7-linux-androideabi` is wired up. Another target needs an entry in
  the `TARGETS` table and a check of the game's `build.rs`.
- The NDK path uses the `linux-x86_64` host tag, so the script is for the
  Actions runner and not for macOS or Windows.
- Unknown settings and unknown games stop the build with a message. A typo does
  not fall back to a default.

**Tests:** `scripts/test_android_build.py`

### `scripts/test_android_build.py`

**What it does:** Unit tests for settings and defaults, the Rage Bait values,
the cargo environment, the dry run, and a full non-dry run against fake SDK
tools. Run them with `python3 -m unittest discover -s scripts`.

### `<game>/android/build.toml`

**What it does:** Holds one game's Android settings. Currently only
`rage-bait-simulator/android/build.toml` exists.

## CI and Workflows

- `.github/workflows/android.yml` - manual build with a game list. It downloads
  the source archive for the exact commit (the repository uses SHA-256 object
  IDs), installs Java, the Android SDK and NDK, and Rust, restores the debug key
  from the Actions cache, runs `scripts/android_build.py build`, and uploads the
  APK.
- `.github/workflows/ci.yml` does not run the script tests.

## Fixes and Problems

### `scripts/android_build.py`
- The workflow used to run `cargo build --lib` for the whole workspace. With a
  second game in the workspace that would also compile its library for Android.
  The script builds the selected package only.
- The full build has not run in Actions yet. The tests use fake tools, so the
  first real run is the first check of the NDK, link, and signing steps.

### `.github/workflows/android.yml`
- The build steps moved into the script. The workflow keeps the toolchain setup
  and the cache and upload steps.
