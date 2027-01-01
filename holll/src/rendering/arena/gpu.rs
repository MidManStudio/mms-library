// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/gpu.rs"
// ============================================================================

//! GPU resources for the arena and the few raylib calls with no safe wrapper.

#![allow(unsafe_code)]

use mid_math::f32::Vec3;
use sola_raylib::consts::{MaterialMapIndex, TextureFilter};
use sola_raylib::ffi;
use sola_raylib::prelude::*;

use super::shaders;
use crate::anim::{Rig, Trs, TEXTURE_PNG};
use crate::simulation::arena::Arena;
use crate::ui::geometry::Size;

/// A mesh built from our own arrays, so the hands can be rewritten each frame.
pub(super) struct DynMesh(ffi::Mesh);

/// Copies `data` into memory raylib owns and frees with the mesh.
fn raylib_copy<T: Copy>(data: &[T]) -> *mut T {
    let bytes = std::mem::size_of_val(data);
    // SAFETY: MemAlloc returns a block of `bytes` zeroed bytes, aligned for any
    // primitive, and the copy stays inside it.
    unsafe {
        let out = ffi::MemAlloc(bytes as u32).cast::<T>();
        std::ptr::copy_nonoverlapping(data.as_ptr(), out, data.len());
        out
    }
}

impl DynMesh {
    pub(super) fn new(
        positions: &[[f32; 3]],
        normals: &[[f32; 3]],
        uvs: &[[f32; 2]],
        colors: &[[u8; 4]],
        indices: &[u16],
        dynamic: bool,
    ) -> DynMesh {
        // SAFETY: every pointer set below holds `vertexCount` elements (or
        // `triangleCount * 3` indices), as UploadMesh reads.
        unsafe {
            let mut mesh: ffi::Mesh = std::mem::zeroed();
            mesh.vertexCount = positions.len() as i32;
            mesh.triangleCount = (indices.len() / 3) as i32;
            mesh.vertices = raylib_copy(positions).cast();
            mesh.normals = raylib_copy(normals).cast();
            mesh.texcoords = raylib_copy(uvs).cast();
            mesh.colors = raylib_copy(colors).cast();
            mesh.indices = raylib_copy(indices);
            ffi::UploadMesh(&mut mesh, dynamic);
            DynMesh(mesh)
        }
    }

    /// Sends new positions and normals, one per vertex.
    pub(super) fn update(&mut self, positions: &[[f32; 3]], normals: &[[f32; 3]]) {
        if positions.len() != self.0.vertexCount as usize || normals.len() != positions.len() {
            return;
        }
        let bytes = std::mem::size_of_val(positions) as i32;
        // SAFETY: the lengths match the buffers uploaded with the mesh.
        // Buffer 0 holds positions and buffer 2 normals.
        unsafe {
            ffi::UpdateMeshBuffer(self.0, 0, positions.as_ptr().cast(), bytes, 0);
            ffi::UpdateMeshBuffer(self.0, 2, normals.as_ptr().cast(), bytes, 0);
        }
    }
}

impl AsRef<ffi::Mesh> for DynMesh {
    fn as_ref(&self) -> &ffi::Mesh {
        &self.0
    }
}

impl Drop for DynMesh {
    fn drop(&mut self) {
        // SAFETY: the mesh was uploaded by us and is not used after this.
        unsafe { ffi::UnloadMesh(self.0) }
    }
}

/// Draws a mesh with a model matrix; must be inside 3D mode.
pub(super) fn draw_mesh(
    _inside_3d: &mut impl RaylibDraw3D,
    mesh: &impl AsRef<ffi::Mesh>,
    material: &WeakMaterial,
    transform: ffi::Matrix,
) {
    // SAFETY: the mesh and material outlive the call, which only reads them.
    unsafe { ffi::DrawMesh(*mesh.as_ref(), *material.as_ref(), transform) }
}

/// Clears depth but not color, so what is drawn next is never cut by walls.
pub(super) fn clear_depth(_inside_3d: &mut impl RaylibDraw3D) {
    // SAFETY: flushes queued geometry, then clears with color writes masked off.
    unsafe {
        ffi::rlDrawRenderBatchActive();
        ffi::rlColorMask(false, false, false, false);
        ffi::rlClearScreenBuffers();
        ffi::rlColorMask(true, true, true, true);
    }
}

/// A column major raylib matrix from the images of the axes and the origin.
pub(super) fn matrix(x: Vec3, y: Vec3, z: Vec3, at: Vec3) -> ffi::Matrix {
    ffi::Matrix {
        m0: x.x,
        m1: x.y,
        m2: x.z,
        m3: 0.0,
        m4: y.x,
        m5: y.y,
        m6: y.z,
        m7: 0.0,
        m8: z.x,
        m9: z.y,
        m10: z.z,
        m11: 0.0,
        m12: at.x,
        m13: at.y,
        m14: at.z,
        m15: 1.0,
    }
}

pub(super) fn rigid(t: Trs) -> ffi::Matrix {
    matrix(
        t.r.rotate(Vec3::X),
        t.r.rotate(Vec3::Y),
        t.r.rotate(Vec3::Z),
        t.t,
    )
}

/// A shader that loaded, with named uniforms.
pub(super) struct Lit {
    pub shader: Shader,
}

impl Lit {
    fn load(rl: &mut RaylibHandle, thread: &RaylibThread, vs: &str, fs: &str) -> Option<Lit> {
        let (vs, fs) = shaders::source(vs, fs);
        rl.load_shader_from_memory(thread, Some(&vs), Some(&fs))
            .ok()
            .filter(Shader::is_shader_valid)
            .map(|shader| Lit { shader })
    }

    pub(super) fn set<V: sola_raylib::core::shaders::ShaderV>(&mut self, name: &str, value: V) {
        let at = self.shader.get_shader_location(name);
        if at >= 0 {
            self.shader.set_shader_value(at, value);
        }
    }
}

/// A flat annulus `thick` deep, or a disc when `inner` is zero.
fn annulus(inner: f32, outer: f32, thick: f32, color: [u8; 4]) -> DynMesh {
    const SEGMENTS: u16 = 64;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    // Top, bottom, outer wall, inner wall: each a strip between two circles.
    let strips = [
        ((outer, 0.0), (inner, 0.0), Some(1.0)),
        ((inner, -thick), (outer, -thick), Some(-1.0)),
        ((outer, -thick), (outer, 0.0), None),
        ((inner, 0.0), (inner, -thick), None),
    ];
    for (n, ((r0, y0), (r1, y1), flat)) in strips.into_iter().enumerate() {
        let base = positions.len() as u16;
        for s in 0..=SEGMENTS {
            let a = f32::from(s) / f32::from(SEGMENTS) * std::f32::consts::TAU;
            let (sin, cos) = a.sin_cos();
            let normal = match flat {
                Some(y) => [0.0, y, 0.0],
                None if n == 2 => [cos, 0.0, sin],
                None => [-cos, 0.0, -sin],
            };
            positions.push([cos * r0, y0, sin * r0]);
            positions.push([cos * r1, y1, sin * r1]);
            normals.extend([normal, normal]);
        }
        for s in 0..SEGMENTS {
            let a = base + s * 2;
            indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
    }
    let uvs = vec![[0.0, 0.0]; positions.len()];
    let colors = vec![color; positions.len()];
    DynMesh::new(&positions, &normals, &uvs, &colors, &indices, false)
}

/// Everything the arena draws with, loaded once.
pub struct ArenaGfx {
    pub(super) sky: Option<Lit>,
    pub(super) world: Option<Lit>,
    pub(super) hands: Option<Lit>,
    pub(super) water: Option<Lit>,
    pub(super) arms: DynMesh,
    pub(super) arms_material: WeakMaterial,
    pub(super) ring: DynMesh,
    pub(super) disc: DynMesh,
    pub(super) stone_material: WeakMaterial,
    pub(super) sphere: Mesh,
    pub(super) water_material: WeakMaterial,
    /// Where the 3D scene is drawn on tall screens, before being stretched up.
    pub(super) scene: Option<RenderTexture2D>,
    // Kept alive for the material that samples it.
    _skin: Option<Texture2D>,
}

/// The 3D scene renders no taller than this. A phone GPU cannot shade the sky
/// at 1080p as fast as it needs to.
const SCENE_HEIGHT: i32 = 720;

impl ArenaGfx {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> ArenaGfx {
        let sky = Lit::load(rl, thread, shaders::SKY_VS, shaders::SKY_FS);
        let world = Lit::load(rl, thread, shaders::WORLD_VS, shaders::WORLD_FS);
        let hands = Lit::load(rl, thread, shaders::HANDS_VS, shaders::HANDS_FS);
        let water = Lit::load(rl, thread, shaders::WATER_VS, shaders::WATER_FS);

        let rig = Rig::bundled();
        let count = rig.vertices.len();
        let positions: Vec<[f32; 3]> = rig
            .vertices
            .iter()
            .map(|v| [v.position.x, v.position.y, v.position.z])
            .collect();
        let normals: Vec<[f32; 3]> = rig
            .vertices
            .iter()
            .map(|v| [v.normal.x, v.normal.y, v.normal.z])
            .collect();
        let uvs: Vec<[f32; 2]> = rig.vertices.iter().map(|v| v.uv).collect();
        let colors: Vec<[u8; 4]> = rig.vertices.iter().map(|v| [v.hand, 0, 0, 255]).collect();
        debug_assert_eq!(positions.len(), count);
        let arms = DynMesh::new(&positions, &normals, &uvs, &colors, &rig.indices, true);

        let skin = Image::load_image_from_mem(".png", TEXTURE_PNG)
            .ok()
            .and_then(|image| rl.load_texture_from_image(thread, &image).ok());
        // Nearest filtering keeps the low resolution skin crisp.
        if let Some(skin) = &skin {
            skin.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
        }

        // Materials are never unloaded: they share the shaders and textures
        // above, which free themselves, and live as long as the app.
        let mut arms_material = rl.load_material_default(thread);
        let mut stone_material = rl.load_material_default(thread);
        let mut water_material = rl.load_material_default(thread);
        if let Some(lit) = &hands {
            arms_material.shader = *lit.shader.as_ref();
        }
        if let Some(lit) = &world {
            stone_material.shader = *lit.shader.as_ref();
        }
        if let Some(lit) = &water {
            water_material.shader = *lit.shader.as_ref();
        }
        if let Some(skin) = &skin {
            arms_material.maps_mut()[MaterialMapIndex::MATERIAL_MAP_ALBEDO as usize].texture =
                *skin.as_ref();
        }

        let arena = Arena::generate(0);
        let ring = arena
            .rings
            .first()
            .map_or((6.0, 12.0, 0.7), |r| (r.inner, r.outer, r.thick));
        ArenaGfx {
            sky,
            world,
            hands,
            water,
            arms,
            arms_material,
            ring: annulus(ring.0, ring.1, ring.2, [72, 118, 172, 153]),
            disc: annulus(0.0, 1.0, 0.02, [84, 138, 196, 153]),
            stone_material,
            sphere: Mesh::gen_mesh_sphere(thread, 1.0, 20, 28),
            water_material,
            scene: None,
            _skin: skin,
        }
    }

    /// Matches the offscreen scene to the screen; none is needed at 720p or less.
    pub fn prepare(&mut self, rl: &mut RaylibHandle, thread: &RaylibThread) {
        let (width, height) = (rl.get_screen_width(), rl.get_screen_height());
        if height <= SCENE_HEIGHT {
            self.scene = None;
            return;
        }
        let wanted = (width * SCENE_HEIGHT + height / 2) / height;
        let fits =
            |t: &RenderTexture2D| t.texture.width == wanted && t.texture.height == SCENE_HEIGHT;
        if !self.scene.as_ref().is_some_and(fits) {
            self.scene = rl
                .load_render_texture(thread, wanted as u32, SCENE_HEIGHT as u32)
                .ok();
            if let Some(scene) = &self.scene {
                // SAFETY: sets the filter of a texture that lives as long as `scene`.
                unsafe {
                    ffi::SetTextureFilter(
                        scene.texture,
                        TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
                    );
                }
            }
        }
    }
}

/// Stretches the offscreen scene over the screen. Blending is off, because the
/// see-through draws leave partial alpha in the texture.
pub(super) fn blit(d: &mut RaylibDrawHandle<'_>, scene: &RenderTexture2D, screen: Size) {
    let (w, h) = (scene.texture.width as f32, scene.texture.height as f32);
    // SAFETY: flushes the batch around a change of blend state.
    unsafe {
        ffi::rlDrawRenderBatchActive();
        ffi::rlDisableColorBlend();
        ffi::DrawTexturePro(
            scene.texture,
            ffi::Rectangle {
                x: 0.0,
                y: 0.0,
                width: w,
                height: -h,
            },
            ffi::Rectangle {
                x: 0.0,
                y: 0.0,
                width: screen.width,
                height: screen.height,
            },
            ffi::Vector2 { x: 0.0, y: 0.0 },
            0.0,
            ffi::Color {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
        );
        ffi::rlDrawRenderBatchActive();
        ffi::rlEnableColorBlend();
    }
    let _ = d;
}
