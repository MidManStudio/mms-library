# holll / anim

## Overview

The first-person hands and camera, with no raylib: clips from the arms rig as
the base pose (forward kinematics), two-bone inverse kinematics wherever a hand
has to meet something (a ledge, a wall, the aim point, a pull target), and
springs for weight. Rendering uploads the skinned mesh. The arms are the pack
the owner supplied, which matches Drillimpact's free "PSX First Person Arms";
its page allows commercial use without credit.

`tools/bake_arms.py path/to/arms_rig.glb` turns the rig into
`assets/arms.bin`, and `assets/arms.png` is the pack's skin texture.

## Modules

### `src/anim/mod.rs`

**What it does:** Re-exports the animation types.

### `src/anim/asset.rs`

**What it does:** Reads `assets/arms.bin`, built into the binary. All little
endian:

- header: `HARM`, u16 version 1, eye f32x3, u16 joints, u16 vertices,
  u32 indices, u16 clips
- joint: u8 name length, name, i16 parent (parents come first), rest
  translation and quaternion, inverse bind translation and quaternion
- vertex: position, normal, uv, joint ids u8x4, weights f32x4, hand share u8
- indices u16
- clip: name, u16 frames, f32 fps, u8 looping, then per frame and joint a
  translation i16x3 (times 8000) and quaternion i16x4 (times 32767)

**Decisions:** Baked instead of loading glTF at runtime: the APK needs no asset
packaging change, the result does not depend on raylib's skinning, and poses
can be tested without a window. 758 vertices are cheap to skin on the CPU.

### `src/anim/pose.rs`

**What it does:** Samples clips (loops wrap), blends masked joints and walks the
chain.

### `src/anim/ik.rs`

**What it does:** Analytic two-bone IK by the law of cosines with a pole for the
elbow (after Daniel Holden's "Simple Two Joint IK").

**Decisions:** Human limits keep it believable: the elbow folds no further than
150 degrees, the wrist bends no further than about 75, the forearm takes half
the hand's roll so the skin does not pinch, and the shoulder may slide up to
30 cm toward a target just out of reach.

### `src/anim/spring.rs`

**What it does:** An exact critically damped spring, after Holden's
"Spring-It-On".

### `src/anim/recoil.rs`

**What it does:** The revolver kick timed from the owner's video: up in 0.09 s,
then a damped settle. The wrist moves first, the elbow 33 ms later and the
shoulder 66 ms later.

### `src/anim/gesture.rs`

**What it does:** Keyed hand targets for the other spells: slam, raise, place,
slash, throw, loft and orb.

### `src/anim/hands/mod.rs`

**What it does:** The hands' state and cues, sway (turn lag, bob at about 2.8
steps a second, breathing, jump and landing dips, dash surge, slide roll,
floating), placement in the world, and skinning.

### `src/anim/hands/layers.rs`

**What it does:** Layers in order: relaxed hands (fists up for shield or magma),
the revolver (finger gun, aimed by IK, the thumb falling like a hammer, the left
hand braced under as in the video), gestures, punches, the pull's reach, clench
and yank, a hand resting on a wall, and both hands gripping a ledge through a
vault.

### `src/anim/view.rs`

**What it does:** The camera: eye height easing into slides, a lean off walls,
a wider view at speed, and over a ledge the eye held 0.5 m above the edge with
a nod, so the gripping hands stay in sight.

## Tests

### `tests/integration/anim.rs`

The asset loads; IK reaches without stretching; the idle loop has no seam;
planted hands stay on a ledge while the body rises; a shot kicks and settles;
and no vertex jumps under rapid fire, punches, gestures and a pull.

## CI and Workflows

The same as [arena](arena.md).

## Fixes and Problems

### `src/anim/hands/layers.rs`

- The bracing left hand vanished in one frame when a gesture started; it now
  eases out.

### `src/anim/view.rs`

- Vaulting hid the hands because the eye rose far above the edge they held.

### `tools/bake_arms.py`

- Looping clips end on a copy of their first pose, which would hold it for two
  frames each cycle; the baker drops it.
