// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shaders.rs"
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
varying vec4 tint;
void main() {
    vec3 p = vertexPosition;
    float h = vertexTexCoord2.x;
    float d = length(p.xz - camPos.xz);
    float gust = sin(time * 1.7 + vertexTexCoord2.y + p.x * 0.23 + p.z * 0.17);
    p.xz += vec2(0.8, 0.5) * (gust * h * windPower);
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
