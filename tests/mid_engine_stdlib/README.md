<!--
NOTICE: Experimental mid-engine standard library wrappers for Ubel Stratum.
Waves 1–3 cover foundation, geometry, collision, string utilities, scalar/pointer
math, CPU software rasterizer + text rendering, and ECS prefabs verified 1:1
against Mid-D-Man/mid-engine@586d37b.
-->

# Experimental Mid Engine Standard Library for Ubel Stratum

This folder holds self-contained `.ubl` wrappers — one file per FFI-enabled crate —
staged under `tests/mid_engine_stdlib/` until Ubel's `summons` module system lands.

Every wrapper follows D31 (all `extern fn` calls and `Ptr<T>` stay inside `@tier(low)`),
uses opaque `extern type` handles usable from any tier, and avoids `impl`, traits,
user generics, and by-value `#[repr(C)]` structs so files match current `ubel_llvm` support.

## Wave 1 — Landed (132 callable C exports)

| File | Source Crate | Exports | Notes |
|---|---|---:|---|
| `mid_name.ubl` | `mid-name` | 5 | Entity names and path lookup on `MidEcsWorld` |
| `mid_platform.ubl` | `mid-platform` | 9 | `Barrier`, `Once`, deterministic `FixedHash` |
| `mid_log.ubl` | `mid-log` | 21 | Levels, tiers, colors, frame counter, rate limit, C log calls |
| `mid_ecs.ubl` | `mid-ecs` | 90 | Full world, hierarchy, commands, queries, change/removal tracking, spans, resources, clone/copy |
| `jiggle_core.ubl` | `jiggle_core` (`unity-chem-sim`) | 7 | ABI v2 Verlet chain solver and layout probes |

## Wave 2 — Landed (270 callable C exports)

| File | Source Crate | Callable | Deferred (by-value) | Notes |
|---|---|---:|---:|---|
| `mid_geom.ubl` | `mid-geom` | 47 | 44 | All `ffi_mesh.rs` handle/mesh/raycast/GPU-streams/instances exports; `ffi.rs` value shapes cataloged |
| `mid_parry.ubl` | `mid-parry` | 31 | 0 | All `shapes` (6), `queries` (12), `ray` (4), `point` (5), `sweep` (4) exports (pointer-based, 100% ready) |
| `mid_common_str.ubl` | `mid-common` | 33 | 6 | `CFixedStr32/64/256` ops, `flip_side_name`, `split_name_number`, `uniquename`, edit/fuzzy match, `MidStringSearch`; needs `staticlib`/`cdylib` re-export |
| `mid_math_core.ubl` | `mid-math` | 159 | 1213 | `noise` (35), `wide_batch` SIMD (33), `storage` f16/bf16/f8/bitmask (53), `rng` ptr-state (15), `helpers` angles (10), `curves` ptr/scalar (8), `color` LogLuv (3), `camera` ptr/scalar (2) |

## Wave 3 — Current (37 callable C exports, verified against `mid-engine@586d37b`)

| File | Source Crate | Exports | Notes |
|---|---|---:|---|
| `mid_paint_cpu_ffi.ubl` | `mid-paint-cpu-ffi` | 17 | ABI v3: `lib.rs` (16) + `mdix.rs` (1, `mid_cpu_text_load_fonts`, requires `--features mdix` / rustc 1.85+) |
| `mid_prefab.ubl` | `mid-prefab` | 20 | Expanded upstream from 10 → 20: capture/spawn/node/remove/list, mdix/json load & dump, changes/revert/apply_targets/apply/unpack/save_variant/stale/id (`load_mdix` needs `--features dixscript` at runtime) |

## Remaining FFI Waves

- **Wave 4**: `mid-net` (**41** exports: `driver_ffi.rs` 29, `ffi.rs` 12), `mid-net/transport-quinn-ffi` (**12**), `mid-remote` (**5**), `mid-editor-ffi` (**16**) — **74** exports total
- **Blocked on `ubel_llvm` `#[repr(C)]` struct-by-value lowering**: 1263 deferred Wave 2 exports (mostly `mid-math` vector/matrix/SIMD/fixed-point modules and `mid-geom/src/ffi.rs` shape helpers)
- **Excluded internal tools**: `mid-paint-cpu/tools/wasm-hash` (7), `mid-raster/tools/wasm-hash` (6)
- **No C FFI today (`0` `extern "C"` exports)**: `mid-ui`, `mid-ui-mxui`, `mid-ui-text`, `mid-arena`
