// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/asset.rs"
// ============================================================================

//! The baked arms rig and mesh, read once from the bytes built into the game.

use std::sync::OnceLock;

use mid_math::f32::{Quat, Vec3};

const BYTES: &[u8] = include_bytes!("../../assets/arms.bin");
/// The arms skin, as PNG bytes.
pub const TEXTURE_PNG: &[u8] = include_bytes!("../../assets/arms.png");
const TRANSLATION_SCALE: f32 = 8000.0;

/// A rigid transform: rotate, then move.
#[derive(Clone, Copy, Debug)]
pub struct Trs {
    pub t: Vec3,
    pub r: Quat,
}

impl Trs {
    pub const IDENTITY: Trs = Trs {
        t: Vec3::ZERO,
        r: Quat::IDENTITY,
    };

    /// `child` expressed in the space `self` is in.
    pub fn then(self, child: Trs) -> Trs {
        Trs {
            t: self.t + self.r.rotate(child.t),
            r: self.r * child.r,
        }
    }

    pub fn apply(self, point: Vec3) -> Vec3 {
        self.t + self.r.rotate(point)
    }

    pub fn inverse(self) -> Trs {
        let r = self.r.conjugate();
        Trs {
            t: -r.rotate(self.t),
            r,
        }
    }
}

#[derive(Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub rest: Trs,
    pub inverse_bind: Trs,
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
    pub joints: [u8; 4],
    pub weights: [f32; 4],
    /// How much of the vertex belongs to a hand, for the magma coating.
    pub hand: u8,
}

#[derive(Debug)]
pub struct Clip {
    pub name: String,
    pub frames: usize,
    pub fps: f32,
    pub looping: bool,
    /// Local transforms, `frames` rows of one per joint.
    pub keys: Vec<Trs>,
}

impl Clip {
    /// Seconds one pass lasts; a loop wraps back to frame 0 after it.
    pub fn duration(&self) -> f32 {
        let steps = if self.looping {
            self.frames
        } else {
            self.frames.saturating_sub(1)
        };
        steps as f32 / self.fps
    }
}

#[derive(Debug)]
pub struct Rig {
    /// Where the camera sat when the arms were posed, in rig space.
    pub eye: Vec3,
    pub joints: Vec<Joint>,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub clips: Vec<Clip>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        if count > self.0.len() {
            return None;
        }
        let (head, rest) = self.0.split_at(count);
        self.0 = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }

    fn i16(&mut self) -> Option<i16> {
        Some(i16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn vec3(&mut self) -> Option<Vec3> {
        Some(Vec3::new(self.f32()?, self.f32()?, self.f32()?))
    }

    fn trs(&mut self) -> Option<Trs> {
        let t = self.vec3()?;
        let r = Quat::from_xyzw(self.f32()?, self.f32()?, self.f32()?, self.f32()?);
        Some(Trs { t, r })
    }

    fn name(&mut self) -> Option<String> {
        let len = self.u8()? as usize;
        Some(String::from_utf8_lossy(self.take(len)?).into_owned())
    }
}

impl Rig {
    /// Reads the layout `tools/bake_arms.py` writes.
    pub fn parse(bytes: &[u8]) -> Option<Rig> {
        let mut r = Reader(bytes);
        if r.take(4)? != b"HARM" || r.u16()? != 1 {
            return None;
        }
        let eye = r.vec3()?;
        let (joint_count, vertex_count) = (r.u16()? as usize, r.u16()? as usize);
        let (index_count, clip_count) = (r.u32()? as usize, r.u16()? as usize);
        let mut joints = Vec::with_capacity(joint_count);
        for i in 0..joint_count {
            let name = r.name()?;
            let parent = usize::try_from(r.i16()?).ok();
            // Parents come first, so one forward pass can place every joint.
            if parent.is_some_and(|p| p >= i) {
                return None;
            }
            let rest = r.trs()?;
            let inverse_bind = r.trs()?;
            joints.push(Joint {
                name,
                parent,
                rest,
                inverse_bind,
            });
        }
        let mut vertices = Vec::with_capacity(vertex_count);
        for _ in 0..vertex_count {
            let (position, normal) = (r.vec3()?, r.vec3()?);
            let uv = [r.f32()?, r.f32()?];
            let mut ids = [0u8; 4];
            for id in &mut ids {
                *id = r.u8()?;
                if *id as usize >= joint_count {
                    return None;
                }
            }
            let weights = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
            vertices.push(Vertex {
                position,
                normal,
                uv,
                joints: ids,
                weights,
                hand: r.u8()?,
            });
        }
        let mut indices = Vec::with_capacity(index_count);
        for _ in 0..index_count {
            let index = r.u16()?;
            if index as usize >= vertex_count {
                return None;
            }
            indices.push(index);
        }
        let mut clips = Vec::with_capacity(clip_count);
        for _ in 0..clip_count {
            let name = r.name()?;
            let frames = r.u16()? as usize;
            let fps = r.f32()?;
            let looping = r.u8()? != 0;
            let mut keys = Vec::with_capacity(frames * joint_count);
            for _ in 0..frames * joint_count {
                let t = Vec3::new(r.i16()?.into(), r.i16()?.into(), r.i16()?.into())
                    * (1.0 / TRANSLATION_SCALE);
                let q = [r.i16()?, r.i16()?, r.i16()?, r.i16()?].map(|v| f32::from(v) / 32767.0);
                keys.push(Trs {
                    t,
                    r: Quat::from_xyzw(q[0], q[1], q[2], q[3]).normalize(),
                });
            }
            clips.push(Clip {
                name,
                frames: frames.max(1),
                fps,
                looping,
                keys,
            });
        }
        Some(Rig {
            eye,
            joints,
            vertices,
            indices,
            clips,
        })
    }

    /// The rig built into the game.
    ///
    /// # Panics
    ///
    /// If the bundled asset is damaged, which the tests would catch first.
    pub fn bundled() -> &'static Rig {
        static RIG: OnceLock<Rig> = OnceLock::new();
        RIG.get_or_init(|| Rig::parse(BYTES).expect("bundled arms asset is readable"))
    }

    pub fn joint(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|joint| joint.name == name)
    }

    pub fn clip(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|clip| clip.name == name)
    }
}
