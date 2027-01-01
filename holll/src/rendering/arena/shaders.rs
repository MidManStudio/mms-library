// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/shaders.rs"
// ============================================================================

//! GLSL for the arena, written once and headed for OpenGL ES 2.0 on the phone
//! or GL 3.3 on desktop.

#[cfg(target_os = "android")]
const VERTEX_HEAD: &str = "#version 100\n#define IN attribute\n#define OUT varying\n";
#[cfg(target_os = "android")]
const FRAGMENT_HEAD: &str = "#version 100\n#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n#define IN varying\n#define TEX texture2D\n#define FRAG gl_FragColor\n";

#[cfg(not(target_os = "android"))]
const VERTEX_HEAD: &str = "#version 330\n#define IN in\n#define OUT out\n";
#[cfg(not(target_os = "android"))]
const FRAGMENT_HEAD: &str =
    "#version 330\n#define IN in\n#define TEX texture\nout vec4 finalColor;\n#define FRAG finalColor\n";

/// A vertex and fragment shader pair with the platform header added.
pub(super) fn source(vertex: &str, fragment: &str) -> (String, String) {
    (
        format!("{VERTEX_HEAD}{vertex}"),
        format!("{FRAGMENT_HEAD}{fragment}"),
    )
}

pub(super) const SKY_VS: &str = r"
IN vec3 vertexPosition;
uniform mat4 mvp;
void main() {
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
";

/// The black sun, its yellow rays, and the abyss, from the view ray of each pixel.
pub(super) const SKY_FS: &str = r"
uniform vec2 resolution;
uniform vec3 camForward;
uniform vec3 camRight;
uniform vec3 camUp;
uniform vec2 halfExtent;
uniform vec3 sunDir;
uniform float time;

float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }

// Noise around a circle with n cells, so it has no seam.
float around(float u, float n, float seed) {
    float x = u * n;
    float i = floor(x);
    float f = fract(x);
    f = f * f * (3.0 - 2.0 * f);
    return mix(hash(mod(i, n) + seed), hash(mod(i + 1.0, n) + seed), f);
}

void main() {
    vec2 ndc = gl_FragCoord.xy / resolution * 2.0 - 1.0;
    vec3 ray = normalize(camForward + camRight * ndc.x * halfExtent.x + camUp * ndc.y * halfExtent.y);
    float h = ray.y;
    vec3 col = h > 0.0
        ? mix(vec3(0.24, 0.12, 0.11), vec3(0.04, 0.02, 0.085), pow(h, 0.55))
        : mix(vec3(0.16, 0.075, 0.11), vec3(0.008, 0.004, 0.022), pow(-h, 0.4));
    vec3 side = normalize(cross(vec3(0.0, 1.0, 0.0), sunDir));
    vec3 over = cross(sunDir, side);
    float angle = acos(clamp(dot(ray, sunDir), -1.0, 1.0));
    float turn = atan(dot(ray, over), dot(ray, side) + 0.00001) / 6.2831853 + 0.5;
    const float R = 0.235;

    // Yellow rays: two bands of noise drifting against each other.
    float rays = around(fract(turn + time * 0.004), 28.0, 3.0) * around(fract(turn - time * 0.006), 63.0, 9.0);
    rays = smoothstep(0.16, 0.7, rays) * exp(-angle * 1.15) * smoothstep(R, R + 0.12, angle);
    col += vec3(1.0, 0.72, 0.16) * rays * 1.35;
    col += vec3(1.0, 0.64, 0.1) * exp(-max(angle - R, 0.0) * 5.0) * 0.45;

    // Spiky corona around the disk.
    float spikes = around(fract(turn + time * 0.012), 46.0, 1.0) * 0.65
        + around(fract(turn - time * 0.02), 101.0, 5.0) * 0.35;
    float flame = R * (1.05 + 0.5 * spikes * spikes);
    float corona = 1.0 - smoothstep(R, flame, angle);
    col = mix(col, vec3(1.0, 0.8, 0.22), corona * 0.95);
    col += vec3(1.0, 0.95, 0.7) * (1.0 - smoothstep(0.0, 0.016, abs(angle - R - 0.006)));

    // The black disk, with faint swirls like pen strokes.
    float disk = 1.0 - smoothstep(R - 0.004, R + 0.004, angle);
    float swirl = around(fract(turn + angle * 2.4 - time * 0.015), 21.0, 7.0);
    vec3 black = vec3(0.014, 0.007, 0.015)
        + vec3(0.1, 0.04, 0.015) * swirl * swirl * smoothstep(R * 0.4, R, angle);
    col = mix(col, black, disk);

    vec3 cell = floor(ray * 110.0);
    float star = step(0.9975, hash(dot(cell, vec3(1.0, 57.0, 113.0))));
    col += vec3(0.75, 0.7, 0.9) * star * smoothstep(0.55, 1.1, angle) * 0.6;
    FRAG = vec4(col, 1.0);
}
";

pub(super) const WORLD_VS: &str = r"
IN vec3 vertexPosition;
IN vec3 vertexNormal;
IN vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 matNormal;
OUT vec3 vWorld;
OUT vec3 vNormal;
OUT vec4 vColor;
void main() {
    vec4 p = vec4(vertexPosition, 1.0);
    vWorld = (matModel * p).xyz;
    vNormal = (matNormal * vec4(vertexNormal, 0.0)).xyz;
    vColor = vertexColor;
    gl_Position = mvp * p;
}
";

/// Stone lit gold from the sun and violet from below, hazing into the abyss.
/// The vertex alpha picks a material: 204 the board, 153 ice, others plain.
pub(super) const WORLD_FS: &str = r"
IN vec3 vWorld;
IN vec3 vNormal;
IN vec4 vColor;
uniform vec3 eye;
uniform vec3 sunDir;
uniform float time;

void main() {
    vec3 n = normalize(vNormal);
    float sun = max(dot(n, sunDir), 0.0);
    vec3 light = mix(vec3(0.3, 0.18, 0.4), vec3(0.62, 0.55, 0.74), n.y * 0.5 + 0.5)
        + vec3(1.0, 0.72, 0.3) * sun * 1.0;
    vec3 col = vColor.rgb * light;
    float kind = vColor.a;
    if (n.y > 0.5 && kind > 0.7 && kind < 0.9) {
        // The board: dashed lines every three metres, studs where they cross.
        vec2 g = abs(fract(vWorld.xz / 3.0 + 0.5) - 0.5) * 3.0;
        vec2 dash = step(0.45, fract(vWorld.zx * 1.6));
        float line = max((1.0 - smoothstep(0.035, 0.06, g.x)) * dash.x,
                         (1.0 - smoothstep(0.035, 0.06, g.y)) * dash.y);
        float stud = 1.0 - smoothstep(0.17, 0.22, length(g));
        col = mix(col, vec3(0.9, 0.7, 0.34), max(line * 0.75, stud));
    } else if (kind > 0.5 && kind < 0.7) {
        // Ice: a bright rim at glancing angles and slow streaks.
        float glance = pow(1.0 - abs(dot(n, normalize(eye - vWorld))), 3.0);
        float streak = sin(vWorld.x * 2.1 + sin(vWorld.z * 1.3)) * sin(vWorld.z * 1.7 - time * 0.4);
        col = col * 0.85 + vec3(0.1, 0.24, 0.36) * (0.25 + glance)
            + vec3(0.45, 0.65, 0.8) * smoothstep(0.78, 1.0, streak) * 0.3;
    }
    float dist = length(vWorld - eye);
    col = mix(col, vec3(0.19, 0.09, 0.12), 1.0 - exp(-dist * dist / 45000.0));
    col = mix(col, vec3(0.015, 0.008, 0.035), (1.0 - smoothstep(-38.0, -6.0, vWorld.y)) * 0.92);
    FRAG = vec4(col, 1.0);
}
";

pub(super) const HANDS_VS: &str = r"
IN vec3 vertexPosition;
IN vec2 vertexTexCoord;
IN vec3 vertexNormal;
IN vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 matNormal;
OUT vec3 vLocal;
OUT vec3 vWorld;
OUT vec3 vNormal;
OUT vec2 vUv;
OUT float vHand;
void main() {
    vec4 p = vec4(vertexPosition, 1.0);
    vLocal = vertexPosition;
    vWorld = (matModel * p).xyz;
    vNormal = (matNormal * vec4(vertexNormal, 0.0)).xyz;
    vUv = vertexTexCoord;
    vHand = vertexColor.r;
    gl_Position = mvp * p;
}
";

/// Skin lit by the sun and the view; with `magma` up, a cracked molten crust
/// spreads over the hands.
pub(super) const HANDS_FS: &str = r"
IN vec3 vLocal;
IN vec3 vWorld;
IN vec3 vNormal;
IN vec2 vUv;
IN float vHand;
uniform sampler2D texture0;
uniform vec3 eye;
uniform vec3 sunDir;
uniform float magma;
uniform float time;

float hash3(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }

float grain(vec3 p) {
    vec3 i = floor(p);
    vec3 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), f.x);
    float b = mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), f.x);
    float c = mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), f.x);
    float d = mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), f.x);
    return mix(mix(a, b, f.y), mix(c, d, f.y), f.z);
}

void main() {
    vec3 n = normalize(vNormal);
    float sun = max(dot(n, sunDir), 0.0);
    float fill = max(dot(n, normalize(eye - vWorld)), 0.0);
    vec3 col = TEX(texture0, vUv).rgb
        * (vec3(0.46, 0.4, 0.52) + vec3(1.0, 0.78, 0.46) * sun * 0.55 + vec3(0.36) * fill);
    float coat = smoothstep(0.2, 0.65, vHand) * magma;
    if (coat > 0.001) {
        vec3 p = vLocal * 36.0 + vec3(0.0, -time * 1.3, time * 0.7);
        float n1 = grain(p) * 0.65 + grain(p * 2.3) * 0.35;
        float vein = 1.0 - smoothstep(0.02, 0.13, abs(n1 - 0.5));
        vec3 lava = mix(vec3(0.16, 0.04, 0.02), vec3(1.0, 0.4, 0.03), vein);
        lava += vec3(0.9, 0.55, 0.1) * vein * vein * (0.5 + 0.5 * sin(time * 6.0 + n1 * 12.0));
        col = mix(col, lava, coat);
    }
    FRAG = vec4(col, 1.0);
}
";

pub(super) const WATER_VS: &str = r"
IN vec3 vertexPosition;
IN vec3 vertexNormal;
uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 matNormal;
uniform float time;
OUT vec3 vWorld;
OUT vec3 vNormal;
void main() {
    float wobble = 1.0 + 0.035 * sin(vertexPosition.y * 7.0 + time * 3.0)
        + 0.025 * sin(vertexPosition.x * 9.0 - time * 2.3);
    vec4 p = vec4(vertexPosition * wobble, 1.0);
    vWorld = (matModel * p).xyz;
    vNormal = (matNormal * vec4(vertexNormal, 0.0)).xyz;
    gl_Position = mvp * p;
}
";

/// A clear ball of water, bright at its edges, with moving caustics.
pub(super) const WATER_FS: &str = r"
IN vec3 vWorld;
IN vec3 vNormal;
uniform vec3 eye;
uniform float time;
void main() {
    vec3 n = normalize(vNormal);
    float edge = pow(1.0 - abs(dot(n, normalize(eye - vWorld))), 2.0);
    float c = sin(vWorld.x * 3.1 + time * 2.0) + sin(vWorld.y * 3.7 - time * 2.4) + sin(vWorld.z * 2.9 + time * 1.7);
    float caustic = smoothstep(1.6, 2.6, c);
    vec3 col = mix(vec3(0.04, 0.28, 0.6), vec3(0.62, 0.92, 1.0), edge) + vec3(0.3, 0.5, 0.55) * caustic;
    FRAG = vec4(col, 0.3 + 0.45 * edge + 0.2 * caustic);
}
";
