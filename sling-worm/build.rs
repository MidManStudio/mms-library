// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "build.rs"
// ============================================================================
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(ubel_rules_linked)");
    println!("cargo:rerun-if-env-changed=ANDROID_NDK_HOME");
    println!("cargo:rerun-if-env-changed=RAYLIB_SOURCE_DIR");
    println!("cargo:rerun-if-env-changed=UBEL_BIN");
    println!("cargo:rerun-if-changed=ubel/sling_rules.ubl");
    println!("cargo:rerun-if-changed=ubel/ubel_shim.c");

    if env::var("UBEL_BIN").is_ok() {
        build_ubel_rules();
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        build_android_raylib();
    }
}

fn build_ubel_rules() {
    let ubel_bin = PathBuf::from(env::var_os("UBEL_BIN").expect("UBEL_BIN checked"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR must be set"));
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set"));
    let src_ubl = manifest_dir.join("ubel/sling_rules.ubl");
    let ir_path = out_dir.join("sling_rules.ll");
    let obj_path = out_dir.join("sling_rules.o");
    let lib_path = out_dir.join("libsling_rules.a");

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env_lower = env::var("TARGET")
        .unwrap_or_default()
        .replace('-', "_");
    let (ptr_bits, long_bits) = if target_arch == "arm" || target_arch == "x86" {
        ("32", "32")
    } else if target_os == "windows" {
        ("64", "32")
    } else {
        ("64", "64")
    };

    let emit_status = Command::new(&ubel_bin)
        .args([
            "emit",
            src_ubl.to_str().expect("UTF-8 path"),
            "-o",
            ir_path.to_str().expect("UTF-8 path"),
            "--ptr-bits",
            ptr_bits,
            "--long-bits",
            long_bits,
        ])
        .status()
        .expect("failed to execute UBEL_BIN");
    if !emit_status.success() {
        panic!("ubel-llvm emit failed for {}", src_ubl.display());
    }

    let clang = env::var(format!("CC_{target_env_lower}"))
        .or_else(|_| env::var("CLANG"))
        .unwrap_or_else(|_| "clang".to_owned());
    let ar = env::var(format!("AR_{target_env_lower}"))
        .unwrap_or_else(|_| "ar".to_owned());

    let mut clang_cmd = Command::new(&clang);
    clang_cmd.args(["-c", "-O2", "-fPIC", "-Wno-override-module"]);
    if let Ok(target) = env::var("TARGET") {
        // Android NDK wrapper scripts already bake the target triple into their filename.
        if !clang.contains("androideabi") && !clang.contains("android") {
            clang_cmd.args(["-target", &target]);
        }
    }
    let compile_status = clang_cmd
        .arg(&ir_path)
        .args(["-o"])
        .arg(&obj_path)
        .status()
        .expect("failed to invoke clang on emitted LLVM IR");
    if !compile_status.success() {
        panic!("clang failed compiling {}", ir_path.display());
    }

    let archive_status = Command::new(&ar)
        .arg("rcs")
        .arg(&lib_path)
        .arg(&obj_path)
        .status()
        .expect("failed to invoke archiver for libsling_rules.a");
    if !archive_status.success() {
        panic!("archiver failed creating {}", lib_path.display());
    }

    cc::Build::new()
        .file(manifest_dir.join("ubel/ubel_shim.c"))
        .compile("ubel_shim");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=sling_rules");
    println!("cargo:rustc-cfg=ubel_rules_linked");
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
    ensure_file(&lib_dir.join("libraylib.a"));

    cc::Build::new()
        .file(native_glue.join("android_native_app_glue.c"))
        .include(&native_glue)
        .define(
            "ANativeActivity_onCreate",
            "sling_worm_native_activity_on_create",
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

fn ensure_file(path: &Path) {
    if !path.is_file() {
        panic!("expected build artifact was not produced: {}", path.display());
    }
}
