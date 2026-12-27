# Arena movement, not wired in yet

The 3D duel movement (run, slide, long jump, wall jump, vault, abyss) with a
mirrored platform layout. It compiled and passed Clippy inside
`src/simulation/arena/`, but it has no tests, no drawing, and no controls.

To continue: move these files back to `src/simulation/arena/`, add
`pub mod arena;` to `src/simulation/mod.rs`, and add the `mid-math` dependency at
the same revision as the other mid-engine crates.
