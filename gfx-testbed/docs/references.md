# Reference videos

Notes on each video shared for this testbed. The files themselves are not in the
repository and are not kept between chats, so share one again when its topic
comes up and frame detail is needed. Audio was transcribed offline.

## Used so far

**Every hill in our MMO is still made of cubes** (57 s). Blocks stay underneath.
On top: one smooth walkable surface within a centimetre of what is seen, soft
terraces, rock only on true cliffs picked per pixel, blended ground materials,
grass that moves out of the way, boulders at the foot of slopes and slabs on
ledges, water that follows every bank, then sky and weather.
In the Blocks scene: smooth and terraced surfaces, cliff rock (per vertex, not
per pixel), rocks, water, parting grass. Not yet: sky and weather.

**GTA6 trees are fake** (76 s). A flat tree card is over 80% empty, and every
empty pixel is still shaded and discarded. Cutting the card into strips trimmed
to the outline trades a few triangles for much less wasted fill. Octahedral
impostors add photographs from many angles so the card survives a moving camera.
In `shared/impostor.rs`: trimmed strips and eight views round the trunk. A walking
camera does not need views from above.

**This water is flat** (22 s). One sheet, one packed noise texture, no
simulation; the flow bends round stones and foam marks contact. In
`shared/water.rs`. Not yet: the folded waterfall.

**Procedural world** (40 s). A grid of points defines the land and a smooth skin
is wrapped round it; handmade places can be stamped anywhere.

**Video game grass is a lie** (128 s). Trimmed cards, chunk culling, light
painted into the texture, masks and colour maps per chunk. In the card grass.

## Waiting for their turn

**How grass works in Ghost of Tsushima** (304 s). For long grass: curved
multi-segment blades, clumps, wind. Not analysed in detail yet.

**RDT_20261230_122432** (39 s). Snow: blue sky light in shadows, footprints and
trails pressed into the snow, sparkling grains, tracks refilling. For the snow
zone.

**How game studios make tire tracks** (25 s). A second texture or render target
records where things have been and the ground is pushed down along it. Also for
snow.

**How procedural wood splinters in Unity** (97 s). Voronoi pieces stretched
along the grain, thrown along the blow, drawn from a small pool.

**Procedurally generated 3D dungeons** (625 s). Random rooms pushed apart, doors
joined by pathfinding, union-find to check that everything is reachable.
