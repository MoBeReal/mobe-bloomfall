//! Loads the 3D models made by `tools/bake.js`: a tree of parts, how each surface looks, and the shapes themselves.
use glam::{EulerRot, Mat4, Quat, Vec3};
use serde::Deserialize;
use std::io::Read;

fn one() -> f32 { 1. }

#[derive(Deserialize, Clone, Default, Debug)]
pub struct Anim {
    pub k: String,
    #[serde(default)] pub i: usize,
    #[serde(default)] pub a: f32,
    #[serde(default)] pub s: f32,
    #[serde(default)] pub v: f32,
    #[serde(default)] pub x: f32,
    #[serde(default)] pub y: f32,
    #[serde(default)] pub z: f32,
    #[serde(default)] pub d: f32,
    #[serde(default)] pub n: usize,
    #[serde(default)] pub o: f32,
    #[serde(default)] pub st: f32,
    #[serde(default)] pub idle: f32,
    #[serde(default)] pub seed: f32,
    #[serde(default)] pub neck: f32,
    #[serde(default)] pub bird: bool,
    #[serde(default)] pub group: bool,
    #[serde(default)] pub flap: Option<[f32; 3]>,
    #[serde(default)] pub b: Vec<f32>,
    #[serde(default)] pub eve: Option<String>,
    #[serde(default, rename = "X")] pub wide: f32,
    #[serde(default, rename = "E")] pub edge: f32,
    #[serde(default, rename = "wide")] pub span: f32,
    #[serde(default, rename = "L")] pub list: Vec<Vec<f32>>,
    #[serde(default)] pub off: Vec<Vec<f32>>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Node {
    p: i32,
    pub pos: Vec3,
    pub rot: Vec3,
    pub scale: Vec3,
    #[serde(default)] yxz: bool,
    #[serde(default)] pub name: String,
    #[serde(default)] hidden: bool,
    #[serde(default)] pub anims: Vec<Anim>,
    pub mesh: Option<usize>,
    #[serde(default)] pub mat: usize,
    #[serde(default)] pub cast: bool,
    #[serde(default)] pub recv: bool,
    #[serde(default)] pub layer: u8,
    #[serde(default)] pub order: i32,
    inst: Option<(usize, usize)>,
    #[serde(default)] pub tints: Vec<Vec3>,
    #[serde(skip)] pub shown: bool,
    #[serde(skip)] pub kids: Vec<usize>,
    /// For something drawn many times: where each copy stands.
    #[serde(skip)] pub copies: Option<Vec<Mat4>>,
}
impl Node {
    pub fn local(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, Quat::from_euler(if self.yxz { EulerRot::YXZ } else { EulerRot::XYZ }, if self.yxz { self.rot.y } else { self.rot.x }, if self.yxz { self.rot.x } else { self.rot.y }, self.rot.z), self.pos)
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Shade { Standard, Lambert, Basic }

#[derive(Deserialize, Clone, Debug)]
pub struct Mat {
    pub kind: Shade,
    pub color: Vec3,
    #[serde(default)] pub vc: bool,
    #[serde(default = "one")] pub rough: f32,
    #[serde(default)] pub metal: f32,
    #[serde(default)] pub emissive: Vec3,
    #[serde(default)] pub glow: f32,
    #[serde(default = "one")] pub opacity: f32,
    #[serde(default)] pub clear: bool,
    #[serde(default)] pub add: bool,
    #[serde(default)] pub nozw: bool,
    #[serde(default)] pub both: bool,
    #[serde(default)] pub nofog: bool,
    #[serde(default)] pub flat: bool,
    #[serde(default)] pub leaf: bool,
    #[serde(default)] pub edge: f32,
    #[serde(default)] pub sway: f32,
    #[serde(default)] pub skin: String,
    #[serde(default)] pub paint: String,
    #[serde(default)] pub tex: String,
    pub sky: Option<[Vec3; 3]>,
    pub aurora: Option<(f32, f32)>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Mesh { v: usize, n: usize, i: usize, m: usize, pub at: Vec3, pub r: f32, #[serde(skip)] pub first: u32, #[serde(skip)] pub count: u32, #[serde(skip)] pub base: i32 }

#[derive(Deserialize, Clone, Debug)]
pub struct Look { pub fog: Vec3, pub hemi: [Vec3; 2], pub key: Vec3, pub rim: Vec3 }

#[derive(Deserialize)]
struct Head { look: Option<Look>, nodes: Vec<Node>, mats: Vec<Mat>, meshes: Vec<Mesh> }

pub struct Pack { pub look: Option<Look>, pub nodes: Vec<Node>, pub mats: Vec<Mat>, pub meshes: Vec<Mesh>, pub vertices: Vec<u8>, pub indices: Vec<u32> }

pub const STRIDE: usize = 20;

impl Pack {
    pub fn load(file: &[u8]) -> Pack {
        let mut all = Vec::new();
        flate2::read::DeflateDecoder::new(file).read_to_end(&mut all).expect("a model file is damaged");
        let long = u32::from_le_bytes(all[..4].try_into().unwrap()) as usize;
        let mut head: Head = serde_json::from_slice(&all[4..4 + long]).expect("a model file is damaged");
        let data = &all[4 + long.next_multiple_of(4)..];
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for m in &mut head.meshes {
            m.base = (vertices.len() / STRIDE) as i32; m.first = indices.len() as u32; m.count = m.m as u32;
            vertices.extend_from_slice(&data[m.v..m.v + m.n * STRIDE]);
            indices.extend(data[m.i..m.i + m.m * 4].chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())));
        }
        for i in 0..head.nodes.len() {
            let n = &mut head.nodes[i];
            n.shown = !n.hidden;
            if let Some((at, count)) = n.inst {
                let f: Vec<f32> = data[at..at + count * 48].chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
                n.copies = Some(f.chunks_exact(12).map(|m| Mat4::from_cols_array(&[m[0], m[4], m[8], 0., m[1], m[5], m[9], 0., m[2], m[6], m[10], 0., m[3], m[7], m[11], 1.])).collect());
            }
            let p = n.p;
            if p >= 0 { head.nodes[p as usize].kids.push(i); }
        }
        Pack { look: head.look, nodes: head.nodes, mats: head.mats, meshes: head.meshes, vertices, indices }
    }

    pub fn find(&self, name: &str) -> usize { self.nodes.iter().position(|n| n.name == name).unwrap_or_else(|| panic!("no model called {name}")) }
    /// Every part below `root` with this name.
    pub fn parts(&self, root: usize, name: &str) -> Vec<usize> {
        let (mut out, mut look) = (vec![], vec![root]);
        while let Some(i) = look.pop() { if i != root && self.nodes[i].name == name { out.push(i); } look.extend(self.nodes[i].kids.iter().rev()); }
        out
    }
    pub fn part(&self, root: usize, name: &str) -> usize { self.parts(root, name)[0] }
}
impl Mesh { pub fn plain(first: u32, count: u32, base: i32) -> Mesh { Mesh { v: 0, n: 0, i: 0, m: 0, at: Vec3::ZERO, r: 1000., first, count, base } } }
