# Arena design notes

Research behind the duel arena and how it was applied.

## The look

From the owner's sketch: a black sun with yellow rays over an abyss, a board to
start on, wide floating platforms spread into the distance, and a ring under the
sun. The ring is the ice ring: sliding on it is faster and longer.

## Movement

- Vault and mantle: probe ahead for a face, then onto its top, and check the
  landing. A reachable ledge beats a jump and a wall bounce, so short walls are
  never a bounce. Thin walls with ground behind are vaulted, the rest climbed.
- Jump buffering and coyote time keep presses forgiving; touch buttons must be
  single presses or a held thumb triggers moves on its own.
- Slide into jump keeps the speed (slide hop); ice makes it stronger.

## Hands: FK and IK

Keyframed clips give the base motion (FK); IK takes over only where a hand must
meet something, so planted hands stay put while the body moves. Climbing games
do the same for ledges and walls.

Rules applied from the animation guide the owner shared: real joint limits, IK
for contact and FK for free motion, a delay from wrist to elbow to shoulder,
and automatic checks for sliding hands, snapping joints and loop seams. Its
walking and pelvis rules do not apply to a pair of arms.

## Fireball

Timed from the owner's video: a finger gun aimed just below the crosshair with
the other hand braced under it, the wrist kicking up in about 0.09 s and
settling in about 0.17 s while the forearm hardly moves.

## Sky and shaders

A procedural sky drawn from each pixel's view ray, as raylib's skybox example
does with a cubemap, so no textures are needed. Android needs GLSL 100.

## Sources

- https://theorangeduck.com/page/simple-two-joint
- https://theorangeduck.com/page/spring-roll-call
- https://mocaponline.com/blogs/mocap-news/climbing-animation-games-guide
