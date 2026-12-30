// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/render.rs"
// ============================================================================
//! Uploads CPU meshes, keeps them per chunk, streams grass in, culls and draws.

#![allow(unsafe_code)]

use std::time::Instant;

use mid_math::camera::Frustum;
use mid_math::{Mat4, Vec3};
use sola_raylib::ffi;
use sola_raylib::prelude::*;

use crate::config::{CHUNK, CHUNKS, CLUMP_SPACING, FOG_END, FOG_START, GRASS_RANGE, SKY, WIND};
use crate::meshing::{self, MeshData};
use crate::settings::{GrassStyle, Settings};
use crate::shaders;
use crate::world::World;

/// Vertical field of view in degrees.
const FOV: f32 = 65.0;
const NEAR: f32 = 0.2;
const FAR: f32 = 400.0;
const CARD_SIZE: usize = 64;
const IDENTITY: ffi::Matrix = ffi::Matrix {
    m0: 1.0,
    m1: 0.0,
    m2: 0.0,
    m3: 0.0,
    m4: 0.0,
    m5: 1.0,
    m6: 0.0,
    m7: 0.0,
    m8: 0.0,
    m9: 0.0,
    m10: 1.0,
    m11: 0.0,
    m12: 0.0,
    m13: 0.0,
    m14: 0.0,
    m15: 1.0,
};

struct GpuMesh {
    mesh: ffi::Mesh,
    triangles: usize,
}

impl GpuMesh {
    /// Uploads once as static buffers. `None` for an empty mesh.
    fn upload(data: &MeshData) -> Option<Self> {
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
        // SAFETY: the Renderer is dropped before the window closes.
        unsafe { ffi::UnloadMesh(self.mesh) };
    }
}

/// One shader, its material and its uniform locations.
struct Pass {
    shader: Shader,
    material: ffi::Material,
    cam_pos: i32,
    time: i32,
    wind: i32,
    fade: i32,
}

impl Pass {
    fn new(
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        (vs, fs): (String, String),
    ) -> Option<Self> {
        let mut shader = rl
            .load_shader_from_memory(thread, Some(&vs), Some(&fs))
            .ok()?;
        let cam_pos = shader.get_shader_location("camPos");
        // Raylib falls back to its default shader when a compile fails, and
        // that one has no `camPos`.
        if !shader.is_shader_valid() || cam_pos < 0 {
            return None;
        }
        let fog_range = shader.get_shader_location("fogRange");
        let fog_color = shader.get_shader_location("fogColor");
        shader.set_shader_value(fog_range, [FOG_START, FOG_END]);
        shader.set_shader_value(fog_color, SKY.map(|c| f32::from(c) / 255.0));
        let time = shader.get_shader_location("time");
        let wind = shader.get_shader_location("windPower");
        let fade = shader.get_shader_location("fadeRange");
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
        })
    }

    fn begin_frame(&mut self, eye: Vec3, time: f32, wind: f32) {
        self.shader
            .set_shader_value(self.cam_pos, [eye.x, eye.y, eye.z]);
        self.shader.set_shader_value(self.time, time);
        self.shader.set_shader_value(self.wind, wind);
    }

    /// Distance at which anything with a height has shrunk to nothing.
    fn set_fade(&mut self, range: f32) {
        self.shader.set_shader_value(self.fade, range);
    }

    fn draw(&self, mesh: &GpuMesh, drawn: &mut Drawn) {
        // SAFETY: called between BeginMode3D and EndMode3D with live handles.
        unsafe { ffi::DrawMesh(mesh.mesh, self.material, IDENTITY) };
        drawn.calls += 1;
        drawn.triangles += mesh.triangles;
    }
}

struct Chunk {
    terrain: Option<GpuMesh>,
    trees: Option<GpuMesh>,
    grass: Option<GpuMesh>,
    /// Set once grass has been built for the current style, even if empty.
    grass_built: bool,
    min: Vec3,
    max: Vec3,
}

impl Chunk {
    /// Horizontal distance from a point to the nearest edge of the chunk.
    fn distance(&self, p: Vec3) -> f32 {
        let dx = (self.min.x - p.x).max(p.x - self.max.x).max(0.0);
        let dz = (self.min.z - p.z).max(p.z - self.max.z).max(0.0);
        (dx * dx + dz * dz).sqrt()
    }
}

#[derive(Clone, Copy, Default)]
pub struct Drawn {
    pub calls: usize,
    pub triangles: usize,
    pub grass_chunks: usize,
}

pub struct Renderer {
    solid: Pass,
    cutout: Pass,
    chunks: Vec<Chunk>,
    grass_key: (GrassStyle, usize),
    pub last_build_ms: f32,
}

impl Renderer {
    pub fn new(
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        world: &World,
    ) -> Result<Self, &'static str> {
        let solid = Pass::new(rl, thread, shaders::solid()).ok_or("solid shader failed")?;
        let cutout = Pass::new(rl, thread, shaders::cutout()).ok_or("cutout shader failed")?;

        let pixels = meshing::card_texture(CARD_SIZE);
        let image = ffi::Image {
            data: pixels.as_ptr().cast_mut().cast(),
            width: CARD_SIZE as i32,
            height: CARD_SIZE as i32,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        // SAFETY: the image describes `pixels`, which outlives the upload, and
        // a default material always has its map array.
        unsafe {
            let card = ffi::LoadTextureFromImage(image);
            ffi::SetTextureFilter(card, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(card, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            (*cutout.material.maps).texture = card;
        }

        let chunks = (0..CHUNKS * CHUNKS)
            .map(|i| {
                let (cx, cz) = (i % CHUNKS, i / CHUNKS);
                let ground = meshing::terrain(world, cx, cz);
                let (low, high) = ground
                    .positions
                    .chunks(3)
                    .fold((f32::MAX, f32::MIN), |(low, high), p| {
                        (low.min(p[1]), high.max(p[1]))
                    });
                let corner = |x: usize, y: f32, z: usize| {
                    Vec3::new((x * CHUNK) as f32, y, (z * CHUNK) as f32)
                };
                Chunk {
                    terrain: GpuMesh::upload(&ground),
                    trees: GpuMesh::upload(&meshing::trees(world, cx, cz)),
                    grass: None,
                    grass_built: false,
                    min: corner(cx, low - 1.0, cz),
                    // Room for the tallest canopy above the highest ground.
                    max: corner(cx + 1, high + 7.0, cz + 1),
                }
            })
            .collect();

        Ok(Self {
            solid,
            cutout,
            chunks,
            grass_key: (GrassStyle::Off, 0),
            last_build_ms: 0.0,
        })
    }

    /// Builds at most one chunk of grass per frame, nearest first, and frees
    /// what is far behind.
    pub fn stream(&mut self, world: &World, eye: Vec3, settings: &Settings) {
        let key = (settings.grass, settings.density);
        if key != self.grass_key {
            for chunk in &mut self.chunks {
                chunk.grass = None;
                chunk.grass_built = false;
            }
            self.grass_key = key;
        }
        if settings.grass == GrassStyle::Off {
            return;
        }
        let range = GRASS_RANGE[settings.range];
        let mut next: Option<(f32, usize)> = None;
        for (i, chunk) in self.chunks.iter_mut().enumerate() {
            let distance = chunk.distance(eye);
            if distance > range + CHUNK as f32 {
                chunk.grass = None;
                chunk.grass_built = false;
            } else if distance < range && !chunk.grass_built {
                match next {
                    Some((best, _)) if best <= distance => {}
                    _ => next = Some((distance, i)),
                }
            }
        }
        if let Some((_, i)) = next {
            let start = Instant::now();
            let (cx, cz) = (i % CHUNKS, i / CHUNKS);
            let spacing = CLUMP_SPACING[settings.density];
            let data = match settings.grass {
                GrassStyle::Cards => meshing::cards(world, cx, cz, spacing),
                _ => meshing::blades(world, cx, cz, spacing),
            };
            self.chunks[i].grass = GpuMesh::upload(&data);
            self.chunks[i].grass_built = true;
            self.last_build_ms = start.elapsed().as_secs_f32() * 1000.0;
        }
    }

    pub fn draw(
        &mut self,
        d: &mut RaylibDrawHandle<'_>,
        eye: Vec3,
        target: Vec3,
        aspect: f32,
        time: f32,
        settings: &Settings,
    ) -> Drawn {
        let up = Vec3::new(0.0, 1.0, 0.0);
        let view = Mat4::look_at_rh(eye, target, up);
        let projection = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, NEAR, FAR);
        let frustum = Frustum::from_view_proj(projection * view);
        let mut visible: Vec<(f32, usize)> = self
            .chunks
            .iter()
            .enumerate()
            .filter(|(_, c)| frustum.test_aabb(c.min, c.max))
            .map(|(i, c)| (c.distance(eye), i))
            .collect();
        // Front to back, so hidden pixels are rejected before shading.
        visible.sort_by(|a, b| a.0.total_cmp(&b.0));

        let wind = if settings.wind { WIND } else { 0.0 };
        self.solid.begin_frame(eye, time, wind);
        self.cutout.begin_frame(eye, time, wind);

        let camera = Camera3D::perspective(
            Vector3::new(eye.x, eye.y, eye.z),
            Vector3::new(target.x, target.y, target.z),
            Vector3::new(0.0, 1.0, 0.0),
            FOV,
        );
        // SAFETY: plain state changes on the render thread.
        unsafe { ffi::rlSetClipPlanes(f64::from(NEAR), f64::from(FAR)) };
        let _mode = d.begin_mode3D(camera);
        let mut drawn = Drawn::default();

        // Trees sway but never fade out.
        self.solid.set_fade(1.0e6);
        for &(_, i) in &visible {
            let chunk = &self.chunks[i];
            for mesh in [&chunk.trees, &chunk.terrain].into_iter().flatten() {
                self.solid.draw(mesh, &mut drawn);
            }
        }

        let range = GRASS_RANGE[settings.range];
        let pass = match settings.grass {
            GrassStyle::Cards => &mut self.cutout,
            _ => &mut self.solid,
        };
        pass.set_fade(range);
        // SAFETY: blades and cards are single sheets seen from both sides.
        unsafe { ffi::rlDisableBackfaceCulling() };
        for &(distance, i) in &visible {
            if distance < range {
                if let Some(mesh) = &self.chunks[i].grass {
                    pass.draw(mesh, &mut drawn);
                    drawn.grass_chunks += 1;
                }
            }
        }
        // SAFETY: restores the default.
        unsafe { ffi::rlEnableBackfaceCulling() };
        drawn
    }
}
