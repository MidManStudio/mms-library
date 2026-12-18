// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/rage-bait-simulator.md, section "build.rs"
// ============================================================================
use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=ANDROID_NDK_HOME");
    println!("cargo:rerun-if-env-changed=RAYLIB_SOURCE_DIR");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") {
        return;
    }

    build_android_raylib();
}

fn build_android_raylib() {
    let ndk = env::var_os("ANDROID_NDK_HOME")
        .map(PathBuf::from)
        .expect("ANDROID_NDK_HOME must point to the Android NDK");
    let raylib_source = env::var_os("RAYLIB_SOURCE_DIR")
        .map(PathBuf::from)
        .expect("RAYLIB_SOURCE_DIR must point to the Raylib source tree");
    let native_glue = ndk.join("sources/android/native_app_glue");
    let cmake_toolchain = ndk.join("build/cmake/android.toolchain.cmake");

    if !raylib_source.join("CMakeLists.txt").is_file() {
        panic!(
            "Raylib CMakeLists.txt was not found at {}",
            raylib_source.display()
        );
    }
    if !native_glue.join("android_native_app_glue.c").is_file() {
        panic!(
            "Android native app glue was not found under {}",
            native_glue.display()
        );
    }

    let platform = env::var("ANDROID_PLATFORM").unwrap_or_else(|_| "29".to_owned());
    let android_platform = format!("android-{platform}");
    let cmake_flags = format!("-I{}", native_glue.display());
    let output = cmake::Config::new(&raylib_source)
        .define("BUILD_EXAMPLES", "OFF")
        .define("CMAKE_BUILD_TYPE", "Release")
        .define("CMAKE_SYSTEM_NAME", "Android")
        .define("CMAKE_SYSTEM_VERSION", &platform)
        .define("CMAKE_TOOLCHAIN_FILE", cmake_toolchain)
        .define("CMAKE_ANDROID_NDK", &ndk)
        .define("CMAKE_ANDROID_ARCH_ABI", "armeabi-v7a")
        .define("ANDROID_ABI", "armeabi-v7a")
        .define("ANDROID_PLATFORM", &android_platform)
        .define("PLATFORM", "Android")
        .define("OPENGL_VERSION", "ES 2.0")
        .define("CMAKE_C_FLAGS", &cmake_flags)
        .build();

    let lib_dir = output.join("lib");
    if !lib_dir.join("libraylib.a").is_file() {
        panic!(
            "Raylib Android static library was not produced in {}",
            lib_dir.display()
        );
    }

    cc::Build::new()
        .file(native_glue.join("android_native_app_glue.c"))
        .include(&native_glue)
        .define(
            "ANativeActivity_onCreate",
            "rage_bait_native_activity_on_create",
        )
        .compile("android_native_app_glue");

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=raylib");
    for library in ["log", "android", "EGL", "GLESv2", "OpenSLES", "c", "m"] {
        println!("cargo:rustc-link-lib={library}");
    }
    println!("cargo:rustc-link-arg=-Wl,-u,ANativeActivity_onCreate");
    println!("cargo:rustc-link-arg=-Wl,--wrap=fopen");
}
