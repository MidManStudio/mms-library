# Experimental `mid_engine_stdlib` (under `tests/`)

These Ubel Stratum (`@tier(low)`) FFI wrappers live under `tests/` intentionally as an experimental bridge, not the official `mid-engine` standard library.

## Files

- `ecs_handle.ubl` - opaque `World` handle and two-call hierarchy wrappers matching `Mid-D-Man/mid-engine` (`crates/mid-ecs/src/ffi.rs`) and `ubel_stratum`'s `world_lifecycle.ubl`.
- `jiggle_abi.ubl` - bindings for `jiggle_core`'s 7 `jgl_*` C exports (`MidManStudio/unity-chem-sim`, ABI v2).
- `sling_worm_smoke.ubl` - combined smoke check verifying `mid-ecs` spawn count and `jiggle_core` struct sizes (`ParticleDef = 80`, `SolverArgs = 112`).

## Known Ubel FFI Limits

- Every `extern fn` call and `Ptr<T>` expression stays inside `@tier(low)` (decision D31).
- `jiggle_core` struct layouts are passed via raw `Ptr<u8>` byte buffers until struct pointer typing lands in `ubel_stratum`.
- Dynamic string conversion (`to_cstr()`) is not implemented yet; only `c"..."` literals are available.

## Building on a Rust + Clang Host

```bash
cargo rustc -p mid-ecs --release --lib --crate-type staticlib --manifest-path mid-engine/Cargo.toml
cargo rustc -p jiggle_core --release --lib --crate-type staticlib --manifest-path unity-chem-sim/Cargo.toml
ubel build tests/mid_engine_stdlib/sling_worm_smoke.ubl -o /tmp/sw_smoke -- -Lmid-engine/target/release -Lunity-chem-sim/target/release
/tmp/sw_smoke
```
