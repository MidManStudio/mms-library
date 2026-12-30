# gfx-testbed research notes

Written 2026-12-30. Target phone: Samsung SM-A135F (Galaxy A13 4G), Exynos 850,
Mali-G52, 1080x2408, Android 14, 32-bit ABIs only.

## Reference videos

Audio was transcribed offline, so small wording errors are possible.

**Procedural world** (40 s, Italian audio, English captions). A 3D grid of
points defines the land. On its own that looks blocky, so the author wraps a
smooth quad skin around it using code from their building system, then adds
grass, trees and flowers. The world generates endlessly and handmade places such
as villages can be stamped at any point. The skin looks like surface nets; the
video does not name the method.

**Grass** (128 s, Quest 2).
- Cards with a clump of blades, with the mesh trimmed to cut empty pixels.
- Chunks culled by distance and by view.
- Light painted into a greyscale texture, multiplied by a two-colour gradient.
- Rays from above make a per-chunk mask (no grass on roads or buildings).
- A per-chunk colour map makes dry patches.

**Water** (22 s, captions only). A flat sheet and one packed cellular noise
texture, scrolled, with no simulation. Scrolling alone looks dead, so the flow
bends around stones and foam appears on contact. The waterfall is the same sheet
folded.

**Dungeons** (625 s, German audio, Godot add-on). Random rooms are pushed apart
until none overlap, doors are joined by pathfinding, union-find checks that
everything is reachable, and stairs are added until floors connect.

## Decisions for milestone 1

| Topic | Choice | Reason |
|---|---|---|
| Terrain | height field, 2 m mesh | cheapest thing that shows lighting |
| Probes | 1 m grid: height, sun, sky, dry, ground | one source for all meshes |
| Lighting | baked into vertex colours | no shadow maps on this GPU yet |
| Grass | blades and cards, switchable | the trade-off has to be measured |
| Foliage | opaque low-poly canopies, dome normals | no overdraw from leaf cards |
| GL | ES 2.0 | already works in this repo, no instancing needed |

"Probe values" is read here as both the sample points that shape the world and
light probes.

## What the sources say

**Alpha testing on Mali.** Arm advises against `discard` and alpha-to-coverage,
which force a late depth test. Solid blades avoid both. Measurements elsewhere
disagree: one developer found solid blades slower than masked cards, another
found they looked better. Hence the toggle.

**Grass shape.** Ghost of Tsushima style grass bends blade normals sideways,
thickens blades seen edge on and groups them into clumps. Only clumping is in.

**Light probes.** One shipped approach blends the 8 nearest probes per vertex
using two bands of spherical harmonics. A probe can be packed into a few bytes
with a sky visibility term. We store sun and sky only, which is enough while the
sun does not move.

**Foliage.** Common practice is to take leaf normals from a dome or sphere, bake
ambient occlusion into vertex colours and use impostors for distant trees.

**Water.** Valve's flow map method blends two texture layers half a phase apart
and adds noise to hide the pulsing.

**Surface nets.** A candidate for cliffs and caves. It does not solve level of
detail seams by itself.

## raylib 6.0 on Android

- The default shaders use `mediump`, which tears thin geometry on Mali.
- The EGL code asks for a version 2 context even in an ES 3.0 build. Drivers
  often return 3.x anyway. The HUD prints the version the phone gives.
- `DrawMeshInstanced` creates and deletes a buffer on every call.
- Mesh indices are 16-bit, so an indexed mesh holds at most 65,535 vertices.
- A window smaller than the screen is upscaled by Android, with touch positions
  mapped to match.
- Rust builds `armv7-linux-androideabi` with NEON off. The APK workflow turns it
  on for this game. `mid-math`'s hand-written NEON is 64-bit only either way.

## Next experiments

1. Measure blades against cards at each density on the phone.
2. Grass LOD: fewer, wider blades far away.
3. Terrain at 1 m near the camera for sharper shadows.
4. Surface nets chunks for cliffs, then water with a flow map.
5. ES 3.0 and instancing, only if vertex memory becomes the limit.

## Sources

- https://support.arm.com/documentation/101897/0304/Optimizing-application-logic/Optimizing-the-draw-call-render-order
- https://maximus-diximus.itch.io/kithbound/devlog/1670921/the-grass-was-the-whole-problem
- https://github.com/bultodepapas/OpenRCsimulator/blob/main/docs/research/landscape-investigations/05-grass-rendering.md
- https://github.com/2Retr0/GodotGrass
- https://www.advances.realtimerendering.com/s2025/content/SOUSA_SIGGRAPH_2025_Final.pdf
- https://media.gdcvault.com/gdc2025/Slides/Cao_Luyan_DecodingLightNeural.pdf
- https://polycount.com/discussion/125920/correct-vertex-normals-for-foliage
- https://www.artstation.com/blogs/suhdaj/rD2o3/road-to-tank-squad-02-shaders-materials-and-vegetation
- https://github.com/grapefruitlips/octahedralimpostors
- https://www.advances.realtimerendering.com/s2010/Vlachos-Waterflow(SIGGRAPH%202010%20Advanced%20RealTime%20Rendering%20Course).pdf
- https://gamedev.net/forums/topic/719387-surface-nets-lod-chunk-structure
- https://www.Github.com/raysan5/raylib/issues/3487
- https://www.gsmarena.com/samsung_galaxy_a13-11402.php
