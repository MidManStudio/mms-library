<!--
NOTICE: Experimental mid-engine standard library wrappers for Ubel Stratum.
Wave 1 covers core foundation crates with complete C ABI export parity.
-->

# Experimental Mid Engine Standard Library for Ubel Stratum

This folder holds self-contained `.ubl` wrappers — one file per FFI-enabled crate —
staged under `tests/mid_engine_stdlib/` until Ubel's `summons` module system lands.

Every wrapper follows D31 (all `extern fn` calls and `Ptr<T>` stay inside `@tier(low)`),
uses opaque `extern type` handles usable from any tier, and avoids `impl`, traits,
and user generics so files remain aligned with current `ubel_llvm` support.

## Wave 1 (132 C exports)

| File | Source Crate | Exports | Notes |
|---|---|---:|---|
| `mid_name.ubl` | `mid-name` | 5 | Entity names and path lookup on `MidEcsWorld` |
| `mid_platform.ubl` | `mid-platform` | 9 | `Barrier`, `Once`, deterministic `FixedHash` |
| `mid_log.ubl` | `mid-log` | 21 | Levels, tiers, colors, frame counter, rate limit, C log calls |
| `mid_ecs.ubl` | `mid-ecs` | 90 | Full world, hierarchy, commands, queries, change/removal tracking, spans, resources, clone/copy |
| `jiggle_core.ubl` | `jiggle_core` (`unity-chem-sim`) | 7 | ABI v2 Verlet chain solver and layout probes |

## Full `mid-engine` FFI Audit (remaining waves)

- `mid-math`: **1,340** `extern "C"` exports across 20 files in `crates/mid-math/src/ffi/`
- `mid-geom`: **91** exports (`ffi.rs`: 44, `ffi_mesh.rs`: 47)
- `mid-net`: **41** exports (`ffi.rs`: 12, `driver_ffi.rs`: 29)
- `mid-common`: `ffi/string.rs` (`CFixedStr32` / `64` / `256`)
- `mid-parry`: **16** exports (`queries`, `ray`, `shapes`)
- `mid-paint-cpu-ffi`: **16** exports (CPU raster canvas, fonts, text, allocator)
- `mid-editor-ffi`: **16** exports
- `mid-net/transport-quinn-ffi`: **12** exports
- `mid-prefab`: **10** exports
- `mid-remote`: **5** exports
- No C FFI today (`0` `extern "C"` exports): `mid-ui`, `mid-ui-mxui`, `mid-ui-text`, `mid-arena`
