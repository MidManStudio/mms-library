# gfx-testbed research notes

Written 2026-12-30. Target phone: Samsung SM-A135F (Galaxy A13 4G), Exynos 850,
Mali-G52, 1080x2408, Android 14, 32-bit ABIs only.

What each reference video shows is in [references.md](references.md).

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

1. Long grass after Ghost of Tsushima: curved blades, clumps, fewer blades far
   away.
2. A sky with sun and clouds, then a snow zone with trails.
3. Coarser terrain far away in the Blocks scene, which has four times the
   ground triangles of the meadow.
4. Per pixel cliff rock, if the per vertex edges look soft on the phone.
5. Leaf cards on near trees at Ultra.

## Checked for later

**Unity Adaptive Probe Volumes.** Baked probes placed automatically in 4x4x4
bricks, denser near geometry, stored in 3D textures and blended per pixel from
the 8 nearest, with compressed spherical harmonics. The idea carries over; the
per pixel 3D texture reads do not suit this GPU. Our version would be a coarse
probe grid read per vertex when the meshes are built.

**Signed distance fields.** Unreal ray marches them for soft shadows and sky
occlusion, aimed at desktop GPUs. On this phone the useful form is a small 2D
distance texture over the ground (shore foam, grass masks, soft shadows), not per
pixel marching.

**Gaussian splatting.** Depth sorting every frame is the main cost on mobile, and
current mobile work is about avoiding it. Not a way to draw this world on a
Mali-G52. Worth a single prop as an experiment at most.

## mid-engine alignment

mid-engine's rendering research names this phone as its reference and lists
measured 3D performance on its GPU as unknown. The testbed's numbers can answer
that. To keep the code liftable: generation produces plain arrays (`MeshData`),
and only `shared/gpu.rs` touches the GPU.

## Measured on the phone

Milestone 1, 2026-12-30: card grass at density 4 and 64 m ran at 59 fps with
120k triangles and 63 draws, CPU 4 ms per frame.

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
- https://docs.unity3d.com/Packages/com.unity.render-pipelines.universal@17.0/manual/probevolumes-concept.html
- https://discussions.unity.com/t/adaptive-probe-volume-urp-leaks-other-weird-behaviors/1547559
- https://dev.epicgames.com/documentation/unreal-engine/mesh-distance-fields-in-unreal-engine
- https://arxiv.org/html/2603.11531v1
- https://arxiv.org/html/2511.16298v1
