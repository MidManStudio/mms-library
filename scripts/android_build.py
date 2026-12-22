#!/usr/bin/env python3
# ============================================================================
# NOTICE: Full documentation, design decisions, and fix history for this file
# live in docs/android-build.md, section "scripts/android_build.py"
# ============================================================================
"""Build a debug-signed Android APK for one game in this repository."""

from __future__ import annotations

import argparse
import os
import re
import shlex
import shutil
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
CONFIG_PATH = "android/build.toml"
HOST_TAG = "linux-x86_64"
RAYLIB_URL = "https://github.com/raysan5/raylib.git"
ENTRY_SYMBOL = "ANativeActivity_onCreate"
DEFAULT_BUILD_TOOLS = "34.0.0"
DEFAULT_PLATFORM = "34"
KEYSTORE_PASSWORD = "android"
GAME_NAME = re.compile(r"[a-z0-9][a-z0-9_-]*")


class BuildError(Exception):
    """A problem the person running the build can fix."""


@dataclass(frozen=True)
class Target:
    abi: str
    clang: str
    label: str


TARGETS = {
    "armv7-linux-androideabi": Target("armeabi-v7a", "armv7a-linux-androideabi", "armv7"),
}

SETTINGS = {
    "package",
    "lib",
    "manifest",
    "rust_target",
    "min_api",
    "raylib_ref",
    "keystore",
    "keystore_alias",
    "keystore_cache_key",
    "keystore_dname",
}


@dataclass(frozen=True)
class Game:
    name: str
    package: str
    lib: str
    manifest: str
    rust_target: str
    min_api: int
    raylib_ref: str
    keystore: str
    keystore_alias: str
    keystore_cache_key: str
    keystore_dname: str

    @property
    def target(self) -> Target:
        return TARGETS[self.rust_target]

    @property
    def apk_name(self) -> str:
        return f"{self.name}-{self.target.label}-debug.apk"

    @property
    def artifact_name(self) -> str:
        return f"{self.name}-{self.target.label}-debug-apk"


def discover_games(root: Path) -> list[str]:
    return sorted(path.parent.parent.name for path in root.glob(f"*/{CONFIG_PATH}"))


def load_game(root: Path, name: str) -> Game:
    if not GAME_NAME.fullmatch(name):
        raise BuildError(f"'{name}' is not a valid game directory name")
    path = root / name / CONFIG_PATH
    if not path.is_file():
        known = ", ".join(discover_games(root)) or "none"
        raise BuildError(f"no {name}/{CONFIG_PATH} (games with Android settings: {known})")
    with path.open("rb") as handle:
        raw = tomllib.load(handle)
    unknown = sorted(set(raw) - SETTINGS)
    if unknown:
        raise BuildError(f"{path.name} has unknown settings: {', '.join(unknown)}")

    package = text_setting(raw, "package", name)
    short = name.replace("-", "").replace("_", "")
    game = Game(
        name=name,
        package=package,
        lib=text_setting(raw, "lib", package.replace("-", "_")),
        manifest=text_setting(raw, "manifest", f"{name}/android/AndroidManifest.xml"),
        rust_target=text_setting(raw, "rust_target", "armv7-linux-androideabi"),
        min_api=int_setting(raw, "min_api", 29),
        raylib_ref=text_setting(raw, "raylib_ref", "6.0"),
        keystore=text_setting(raw, "keystore", f"build/android/{name}/debug.keystore"),
        keystore_alias=text_setting(raw, "keystore_alias", f"{short}debug"),
        keystore_cache_key=text_setting(
            raw, "keystore_cache_key", f"{name}-android-debug-keystore-v1"
        ),
        keystore_dname=text_setting(
            raw, "keystore_dname", f"CN={name} Debug,O=MidManStudio,C=US"
        ),
    )
    if game.rust_target not in TARGETS:
        wired = ", ".join(TARGETS)
        raise BuildError(f"rust_target '{game.rust_target}' is not wired up (supported: {wired})")
    return game


def text_setting(raw: dict, key: str, default: str) -> str:
    value = raw.get(key, default)
    if not isinstance(value, str) or not value:
        raise BuildError(f"'{key}' must be a non-empty string")
    return value


def int_setting(raw: dict, key: str, default: int) -> int:
    value = raw.get(key, default)
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise BuildError(f"'{key}' must be a positive integer")
    return value


def toolchain_env(game: Game, ndk: Path, root: Path) -> dict[str, str]:
    """Environment for cargo: NDK linker and tools, plus what build.rs reads."""
    llvm = ndk / "toolchains" / "llvm" / "prebuilt" / HOST_TAG
    clang = f"{game.target.clang}{game.min_api}"
    lower = game.rust_target.replace("-", "_")
    upper = lower.upper()
    glue = ndk / "sources" / "android" / "native_app_glue"
    return {
        "ANDROID_NDK_HOME": str(ndk),
        "ANDROID_PLATFORM": str(game.min_api),
        "RAYLIB_SOURCE_DIR": str(root / "build" / "android" / "raylib"),
        f"CARGO_TARGET_{upper}_LINKER": str(llvm / "bin" / f"{clang}-clang"),
        f"CC_{lower}": str(llvm / "bin" / f"{clang}-clang"),
        f"AR_{lower}": str(llvm / "bin" / "llvm-ar"),
        "BINDGEN_EXTRA_CLANG_ARGS": f"--target={clang} --sysroot={llvm / 'sysroot'} -I{glue}",
    }


def has_entry_symbol(readelf_output: str) -> bool:
    return re.search(rf"GLOBAL.*{ENTRY_SYMBOL}", readelf_output) is not None


class Runner:
    """Runs or, with dry_run, only prints each step."""

    def __init__(self, dry_run: bool) -> None:
        self.dry_run = dry_run

    def run(self, cmd: list, env: dict | None = None, cwd: Path | None = None,
            capture: bool = False) -> str:
        print("+ " + " ".join(shlex.quote(str(part)) for part in cmd), flush=True)
        if self.dry_run:
            for key, value in (env or {}).items():
                print(f"    {key}={value}")
            return ""
        result = subprocess.run(
            [str(part) for part in cmd],
            cwd=cwd,
            env={**os.environ, **(env or {})},
            check=True,
            text=True,
            capture_output=capture,
        )
        return result.stdout if capture else ""

    def copy(self, source: Path, destination: Path) -> None:
        print(f"+ cp {shlex.quote(str(source))} {shlex.quote(str(destination))}", flush=True)
        if not self.dry_run:
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, destination)

    def reset_dir(self, path: Path) -> None:
        print(f"+ rm -rf {shlex.quote(str(path))}", flush=True)
        if not self.dry_run and path.exists():
            shutil.rmtree(path)


def require_dir(name: str, dry_run: bool) -> Path:
    value = os.environ.get(name)
    if value:
        return Path(value)
    if dry_run:
        return Path(f"<{name}>")
    raise BuildError(f"{name} is not set")


def build_apk(game: Game, root: Path, runner: Runner) -> Path:
    ndk = require_dir("ANDROID_NDK_HOME", runner.dry_run)
    sdk = require_dir("ANDROID_HOME", runner.dry_run)
    build_tools = sdk / "build-tools" / os.environ.get("ANDROID_BUILD_TOOLS_VERSION", DEFAULT_BUILD_TOOLS)
    android_jar = sdk / "platforms" / f"android-{os.environ.get('ANDROID_PLATFORM_VERSION', DEFAULT_PLATFORM)}" / "android.jar"
    aapt, zipalign, apksigner = (build_tools / tool for tool in ("aapt", "zipalign", "apksigner"))
    readelf = ndk / "toolchains" / "llvm" / "prebuilt" / HOST_TAG / "bin" / "llvm-readelf"

    manifest = root / game.manifest
    if not runner.dry_run:
        for needed in (manifest, aapt, zipalign, apksigner, android_jar, readelf):
            if not needed.exists():
                raise BuildError(f"missing {needed}")

    out_dir = root / "build" / "android"
    raylib_dir = out_dir / "raylib"
    package_dir = out_dir / f"{game.name}-package"
    unsigned = out_dir / f"{game.name}-unsigned.apk"
    aligned = out_dir / f"{game.name}-aligned.apk"
    final = out_dir / game.apk_name
    keystore = root / game.keystore
    library = f"lib{game.lib}.so"

    if not raylib_dir.exists():
        runner.run(["git", "clone", "--depth", "1", "--branch", game.raylib_ref, RAYLIB_URL, raylib_dir])
    runner.run(
        ["cargo", "build", "--release", "--target", game.rust_target, "-p", game.package, "--lib"],
        env=toolchain_env(game, ndk, root),
        cwd=root,
    )

    runner.reset_dir(package_dir)
    packaged = package_dir / "lib" / game.target.abi / library
    runner.copy(root / "target" / game.rust_target / "release" / library, packaged)
    symbols = runner.run([readelf, "--dyn-syms", packaged], capture=True)
    if not runner.dry_run and not has_entry_symbol(symbols):
        raise BuildError(f"{library} does not export {ENTRY_SYMBOL}")

    runner.run([aapt, "package", "-f", "-M", manifest, "-I", android_jar, "-F", unsigned])
    runner.run(["zip", "-q", "-r", unsigned, "lib"], cwd=package_dir)
    runner.run([zipalign, "-f", "-p", "4", unsigned, aligned])

    if runner.dry_run or not keystore.exists():
        if not runner.dry_run:
            keystore.parent.mkdir(parents=True, exist_ok=True)
        runner.run([
            "keytool", "-genkeypair", "-noprompt",
            "-keystore", keystore, "-alias", game.keystore_alias,
            "-storepass", KEYSTORE_PASSWORD, "-keypass", KEYSTORE_PASSWORD,
            "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000",
            "-dname", game.keystore_dname,
        ])
    runner.run([
        apksigner, "sign", "--ks", keystore, "--ks-key-alias", game.keystore_alias,
        "--ks-pass", f"pass:{KEYSTORE_PASSWORD}", "--key-pass", f"pass:{KEYSTORE_PASSWORD}",
        "--out", final, aligned,
    ])
    runner.run([apksigner, "verify", "--verbose", final])
    runner.run([aapt, "dump", "badging", final])
    return final


def emit(values: dict[str, str], github_output: str | None) -> None:
    for key, value in values.items():
        print(f"{key}={value}")
    if github_output:
        with open(github_output, "a", encoding="utf-8") as handle:
            for key, value in values.items():
                handle.write(f"{key}={value}\n")


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help="repository root")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list", help="print games that have Android settings")
    for name, help_text in (("info", "print a game's settings"), ("build", "build its APK")):
        sub = commands.add_parser(name, help=help_text)
        sub.add_argument("--game", required=True)
        sub.add_argument("--github-output", default=os.environ.get("GITHUB_OUTPUT"))
        if name == "build":
            sub.add_argument("--dry-run", action="store_true", help="print the steps only")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    root = args.root.resolve()
    try:
        if args.command == "list":
            print("\n".join(discover_games(root)))
            return 0
        game = load_game(root, args.game)
        if args.command == "info":
            emit({
                "package": game.package,
                "rust_target": game.rust_target,
                "keystore": game.keystore,
                "keystore_cache_key": game.keystore_cache_key,
                "apk_name": game.apk_name,
                "artifact_name": game.artifact_name,
            }, args.github_output)
            return 0
        final = build_apk(game, root, Runner(args.dry_run))
        emit({
            "apk_path": final.relative_to(root).as_posix(),
            "artifact_name": game.artifact_name,
        }, args.github_output)
        return 0
    except BuildError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    except subprocess.CalledProcessError as error:
        print(f"error: command failed with exit code {error.returncode}", file=sys.stderr)
        return error.returncode or 1


if __name__ == "__main__":
    sys.exit(main())
