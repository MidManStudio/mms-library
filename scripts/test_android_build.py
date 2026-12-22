# ============================================================================
# NOTICE: Full documentation, design decisions, and fix history for this file
# live in docs/android-build.md, section "scripts/test_android_build.py"
# ============================================================================
"""Tests for android_build.py. Run: python3 -m unittest discover -s scripts"""

import contextlib
import io
import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import android_build as ab  # noqa: E402

RAGE_BAIT = (Path(__file__).resolve().parent.parent / "rage-bait-simulator" / "android" / "build.toml")


def make_game(root: Path, name: str, config: str = "") -> None:
    folder = root / name / "android"
    folder.mkdir(parents=True)
    (folder / "build.toml").write_text(config, encoding="utf-8")
    (folder / "AndroidManifest.xml").write_text("<manifest/>", encoding="utf-8")


def run_main(*argv: str) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = ab.main(list(argv))
    return code, out.getvalue(), err.getvalue()


class GameSettings(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_discovers_only_games_with_settings(self) -> None:
        make_game(self.root, "beta")
        make_game(self.root, "alpha")
        (self.root / "docs").mkdir()
        self.assertEqual(ab.discover_games(self.root), ["alpha", "beta"])

    def test_defaults_follow_the_game_name(self) -> None:
        make_game(self.root, "demo-game")
        game = ab.load_game(self.root, "demo-game")
        self.assertEqual(game.package, "demo-game")
        self.assertEqual(game.lib, "demo_game")
        self.assertEqual(game.manifest, "demo-game/android/AndroidManifest.xml")
        self.assertEqual(game.keystore, "build/android/demo-game/debug.keystore")
        self.assertEqual(game.keystore_alias, "demogamedebug")
        self.assertEqual(game.keystore_cache_key, "demo-game-android-debug-keystore-v1")
        self.assertEqual(game.min_api, 29)
        self.assertEqual(game.apk_name, "demo-game-armv7-debug.apk")
        self.assertEqual(game.artifact_name, "demo-game-armv7-debug-apk")

    def test_rage_bait_keeps_its_original_signing_and_names(self) -> None:
        make_game(self.root, "rage-bait-simulator", RAGE_BAIT.read_text(encoding="utf-8"))
        game = ab.load_game(self.root, "rage-bait-simulator")
        self.assertEqual(game.lib, "rage_bait_simulator")
        self.assertEqual(game.keystore, "build/android/debug.keystore")
        self.assertEqual(game.keystore_alias, "ragebaitdebug")
        self.assertEqual(game.keystore_cache_key, "rage-bait-android-debug-keystore-v1")
        self.assertEqual(game.apk_name, "rage-bait-simulator-armv7-debug.apk")
        self.assertEqual(game.artifact_name, "rage-bait-simulator-armv7-debug-apk")

    def test_bad_input_is_rejected(self) -> None:
        make_game(self.root, "alpha")
        with self.assertRaisesRegex(ab.BuildError, "games with Android settings: alpha"):
            ab.load_game(self.root, "missing")
        with self.assertRaisesRegex(ab.BuildError, "not a valid game"):
            ab.load_game(self.root, "../alpha")
        make_game(self.root, "typo", 'pakage = "x"\n')
        with self.assertRaisesRegex(ab.BuildError, "unknown settings: pakage"):
            ab.load_game(self.root, "typo")
        make_game(self.root, "arm64", 'rust_target = "aarch64-linux-android"\n')
        with self.assertRaisesRegex(ab.BuildError, "not wired up"):
            ab.load_game(self.root, "arm64")
        make_game(self.root, "badapi", 'min_api = "29"\n')
        with self.assertRaisesRegex(ab.BuildError, "positive integer"):
            ab.load_game(self.root, "badapi")


class Toolchain(unittest.TestCase):
    def test_cargo_env_matches_the_original_workflow(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_game(root, "rage-bait-simulator", RAGE_BAIT.read_text(encoding="utf-8"))
            game = ab.load_game(root, "rage-bait-simulator")
            env = ab.toolchain_env(game, Path("/ndk"), Path("/work"))
        llvm = "/ndk/toolchains/llvm/prebuilt/linux-x86_64"
        self.assertEqual(env["ANDROID_NDK_HOME"], "/ndk")
        self.assertEqual(env["ANDROID_PLATFORM"], "29")
        self.assertEqual(env["RAYLIB_SOURCE_DIR"], "/work/build/android/raylib")
        linker = f"{llvm}/bin/armv7a-linux-androideabi29-clang"
        self.assertEqual(env["CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER"], linker)
        self.assertEqual(env["CC_armv7_linux_androideabi"], linker)
        self.assertEqual(env["AR_armv7_linux_androideabi"], f"{llvm}/bin/llvm-ar")
        self.assertEqual(
            env["BINDGEN_EXTRA_CLANG_ARGS"],
            f"--target=armv7a-linux-androideabi29 --sysroot={llvm}/sysroot "
            "-I/ndk/sources/android/native_app_glue",
        )

    def test_entry_symbol_check(self) -> None:
        good = "    12: 00001a40    36 FUNC    GLOBAL DEFAULT    12 ANativeActivity_onCreate"
        local = "    12: 00001a40    36 FUNC    LOCAL  DEFAULT    12 ANativeActivity_onCreate"
        self.assertTrue(ab.has_entry_symbol(good))
        self.assertFalse(ab.has_entry_symbol(local))
        self.assertFalse(ab.has_entry_symbol(""))


class Commands(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name) / "repo"
        self.root.mkdir()
        make_game(self.root, "demo")
        self.saved_env = dict(os.environ)

    def tearDown(self) -> None:
        os.environ.clear()
        os.environ.update(self.saved_env)
        self.tmp.cleanup()

    def test_list_and_info(self) -> None:
        code, out, _ = run_main("--root", str(self.root), "list")
        self.assertEqual((code, out.strip()), (0, "demo"))
        output_file = Path(self.tmp.name) / "github_output"
        code, out, _ = run_main(
            "--root", str(self.root), "info", "--game", "demo", "--github-output", str(output_file)
        )
        self.assertEqual(code, 0)
        written = output_file.read_text(encoding="utf-8")
        self.assertIn("keystore_cache_key=demo-android-debug-keystore-v1\n", written)
        self.assertIn("artifact_name=demo-armv7-debug-apk\n", written)
        self.assertIn("rust_target=armv7-linux-androideabi\n", out)

    def test_unknown_game_fails_with_a_message(self) -> None:
        code, _, err = run_main("--root", str(self.root), "info", "--game", "nope")
        self.assertEqual(code, 1)
        self.assertIn("games with Android settings: demo", err)

    def test_dry_run_prints_every_step_in_order_and_writes_nothing(self) -> None:
        os.environ.pop("GITHUB_OUTPUT", None)
        code, out, _ = run_main("--root", str(self.root), "build", "--game", "demo", "--dry-run")
        self.assertEqual(code, 0)
        steps = [
            "git clone --depth 1 --branch 6.0",
            "cargo build --release --target armv7-linux-androideabi -p demo --lib",
            "llvm-readelf",
            "aapt' package -f",
            "zip -q -r",
            "zipalign' -f -p 4",
            "keytool -genkeypair",
            "apksigner' sign",
            "apksigner' verify",
            "aapt' dump badging",
        ]
        position = 0
        for step in steps:
            found = out.find(step, position)
            self.assertGreaterEqual(found, 0, f"missing or out of order: {step}")
            position = found
        self.assertIn("apk_path=build/android/demo-armv7-debug.apk", out)
        self.assertFalse((self.root / "build").exists())

    def fake_sdk(self, entry_symbol: bool) -> Path:
        base = Path(self.tmp.name)
        ndk, sdk, bin_dir = base / "ndk", base / "sdk", base / "bin"
        llvm = ndk / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
        tools = sdk / "build-tools" / "34.0.0"
        for folder in (llvm, tools, bin_dir, sdk / "platforms" / "android-34"):
            folder.mkdir(parents=True)
        (sdk / "platforms" / "android-34" / "android.jar").write_text("jar")
        symbol = "GLOBAL DEFAULT 12 ANativeActivity_onCreate" if entry_symbol else "GLOBAL DEFAULT 12 other"
        fakes = {
            llvm / "llvm-readelf": f'echo "  1: 0 4 FUNC {symbol}"',
            tools / "aapt": 'while [ $# -gt 0 ]; do [ "$1" = "-F" ] && : > "$2"; shift; done',
            tools / "zipalign": 'for last; do :; done; : > "$last"',
            tools / "apksigner": 'while [ $# -gt 0 ]; do [ "$1" = "--out" ] && : > "$2"; shift; done',
            bin_dir / "zip": "true",
            bin_dir / "keytool": 'while [ $# -gt 0 ]; do [ "$1" = "-keystore" ] && : > "$2"; shift; done',
            bin_dir / "cargo": (
                'while [ $# -gt 0 ]; do [ "$1" = "--target" ] && t="$2"; shift; done; '
                'mkdir -p "target/$t/release"; : > "target/$t/release/libdemo.so"'
            ),
        }
        for path, body in fakes.items():
            path.write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
            path.chmod(path.stat().st_mode | stat.S_IEXEC)
        (self.root / "build" / "android" / "raylib").mkdir(parents=True)
        os.environ.update({
            "ANDROID_NDK_HOME": str(ndk),
            "ANDROID_HOME": str(sdk),
            "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}",
        })
        return sdk

    def test_real_run_with_fake_tools_produces_the_apk(self) -> None:
        self.fake_sdk(entry_symbol=True)
        code, out, err = run_main("--root", str(self.root), "build", "--game", "demo")
        self.assertEqual(code, 0, err)
        self.assertTrue((self.root / "build/android/demo-armv7-debug.apk").is_file())
        self.assertTrue((self.root / "build/android/demo/debug.keystore").is_file())
        self.assertIn("apk_path=build/android/demo-armv7-debug.apk", out)

    def test_missing_entry_symbol_fails_the_build(self) -> None:
        self.fake_sdk(entry_symbol=False)
        code, _, err = run_main("--root", str(self.root), "build", "--game", "demo")
        self.assertEqual(code, 1)
        self.assertIn("does not export ANativeActivity_onCreate", err)

    def test_missing_sdk_variable_fails_a_real_run(self) -> None:
        os.environ.pop("ANDROID_NDK_HOME", None)
        code, _, err = run_main("--root", str(self.root), "build", "--game", "demo")
        self.assertEqual(code, 1)
        self.assertIn("ANDROID_NDK_HOME is not set", err)


if __name__ == "__main__":
    unittest.main()
