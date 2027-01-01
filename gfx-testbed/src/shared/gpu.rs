// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/gpu.rs"
// ============================================================================
//! Everything that touches the GPU: mesh upload, shader passes and textures.
//! Scenes hand over plain `MeshData` and never see raylib.

#![allow(unsafe_code)]

use mid_math::Vec3;
use sola_raylib::ffi;
use sola_raylib::prelude::*;

use crate::shared::config::{FOG_END, FOG_START, SKY};
use crate::shared::impostor::{self, Atlas, VIEWS};
use crate::shared::meshing::{self, MeshData};
use crate::shared::{shaders, water};

pub const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// Column-major array to raylib's matrix, whose `m12..m14` are the translation.
fn matrix(c: &[f32; 16]) -> ffi::Matrix {
    ffi::Matrix {
        m0: c[0],
        m1: c[1],
        m2: c[2],
        m3: c[3],
        m4: c[4],
        m5: c[5],
        m6: c[6],
        m7: c[7],
        m8: c[8],
        m9: c[9],
        m10: c[10],
        m11: c[11],
        m12: c[12],
        m13: c[13],
        m14: c[14],
        m15: c[15],
    }
}

#[derive(Clone, Copy, Default)]
pub struct Drawn {
    pub calls: usize,
    pub triangles: usize,
    pub grass_chunks: usize,
}

/// What the camera and the walker look like this frame.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub aspect: f32,
    pub time: f32,
    pub wind: f32,
    /// Feet of the walker, then the radius grass parts within.
    pub pusher: [f32; 4],
}

pub struct GpuMesh {
    mesh: ffi::Mesh,
    triangles: usize,
}

impl GpuMesh {
    /// Uploads once as static buffers. `None` for an empty mesh.
    pub fn upload(data: &MeshData) -> Option<Self> {
        if data.vertices() == 0 {
            return None;
        }
        // SAFETY: an all-zero Mesh is raylib's empty mesh.
        let mut mesh: ffi::Mesh = unsafe { std::mem::zeroed() };
        mesh.vertexCount = data.vertices() as i32;
        mesh.triangleCount = data.triangles() as i32;
        // UploadMesh only reads these, so they may point into `data` for the call.
        mesh.vertices = data.positions.as_ptr().cast_mut();
        mesh.colors = data.colors.as_ptr().cast_mut();
        mesh.texcoords2 = data.wind.as_ptr().cast_mut();
        if !data.uv.is_empty() {
            mesh.texcoords = data.uv.as_ptr().cast_mut();
        }
        if !data.indices.is_empty() {
            let bytes = std::mem::size_of_val(data.indices.as_slice());
            // SAFETY: DrawMesh tests this pointer and UnloadMesh frees it, so
            // raylib gets its own copy of exactly `bytes` bytes.
            unsafe {
                mesh.indices = ffi::MemAlloc(bytes as u32).cast();
                std::ptr::copy_nonoverlapping(
                    data.indices.as_ptr(),
                    mesh.indices,
                    data.indices.len(),
                );
            }
        }
        // SAFETY: the counts above match the array lengths.
        unsafe { ffi::UploadMesh(&mut mesh, false) };
        mesh.vertices = std::ptr::null_mut();
        mesh.colors = std::ptr::null_mut();
        mesh.texcoords = std::ptr::null_mut();
        mesh.texcoords2 = std::ptr::null_mut();
        Some(Self {
            mesh,
            triangles: data.triangles(),
        })
    }
}

impl Drop for GpuMesh {
    fn drop(&mut self) {
        // SAFETY: every owner is dropped before the window closes.
        unsafe { ffi::UnloadMesh(self.mesh) };
    }
}

/// One shader, its material and its uniform locations. A location of -1 is
/// ignored by GL, so every pass can set every uniform.
pub struct Pass {
    shader: Shader,
    material: ffi::Material,
    cam_pos: i32,
    time: i32,
    wind: i32,
    fade: i32,
    pusher: i32,
    detail: i32,
}

impl Pass {
    /// `required` names a uniform only this shader has: raylib falls back to
    /// its default shader when a compile fails, and that one lacks it.
    fn new(
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        (vs, fs): (String, String),
        required: &str,
    ) -> Option<Self> {
        let mut shader = rl
            .load_shader_from_memory(thread, Some(&vs), Some(&fs))
            .ok()?;
        if !shader.is_shader_valid() || shader.get_shader_location(required) < 0 {
            return None;
        }
        let fog_range = shader.get_shader_location("fogRange");
        let fog_color = shader.get_shader_location("fogColor");
        let lift = shader.get_shader_location("lift");
        shader.set_shader_value(fog_range, [FOG_START, FOG_END]);
        shader.set_shader_value(fog_color, SKY.map(|c| f32::from(c) / 255.0));
        shader.set_shader_value(lift, 1.0f32);
        let cam_pos = shader.get_shader_location("camPos");
        let time = shader.get_shader_location("time");
        let wind = shader.get_shader_location("windPower");
        let fade = shader.get_shader_location("fadeRange");
        let pusher = shader.get_shader_location("pusher");
        let detail = shader.get_shader_location("detail");
        // SAFETY: the material borrows the shader, which lives as long as it.
        let mut material = unsafe { ffi::LoadMaterialDefault() };
        material.shader = *shader.as_ref();
        Some(Self {
            shader,
            material,
            cam_pos,
            time,
            wind,
            fade,
            pusher,
            detail,
        })
    }

    fn texture(&mut self, pixels: &[u8], width: usize, height: usize, wrap: ffi::TextureWrap) {
        let image = ffi::Image {
            data: pixels.as_ptr().cast_mut().cast(),
            width: width as i32,
            height: height as i32,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        // SAFETY: the image describes `pixels`, which outlives the upload, and
        // a default material always has its map array.
        unsafe {
            let texture = ffi::LoadTextureFromImage(image);
            ffi::SetTextureFilter(texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(texture, wrap as i32);
            (*self.material.maps).texture = texture;
        }
    }

    fn begin_frame(&mut self, view: &View) {
        self.shader
            .set_shader_value(self.cam_pos, [view.eye.x, view.eye.y, view.eye.z]);
        self.shader.set_shader_value(self.time, view.time);
        self.shader.set_shader_value(self.wind, view.wind);
        self.shader.set_shader_value(self.pusher, view.pusher);
    }

    /// Distance at which anything with a height has sunk out of sight.
    pub fn set_fade(&mut self, range: f32) {
        self.shader.set_shader_value(self.fade, range);
    }

    /// Brightens the walker shader.
    fn set_lift(&mut self, lift: f32) {
        let at = self.shader.get_shader_location("lift");
        self.shader.set_shader_value(at, lift);
    }

    /// 0 is the cheapest water, 2 the most detailed.
    pub fn set_detail(&mut self, detail: f32) {
        self.shader.set_shader_value(self.detail, detail);
    }

    pub fn draw(&self, mesh: &GpuMesh, transform: &[f32; 16], drawn: &mut Drawn) {
        // SAFETY: called between BeginMode3D and EndMode3D with live handles.
        unsafe { ffi::DrawMesh(mesh.mesh, self.material, matrix(transform)) };
        drawn.calls += 1;
        drawn.triangles += mesh.triangles;
    }
}

/// The passes every scene draws with.
pub struct Kit {
    pub solid: Pass,
    pub cutout: Pass,
    pub actor: Pass,
    pub water: Pass,
    pub far_tree: Pass,
    /// The photographs `far_tree` draws.
    pub atlas: Atlas,
}

impl Kit {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<Self, &'static str> {
        let solid =
            Pass::new(rl, thread, shaders::solid(), "camPos").ok_or("solid shader failed")?;
        let mut cutout =
            Pass::new(rl, thread, shaders::cutout(), "camPos").ok_or("cutout shader failed")?;
        let actor = Pass::new(rl, thread, shaders::actor(), "lift").ok_or("actor shader failed")?;
        let mut actor = actor;
        // The walker's lit sides face the sun, not the camera behind.
        actor.set_lift(1.35);
        let mut water =
            Pass::new(rl, thread, shaders::water(), "detail").ok_or("water shader failed")?;
        cutout.texture(
            &meshing::card_texture(64),
            64,
            64,
            ffi::TextureWrap::TEXTURE_WRAP_CLAMP,
        );
        water.texture(
            &water::noise_texture(128),
            128,
            128,
            ffi::TextureWrap::TEXTURE_WRAP_REPEAT,
        );
        let mut far_tree = Pass::new(rl, thread, shaders::impostor(VIEWS), "camPos")
            .ok_or("far tree shader failed")?;
        let atlas = Atlas::bake(&impostor::specimen());
        far_tree.texture(
            &atlas.pixels,
            Atlas::WIDTH,
            Atlas::HEIGHT,
            ffi::TextureWrap::TEXTURE_WRAP_CLAMP,
        );
        Ok(Self {
            solid,
            cutout,
            actor,
            water,
            far_tree,
            atlas,
        })
    }

    pub fn begin_frame(&mut self, view: &View) {
        for pass in [
            &mut self.solid,
            &mut self.cutout,
            &mut self.water,
            &mut self.far_tree,
        ] {
            pass.begin_frame(view);
        }
    }
}
