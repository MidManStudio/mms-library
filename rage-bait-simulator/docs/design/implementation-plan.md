# Rage Bait Simulator: Implementation Plan

This is a planning document, not a locked design. It turns the current game
brief into a modular implementation path and records decisions that still need
the game's owner.

## Architecture Proposal

Keep the simulation independent of Raylib so rules can be tested natively.
Raylib input, camera transforms, drawing, and audio should adapt to that
simulation rather than own gameplay state.

Android is the first target. Match Tower of Babylon's Android configuration:
minimum API 29, target API 34, Android platform 34, build-tools 34.0.0, NDK
r26d, Rust target `armv7-linux-androideabi` (`armeabi-v7a`), and landscape
orientation. The first artifact is a manually triggered, debug-signed APK.
Validate Raylib startup and packaging early while keeping gameplay rules
host-testable. Reuse the configuration and workflow conventions, not Tower's
C99 build script.

| Setting | Initial value |
| --- | --- |
| Minimum Android API | 29 |
| Target SDK / platform | 34 |
| Android build-tools | 34.0.0 |
| Android NDK | r26d |
| Rust target | `armv7-linux-androideabi` |
| Android ABI | `armeabi-v7a` |
| Orientation | Landscape |
| Workflow trigger | Manual (`workflow_dispatch`) |
| Artifact | Debug-signed APK |

Organize systems by responsibility, adding deeper modules as behavior grows:

```text
src/
  app/                 # Startup, state transitions, and system wiring
  simulation/
    run/               # Run lifecycle, task progression, and persistent curses
    character/         # Sculpted traits, movement consequences, and collision shape
    hazards/           # Hazard behavior and world-state changes
    cards/             # Five-card draft and stacking effects
  input/               # Actions separated from Android touch bindings
  camera/              # Camera modes, triggers, and transitions
  animation/           # Procedural motion, including jiggle simulation
  data/                # DixScript loading and content validation
  rendering/           # Raylib world and presentation code
  ui/                  # Task, sculpting, death, and card-draft interfaces
```

Game-authored structured content should use `.mdix`: task definitions,
politician and drone lines, billboard messages, hazard tuning, card effects,
character limits, and environmental values. Rust owns simulation behavior.
Keep binary media in `assets/`.

## Android Touch Controls

Use an on-screen analog joystick for player-controlled movement and contextual
action buttons for nearby interactions. Movement is ground-bound with full
360-degree steering and traversal, not forward-only or on rails. The exact
camera look/rotation uses a right-side swipe or drag area.

Tower of Babylon's `src/input/touch_controls.c` and `.h` provide useful
patterns: a floating stick appears under the left thumb, finger roles stay
assigned until touch-up, stick movement has a deadzone and time-based smoothing,
and camera-look drag stays separate from action-button taps. Recreate those
ideas in the game's Rust input layer rather than porting the C implementation
directly.

The game's random changes should be driven by explicit run state. A fresh run
can receive a new seed, while tests can provide fixed seeds to verify
reshuffling, card distribution, and difficulty stacking reproducibly.

## Jiggle and Character Modeling

The `unity-chem-sim` package `com.midmanstudio.allthingsjiggle` targets chains
of bones and also includes a lattice solver for non-skinned meshes. Its
independent Rust crate, `jiggle_core`, is a dependency-free Verlet solver with
pose constraints, colliders, force fields, sleep, and fixed-step simulation.

The game's brief rules out a traditional skeleton or rig. Before implementing
character motion, compare the crate's particle and lattice behavior with a
game-owned point-mass/constraint model. Reuse or adapt only the useful solver
parts; do not bring in Unity components or assume a bone chain is the right
representation. The `MidManStudio_Unity` repository search found no matching
jiggle source to reuse directly.

Sculpted proportions should feed into explicit gameplay traits and collision
geometry. Keep those rules separate from the visual jiggle solver so animation
cannot silently change the intended movement or hitbox balance.

Sculpting happens before a new run. Later promises of re-customization are
political bait; they do not grant another sculpting session during that run.

## Vertical Slice Milestones

1. **Android technical spike:** build and install a minimal Raylib APK using
   the configuration above. The initial Raylib scene and touch-input spike
   exist, along with a manual APK workflow. The first workflow build and
   device/emulator installation still need verification. Confirm startup,
   joystick, right-side camera drag, landscape screen scaling, and APK
   installation. Adapt Tower of Babylon's workflow conventions to the Rust
   build.
2. **Graybox movement:** add a controllable character, desert-scale movement,
   collision, full-direction joystick movement, contextual actions, and the
   default isometric-like camera.
3. **One task and hazard:** load one task from `.mdix`, show its political
   messaging, and implement a pop-up dune turret with a readable warning
   telegraph, clear feedback, and failure states.
4. **Camera disruption:** add one deliberate first-person trigger and test the
   return transition without changing simulation rules.
5. **Death and revival:** reshuffle world state from run state, show five cards
   with exactly four stacking disadvantages and one correct answer, apply the
   selected effect, and resume the run. Present the correct choice through
   misleading political language rather than labeling it as obviously right.
6. **Sculpting and procedural motion:** prototype bounded character traits,
   connect those traits to movement and collision, then add a separate jiggle
   simulation after its reference/reuse decision is settled.
7. **Content and platforms:** expand tasks, hazards, feedback, and Android
   packaging after the vertical slice is playable and testable.

## First-Slice Acceptance Targets

- The player can complete one task in a small desert test area.
- The game installs and launches as an Android debug APK.
- The player can turn and move through the 3D space with the virtual joystick.
- Right-side touch drag controls camera look without blocking action buttons.
- A dune turret telegraphs, emerges, and can hit the player.
- A camera trigger can switch between the default view and first person.
- At least one hazard can cause failure and a revival.
- A revival changes the run's hazard state and presents exactly five cards:
  four disadvantages and one correct answer.
- Choosing a disadvantage changes later gameplay and survives the next revival.
- Tests cover card counts, disadvantage stacking, deterministic seeded
  reshuffles, and separation of simulation rules from rendering.

## Decisions to Set Before Implementation

- The desired boundary for procedural motion: character-only, or also props,
  hazards, and the environment.
