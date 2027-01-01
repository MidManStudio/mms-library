// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/shaders.rs"
// ============================================================================
//! One shader body for both GL dialects. All lighting is already in the vertex
//! colour, so the fragment stage only mixes in fog.
//!
//! Positions are `highp`: the default `mediump` rounds them to 16 bits on Mali,
//! which tears thin geometry such as grass.

#[cfg(any(target_os = "android", feature = "gles"))]
mod dialect {
    pub const VERTEX: &str = "#version 100\nprecision highp float;\n";
    pub const FRAGMENT: &str =
        "#version 100\nprecision mediump float;\n#define FRAG gl_FragColor\n";
}

#[cfg(not(any(target_os = "android", feature = "gles")))]
mod dialect {
    pub const VERTEX: &str = "#version 330\n#define attribute in\n#define varying out\n";
    pub const FRAGMENT: &str =
        "#version 330\n#define varying in\n#define texture2D texture\nout vec4 FRAG;\n";
}

const VERTEX_BODY: &str = "
attribute vec3 vertexPosition;
attribute vec4 vertexColor;
attribute vec2 vertexTexCoord2;
#ifdef CUTOUT
attribute vec2 vertexTexCoord;
varying vec2 uv;
#endif
uniform mat4 mvp;
uniform vec3 camPos;
uniform float time;
uniform float windPower;
uniform float fadeRange;
uniform vec2 fogRange;
// Walker's feet, and the radius grass parts within.
uniform vec4 pusher;
varying vec4 tint;
void main() {
    vec3 p = vertexPosition;
    float h = vertexTexCoord2.x;
    float d = length(p.xz - camPos.xz);
    float gust = sin(time * 1.7 + vertexTexCoord2.y + p.x * 0.23 + p.z * 0.17);
    p.xz += vec2(0.8, 0.5) * (gust * h * windPower);
    vec2 away = p.xz - pusher.xz;
    float r = length(away);
    float push = clamp(1.0 - r / pusher.w, 0.0, 1.0) * step(abs(vertexPosition.y - h - pusher.y), 1.0);
    p.xz += away / max(r, 0.001) * (push * h * 1.6);
    p.y -= push * h * 0.6;
    // Faded blades sink below ground; shrinking alone leaves leaning tips showing on slopes.
    float gone = 1.0 - clamp((fadeRange - d) / (fadeRange * 0.25), 0.0, 1.0);
    p.y -= gone * (h + 0.35);
#ifdef CUTOUT
    uv = vertexTexCoord;
#endif
    tint = vec4(vertexColor.rgb, clamp((d - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0));
    gl_Position = mvp * vec4(p, 1.0);
}
";

const SOLID_BODY: &str = "
uniform vec3 fogColor;
varying vec4 tint;
void main() {
    FRAG = vec4(mix(tint.rgb, fogColor, tint.a), 1.0);
}
";

const CUTOUT_BODY: &str = "
uniform sampler2D texture0;
uniform vec3 fogColor;
varying vec4 tint;
varying vec2 uv;
void main() {
    vec4 texel = texture2D(texture0, uv);
    if (texel.a < 0.5) discard;
    FRAG = vec4(mix(tint.rgb * texel.r * 1.3, fogColor, tint.a), 1.0);
}
";

const ACTOR_VERTEX: &str = "
attribute vec3 vertexPosition;
attribute vec4 vertexColor;
uniform mat4 mvp;
uniform float lift;
varying vec4 tint;
void main() {
    tint = vec4(vertexColor.rgb * lift, 1.0);
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
";

const ACTOR_FRAGMENT: &str = "
varying vec4 tint;
void main() {
    FRAG = tint;
}
";

// Time is wrapped here, in highp: a mediump fragment shader would stutter after
// a few minutes.
const WATER_VERTEX: &str = "
attribute vec3 vertexPosition;
attribute vec4 vertexColor;
attribute vec2 vertexTexCoord;
uniform mat4 mvp;
uniform vec3 camPos;
uniform float time;
uniform vec2 fogRange;
varying vec2 uv;
varying vec3 data;
varying vec4 phase;
void main() {
    uv = vertexTexCoord;
    data = vertexColor.rgb;
    float d = length(vertexPosition.xz - camPos.xz);
    float fog = clamp((d - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0);
    phase = vec4(fract(time * 0.22), fract(time * 0.22 + 0.5), fract(time * 0.03), fog);
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
";

// Flow map water: two copies of one noise texture slide along the flow, half a
// cycle apart, and cross-fade. `data` is depth, then the flow direction.
const WATER_FRAGMENT: &str = "
uniform sampler2D texture0;
uniform vec3 fogColor;
uniform float detail;
varying vec2 uv;
varying vec3 data;
varying vec4 phase;
void main() {
    float depth = data.x;
    vec4 n;
    if (detail < 0.5) {
        n = texture2D(texture0, uv + vec2(phase.z, phase.z));
    } else {
        vec2 flow = (data.yz * 2.0 - 1.0) * 0.6;
        n = mix(texture2D(texture0, uv - flow * phase.x),
                texture2D(texture0, uv - flow * phase.y + vec2(0.37, 0.61)),
                abs(phase.x * 2.0 - 1.0));
    }
    vec3 color = mix(vec3(0.38, 0.74, 0.70), vec3(0.07, 0.29, 0.40), depth);
    color += smoothstep(0.30, 0.75, n.r) * 0.15;
    color += smoothstep(0.78, 0.96, n.g) * 0.12 * step(1.5, detail);
    float foam = step(depth, 0.015 + n.g * 0.06);
    color = mix(color, vec3(0.93, 0.98, 0.96), foam);
    FRAG = vec4(mix(color, fogColor, phase.w), 1.0);
}
";

// A far tree: the card turns to the camera and shows the photograph taken from
// that side. `vertexTexCoord2` is the sideways offset and the tree's turn.
const IMPOSTOR_VERTEX: &str = "
attribute vec3 vertexPosition;
attribute vec4 vertexColor;
attribute vec2 vertexTexCoord;
attribute vec2 vertexTexCoord2;
uniform mat4 mvp;
uniform vec3 camPos;
uniform vec2 fogRange;
varying vec2 uv;
varying vec4 tint;
void main() {
    vec2 away = camPos.xz - vertexPosition.xz;
    float d = max(length(away), 0.001);
    vec2 right = vec2(away.y, -away.x) / d;
    vec3 p = vertexPosition;
    p.xz += right * vertexTexCoord2.x;
    float turn = atan(away.y, away.x) / 6.2831853 + vertexTexCoord2.y;
    float view = floor(fract(turn) * VIEWS + 0.5);
    uv = vec2((mod(view, VIEWS) + vertexTexCoord.x) / VIEWS, vertexTexCoord.y);
    tint = vec4(vertexColor.rgb, clamp((d - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0));
    gl_Position = mvp * vec4(p, 1.0);
}
";

const IMPOSTOR_FRAGMENT: &str = "
uniform sampler2D texture0;
uniform vec3 fogColor;
varying vec2 uv;
varying vec4 tint;
void main() {
    vec4 texel = texture2D(texture0, uv);
    if (texel.a < 0.5) discard;
    FRAG = vec4(mix(texel.rgb * tint.rgb, fogColor, tint.a), 1.0);
}
";

/// Vertex and fragment source for far trees.
pub fn impostor(views: usize) -> (String, String) {
    (
        format!(
            "{}#define VIEWS {views}.0\n{IMPOSTOR_VERTEX}",
            dialect::VERTEX
        ),
        format!("{}{IMPOSTOR_FRAGMENT}", dialect::FRAGMENT),
    )
}

/// Vertex and fragment source for the walking character.
pub fn actor() -> (String, String) {
    (
        format!("{}{ACTOR_VERTEX}", dialect::VERTEX),
        format!("{}{ACTOR_FRAGMENT}", dialect::FRAGMENT),
    )
}

/// Vertex and fragment source for water.
pub fn water() -> (String, String) {
    (
        format!("{}{WATER_VERTEX}", dialect::VERTEX),
        format!("{}{WATER_FRAGMENT}", dialect::FRAGMENT),
    )
}

/// Vertex and fragment source for opaque geometry.
pub fn solid() -> (String, String) {
    (
        format!("{}{VERTEX_BODY}", dialect::VERTEX),
        format!("{}{SOLID_BODY}", dialect::FRAGMENT),
    )
}

/// Vertex and fragment source for alpha-tested cards.
pub fn cutout() -> (String, String) {
    (
        format!("{}#define CUTOUT\n{VERTEX_BODY}", dialect::VERTEX),
        format!("{}{CUTOUT_BODY}", dialect::FRAGMENT),
    )
}
