<!--
NOTICE: Experimental mid-engine standard library wrappers for Ubel Stratum.
Waves 1–4 cover 100% of non-deferred C FFI exports across Mid-D-Man/mid-engine@0c0350a
plus jiggle_core (unity-chem-sim): 513 callable C exports across 15 .ubl modules.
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

## Wave 3 — Landed (37 callable C exports)

| File | Source Crate | Exports | Notes |
|---|---|---:|---|
| `mid_paint_cpu_ffi.ubl` | `mid-paint-cpu-ffi` | 17 | ABI v3: `lib.rs` (16) + `mdix.rs` (1, `mid_cpu_text_load_fonts`, requires `--features mdix` / rustc 1.85+) |
| `mid_prefab.ubl` | `mid-prefab` | 20 | Capture/spawn/node/remove/list, mdix/json load & dump, changes/revert/apply_targets/apply/unpack/save_variant/stale/id (`load_mdix` needs `--features dixscript` at runtime) |

## Wave 4 — Current (74 callable C exports, verified against `mid-engine@0c0350a`)

| File | Source Crate | Exports | Notes |
|---|---|---:|---|
| `mid_net.ubl` | `mid-net` | 41 | `ffi.rs` wire codec (12) + `driver_ffi.rs` schema/driver/server/stats (29) |
| `mid_net_quic.ubl` | `mid-net/transport-quinn-ffi` | 12 | Native QUIC/WebTransport (`lib name: mid_net_quic`); bundles `driver_ffi` so link alone; use `--features ring` if `aws-lc-rs` fails on ARMv7 |
| `mid_remote.ubl` | `mid-remote` | 5 | JSON-RPC 2.0 session over `MidEcsWorld`; bundles `mid_ecs` C ABI |
| `mid_editor_ffi.ubl` | `mid-editor-ffi` | 16 | Editor C ABI (`staticlib` only); supports `force-scalar`, `paint-cpu`, `paint-cpu-mdix` |

## Completion Status

- **All non-deferred C FFI crates wrapped**: **513** callable exports across Waves 1–4.
- **Blocked on `ubel_llvm` `#[repr(C)]` struct-by-value lowering**: **1,263** deferred Wave 2 exports (`mid-math` vector/matrix/SIMD/fixed-point modules, `mid-geom/src/ffi.rs` shape helpers, `mid-common` `CFixedStr*::new`/`from_cstr`).
- **Excluded internal tools**: `mid-paint-cpu/tools/wasm-hash` (7), `mid-raster/tools/wasm-hash` (6).
- **No C FFI today (`0` `extern "C"` exports)**: `mid-ui`, `mid-ui-mxui`, `mid-ui-text`, `mid-arena`.
