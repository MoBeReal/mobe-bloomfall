//! Draws a list of 3D things: shadows first, then the scenery softly out of focus, then everything near the play field sharp.
use crate::pack::{Mat, Pack, STRIDE};
use crate::studio;
use crate::surface::Surface;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use std::collections::HashMap;
use wgpu::*;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Paint { pub color: [f32; 4], pub glow: [f32; 4], pub more: [f32; 4], pub extra: [f32; 4] }
impl Paint {
    pub fn of(m: &Mat) -> Paint {
        let mut p = Paint { color: m.color.extend(m.opacity).into(), glow: (m.emissive * m.glow).extend(m.rough).into(), more: [m.metal, m.edge, m.sway, 0.], extra: [0.; 4] };
        if let Some([top, low, stop]) = m.sky {
            let s = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 };
            p.glow = [s(top.x), s(top.y), s(top.z), 1.];
            p.extra = [s(low.x), s(low.y), s(low.z), stop.x];
        }
        if let Some((d, i)) = m.aurora { p.extra = [d, i, 0., 0.]; }
        p
    }
    pub fn plain(c: Vec3, a: f32) -> Paint { Paint { color: c.extend(a).into(), glow: [0., 0., 0., 1.], more: [0.; 4], extra: [0.; 4] } }
}

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct Copy_ { rows: [[f32; 4]; 3], tint: [f32; 4], which: [u32; 2] }

/// The light and camera of one picture.
#[derive(Clone, Copy)]
pub struct Eye {
    pub view: Mat4, pub cam: Vec3, pub time: f32, pub sharp: bool, pub wet: bool, pub size: [f32; 2], pub sky: Vec3, pub ground: Vec3, pub key_at: Vec3, pub key: Vec3, pub rim_at: Vec3, pub rim: Vec3,
    pub spark_at: Vec3, pub spark: Vec3, pub fog: Vec3, pub fog_from: f32, pub fog_to: f32, pub room: f32, pub edge: Vec3, pub shadow: Mat4,
}
/// Colours and glow of the soft scenery.
#[derive(Clone, Copy)]
pub struct Mood { pub glow: f32, pub wake: f32, pub hi: Vec3, pub lo: Vec3, pub sky: Vec4 }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key { shape: usize, mesh: usize, surface: usize, mirrored: bool, cast: bool, layer: u8, order: i32 }
struct Batch { key: Key, copies: Vec<Copy_>, near: f32, far: f32, depth: f32, start: u32 }

/// Everything to draw this frame.
#[derive(Default)]
pub struct List { batches: Vec<Batch>, solid: HashMap<Key, usize>, paints: Vec<Paint> }

#[derive(Clone, Copy)]
pub struct Item { pub at: Mat4, pub tint: Vec3, pub own: f32, pub paint: u32, pub cast: bool, pub recv: bool, pub layer: u8, pub order: i32, /** drawn only as a shadow */ pub ghost: bool }

pub struct Shape { vertices: Buffer, indices: Buffer, pub meshes: Vec<(u32, u32, i32, Vec3, f32)>, pub surfaces: Vec<usize>, pub paints: Vec<Paint> }

/// How a surface is drawn: softly behind the field, sharp, or sharp with the least work.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Way { Soft, Sharp, Plain }

pub struct Gpu {
    pub device: Device, pub queue: Queue, pub format: TextureFormat,
    pub shapes: Vec<Shape>, surfaces: Vec<Surface>, pipes: HashMap<(usize, Way, bool), RenderPipeline>, shades: [RenderPipeline; 3],
    layout: PipelineLayout, group1: BindGroupLayout, eyes: [Buffer; 4], eye_groups: Vec<BindGroup>, paints: Buffer, copies: Buffer, room_for: usize,
    shadow_map: TextureView, compare: Sampler, linear: Sampler, blank: TextureView, near_group: BindGroup, far_group: BindGroup,
    post_layout: BindGroupLayout, post: [RenderPipeline; 5], post_uniforms: [Buffer; 5], screens: Option<Screens>, /** the scenery as a finished picture, for the lightest graphics */ scenery: Option<(TextureView, BindGroup)>, /** also build the programs for the least work */ pub plain: bool, /** finished GPU programs, and the file that keeps them */ kept: Option<(PipelineCache, std::path::PathBuf)>,
    pub shadow_size: u32, /** there are no shadows, and their map is already empty */ unshaded: bool, pub width: u32, pub height: u32, pub drawn: (u32, u32),
}
struct Screens { far_ms: TextureView, far_depth: TextureView, far: TextureView, soft: TextureView, mid: TextureView, g1: TextureView, g2: TextureView, near_ms: TextureView, near_depth: TextureView, groups: [BindGroup; 5] }

const VERTEX: VertexBufferLayout = VertexBufferLayout { array_stride: STRIDE as u64, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3, 1 => Snorm16x2, 2 => Unorm8x4] };
const COPY: VertexBufferLayout = VertexBufferLayout { array_stride: 72, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Uint32x2] };

fn uniform(device: &Device, size: u64) -> Buffer { device.create_buffer(&BufferDescriptor { label: None, size, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false }) }
pub fn texture(device: &Device, w: u32, h: u32, format: TextureFormat, samples: u32, usage: TextureUsages) -> Texture {
    device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: samples, dimension: TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None })
}
fn entry(binding: u32, visibility: ShaderStages, ty: BindingType) -> BindGroupLayoutEntry { BindGroupLayoutEntry { binding, visibility, ty, count: None } }
fn sampled(depth: bool) -> BindingType { BindingType::Texture { sample_type: if depth { TextureSampleType::Depth } else { TextureSampleType::Float { filterable: true } }, view_dimension: TextureViewDimension::D2, multisampled: false } }

impl Gpu {
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Gpu { Gpu::kept(device, queue, format, None) }
    /// Like `new`, but finished GPU programs are kept in a file, so the next start is faster (if the graphics card can do that).
    pub fn kept(device: Device, queue: Queue, format: TextureFormat, file: Option<std::path::PathBuf>) -> Gpu {
        // SAFETY: the data comes from `prepare` below; the card checks that it wrote it, and starts afresh otherwise.
        let kept = file.filter(|_| device.features().contains(Features::PIPELINE_CACHE)).map(|p| (unsafe { device.create_pipeline_cache(&PipelineCacheDescriptor { label: None, data: std::fs::read(&p).ok().as_deref(), fallback: true }) }, p));
        let both = ShaderStages::VERTEX | ShaderStages::FRAGMENT;
        let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let group0 = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[
            entry(0, both, buffer(BufferBindingType::Uniform)), entry(1, both, buffer(BufferBindingType::Storage { read_only: true })), entry(2, ShaderStages::FRAGMENT, sampled(false)), entry(3, ShaderStages::FRAGMENT, sampled(false)),
            entry(4, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Filtering)), entry(5, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Filtering))] });
        let group1 = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[
            entry(0, ShaderStages::FRAGMENT, sampled(true)), entry(1, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Comparison)), entry(2, ShaderStages::FRAGMENT, sampled(false))] });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&group0), Some(&group1)], immediate_size: 0 });
        let filled = |w: usize, h: usize, format, levels: &[Vec<u8>], texel: usize| {
            let t = device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, mip_level_count: levels.len() as u32, sample_count: 1, dimension: TextureDimension::D2, format, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
            for (i, l) in levels.iter().enumerate() { let (w, h) = ((w >> i) as u32, (h >> i) as u32); queue.write_texture(TexelCopyTextureInfo { texture: &t, mip_level: i as u32, origin: Origin3d::ZERO, aspect: TextureAspect::All }, l, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * texel as u32), rows_per_image: None }, Extent3d { width: w, height: h, depth_or_array_layers: 1 }); }
            t.create_view(&Default::default())
        };
        let noise = filled(studio::GRAIN, studio::GRAIN, TextureFormat::R8Unorm, &studio::noise(), 1);
        let room = filled(studio::WIDE, studio::TALL * 7, HDR, &[studio::ready()], 8);
        let blank = filled(1, 1, TextureFormat::Rgba8Unorm, &[vec![0; 4]], 4);
        let sampler = |mode, compare| device.create_sampler(&SamplerDescriptor { address_mode_u: mode, address_mode_v: mode, mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, compare, ..Default::default() });
        let (wrap, linear, compare) = (sampler(AddressMode::Repeat, None), sampler(AddressMode::ClampToEdge, None), sampler(AddressMode::ClampToEdge, Some(CompareFunction::LessEqual)));
        let paints = device.create_buffer(&BufferDescriptor { label: None, size: 64 * 2048, usage: BufferUsages::STORAGE | BufferUsages::COPY_DST, mapped_at_creation: false });
        let room_for = 12000;
        let copies = device.create_buffer(&BufferDescriptor { label: None, size: 72 * room_for as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false });
        let eyes = std::array::from_fn(|_| uniform(&device, 336));
        let eye_groups = eyes.iter().map(|e: &Buffer| device.create_bind_group(&BindGroupDescriptor { label: None, layout: &group0, entries: &[
            BindGroupEntry { binding: 0, resource: e.as_entire_binding() }, BindGroupEntry { binding: 1, resource: paints.as_entire_binding() }, BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&noise) }, BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&room) },
            BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&wrap) }, BindGroupEntry { binding: 5, resource: BindingResource::Sampler(&linear) }] })).collect();

        let module = device.create_shader_module(ShaderModuleDescriptor { label: Some("shadow"), source: ShaderSource::Wgsl(include_str!("shaders/shadow.wgsl").into()) });
        let shadow_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&group0)], immediate_size: 0 });
        let shades = [Some(Face::Front), Some(Face::Back), None].map(|cull_mode| device.create_render_pipeline(&RenderPipelineDescriptor { label: Some("shadow"), layout: Some(&shadow_layout), vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(VERTEX), Some(COPY)] },
            primitive: PrimitiveState { cull_mode, ..Default::default() }, depth_stencil: Some(DepthStencilState { format: DEPTH, depth_write_enabled: Some(true), depth_compare: Some(CompareFunction::Less), stencil: Default::default(), bias: Default::default() }), multisample: Default::default(), fragment: None, multiview_mask: None, cache: None }));

        let post_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[entry(0, ShaderStages::FRAGMENT, buffer(BufferBindingType::Uniform)), entry(1, ShaderStages::FRAGMENT, sampled(false)), entry(2, ShaderStages::FRAGMENT, sampled(false)), entry(3, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Filtering))] });
        let module = device.create_shader_module(ShaderModuleDescriptor { label: Some("post"), source: ShaderSource::Wgsl(include_str!("shaders/post.wgsl").into()) });
        let pl = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&post_layout)], immediate_size: 0 });
        let post = [("blur", HDR, 1), ("bright", HDR, 1), ("wide", HDR, 1), ("show", format, 4), ("lay", format, 4)].map(|(name, format, count)| device.create_render_pipeline(&RenderPipelineDescriptor { label: Some(name), layout: Some(&pl), vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }, primitive: Default::default(),
            depth_stencil: (count == 4).then(|| DepthStencilState { format: DEPTH, depth_write_enabled: Some(false), depth_compare: Some(CompareFunction::Always), stencil: Default::default(), bias: Default::default() }), multisample: MultisampleState { count, ..Default::default() },
            fragment: Some(FragmentState { module: &module, entry_point: Some(name), compilation_options: Default::default(), targets: &[Some(format.into())] }), multiview_mask: None, cache: None }));
        let post_uniforms = std::array::from_fn(|_| uniform(&device, 64));

        let shadow_map = texture(&device, 1, 1, DEPTH, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
        let near_group = lights(&device, &group1, &shadow_map, &compare, &blank);
        let far_group = near_group.clone();
        let mut g = Gpu { device, queue, format, shapes: vec![], surfaces: vec![], pipes: HashMap::new(), shades, layout, group1, eyes, eye_groups, paints, copies, room_for, shadow_map, compare, linear, blank, near_group, far_group, post_layout, post, post_uniforms, screens: None, scenery: None, plain: false, kept, shadow_size: 0, unshaded: false, width: 0, height: 0, drawn: (0, 0) };
        g.shadows(2048);
        g
    }

    pub fn shadows(&mut self, size: u32) {
        if size == self.shadow_size { return; }
        self.shadow_size = size; self.unshaded = false;
        self.shadow_map = texture(&self.device, size, size, DEPTH, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
        self.regroup();
    }
    fn regroup(&mut self) {
        self.far_group = lights(&self.device, &self.group1, &self.shadow_map, &self.compare, &self.blank);
        self.near_group = lights(&self.device, &self.group1, &self.shadow_map, &self.compare, self.screens.as_ref().map_or(&self.blank, |s| &s.far));
    }

    pub fn resize(&mut self, w: u32, h: u32, soft: f32) {
        (self.width, self.height) = (w, h);
        let d = &self.device;
        let (a, b) = (((w as f32 * soft).round() as u32).max(2), ((h as f32 * soft).round() as u32).max(2));
        let make = |w, h, format, samples| texture(d, w, h, format, samples, if samples > 1 || format == DEPTH { TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT } else { TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING }).create_view(&Default::default());
        let (c, e) = ((a / 4).max(2), (b / 4).max(2));
        let (far, mid, soft, g1, g2) = (make(a, b, HDR, 1), make(a, b, HDR, 1), make(a, b, HDR, 1), make(c, e, HDR, 1), make(c, e, HDR, 1));
        let group = |u: &Buffer, x: &TextureView, y: &TextureView| d.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.post_layout, entries: &[BindGroupEntry { binding: 0, resource: u.as_entire_binding() }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(x) }, BindGroupEntry { binding: 2, resource: BindingResource::TextureView(y) }, BindGroupEntry { binding: 3, resource: BindingResource::Sampler(&self.linear) }] });
        let u = &self.post_uniforms;
        let groups = [group(&u[0], &far, &self.blank), group(&u[0], &mid, &self.blank), group(&u[1], &soft, &self.blank), group(&u[2], &g1, &self.blank), group(&u[3], &soft, &g2)];
        for (i, k) in [(0, 1.), (1, 1.), (2, 4.)] { self.queue.write_buffer(&u[i], 0, bytemuck::cast_slice(&[k / a as f32, k / b as f32])); }
        self.scenery = None;
        self.screens = Some(Screens { far_ms: make(a, b, HDR, 4), far_depth: make(a, b, DEPTH, 4), near_ms: make(w, h, self.format, 4), near_depth: make(w, h, DEPTH, 4), far, soft, mid, g1, g2, groups });
        self.regroup();
    }

    pub fn surface(&mut self, s: Surface) -> usize { self.surfaces.iter().position(|q| *q == s).unwrap_or_else(|| { self.surfaces.push(s); self.surfaces.len() - 1 }) }
    /// Sends a set of models to the graphics card and gives back its number.
    pub fn shape(&mut self, p: &Pack, at: Option<usize>) -> usize {
        use wgpu::util::DeviceExt;
        let surfaces = p.mats.iter().map(|m| self.surface(Surface::of(m))).collect();
        let s = Shape { vertices: self.device.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: &p.vertices, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST }), indices: self.device.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&p.indices), usage: BufferUsages::INDEX }),
            meshes: p.meshes.iter().map(|m| (m.first, m.count, m.base, m.at, m.r)).collect(), surfaces, paints: p.mats.iter().map(Paint::of).collect() };
        match at { Some(i) if i < self.shapes.len() => { self.shapes[i] = s; i } _ => { self.shapes.push(s); self.shapes.len() - 1 } }
    }
    pub fn rewrite(&self, shape: usize, from: u64, vertices: &[u8]) { self.queue.write_buffer(&self.shapes[shape].vertices, from, vertices); }

    /// Builds the GPU programs that are still missing, several at a time.
    pub fn prepare(&mut self) {
        let mut want = vec![];
        for (i, s) in self.surfaces.iter().enumerate() { for way in [Way::Soft, Way::Sharp, Way::Plain] { for mirrored in [false, true] {
            if mirrored && s.both || way == Way::Soft && !s.tone || way == Way::Plain && !self.plain || self.pipes.contains_key(&(i, way, mirrored)) { continue; }
            want.push((i, way, mirrored));
        } } }
        if want.is_empty() { return; }
        let ids: Vec<usize> = { let mut v: Vec<usize> = want.iter().map(|w| w.0).collect(); v.dedup(); v };
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done = std::sync::Mutex::new(vec![]);
        std::thread::scope(|scope| for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 12) {
            scope.spawn(|| while let Some(&id) = ids.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let s = &self.surfaces[id];
                for plain in [false, true] {
                    let mine: Vec<_> = want.iter().filter(|w| w.0 == id && (w.1 == Way::Plain) == plain).collect();
                    if mine.is_empty() { continue; }
                    let module = self.device.create_shader_module(ShaderModuleDescriptor { label: Some(&format!("{s:?}")), source: ShaderSource::Wgsl(s.code(plain).into()) });
                    for &&(_, way, mirrored) in &mine { let p = self.pipe(s, &module, way != Way::Soft, mirrored); done.lock().unwrap().push(((id, way, mirrored), p)); }
                }
            });
        });
        self.pipes.extend(done.into_inner().unwrap());
        if let Some((c, p)) = &self.kept { // written beside the old file first, and only its size tells whether it grew
            if let Some(data) = c.get_data().filter(|d| std::fs::metadata(p).map_or(0, |m| m.len()) != d.len() as u64) { let new = p.with_extension("new"); if std::fs::write(&new, data).is_ok() { let _ = std::fs::rename(new, p); } }
        }
    }
    fn pipe(&self, s: &Surface, module: &ShaderModule, sharp: bool, mirrored: bool) -> RenderPipeline {
        let over = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        let blend = s.clear.then_some(BlendState { color: BlendComponent { src_factor: BlendFactor::SrcAlpha, dst_factor: if s.add { BlendFactor::One } else { BlendFactor::OneMinusSrcAlpha }, operation: BlendOperation::Add }, alpha: if s.add { BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add } } else { over } });
        self.device.create_render_pipeline(&RenderPipelineDescriptor { label: None, layout: Some(&self.layout), vertex: VertexState { module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(VERTEX), Some(COPY)] },
            primitive: PrimitiveState { cull_mode: if s.both { None } else if mirrored { Some(Face::Front) } else { Some(Face::Back) }, ..Default::default() },
            depth_stencil: Some(DepthStencilState { format: DEPTH, depth_write_enabled: Some(s.zwrite), depth_compare: Some(CompareFunction::LessEqual), stencil: Default::default(), bias: Default::default() }), multisample: MultisampleState { count: 4, ..Default::default() },
            fragment: Some(FragmentState { module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: if sharp { self.format } else { HDR }, blend, write_mask: ColorWrites::ALL })] }), multiview_mask: None, cache: self.kept.as_ref().map(|k| &k.0) })
    }

    fn look(&self, slot: usize, e: &Eye) {
        let mut v: Vec<f32> = Vec::with_capacity(84);
        v.extend(e.view.to_cols_array()); v.extend(e.shadow.to_cols_array());
        let mut p = |a: Vec3, w: f32| v.extend([a.x, a.y, a.z, w]);
        p(e.cam, e.time); p(Vec3::new(e.size[0], e.size[1], e.sharp as u8 as f32), e.wet as u8 as f32); p(e.sky, 0.); p(e.ground, 0.); p(e.key_at.normalize(), 0.); p(e.key, 0.); p(e.rim_at.normalize(), 0.); p(e.rim, 0.); p(e.spark_at, 0.); p(e.spark, 0.);
        p(e.fog, e.fog_from); p(Vec3::new(e.fog_to, e.room, 1. / self.shadow_size.max(1) as f32), 0.); p(e.edge, 0.);
        self.queue.write_buffer(&self.eyes[slot], 0, bytemuck::cast_slice(&v));
    }

    fn upload(&mut self, list: &mut List) {
        let mut all: Vec<Copy_> = vec![];
        for b in &mut list.batches { b.start = all.len() as u32; all.extend_from_slice(&b.copies); }
        if all.len() > self.room_for { self.room_for = all.len() * 2; self.copies = self.device.create_buffer(&BufferDescriptor { label: None, size: 72 * self.room_for as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false }); }
        self.queue.write_buffer(&self.copies, 0, bytemuck::cast_slice(&all));
        self.queue.write_buffer(&self.paints, 0, bytemuck::cast_slice(&list.paints[..list.paints.len().min(2048)]));
    }

    /// One pass over the list. `cut` is where the soft scenery ends and the sharp field begins.
    fn draw(&mut self, pass: &mut RenderPass, list: &List, way: Way, cut: f32) {
        let sharp = way != Way::Soft;
        let mut order: Vec<usize> = (0..list.batches.len()).filter(|&i| { let b = &list.batches[i]; b.key.surface != usize::MAX && if sharp { b.key.layer != 1 && b.near > cut } else { b.key.layer != 2 && b.far < cut } }).collect();
        let clear = |b: &Batch| self.surfaces[b.key.surface].clear;
        order.sort_by(|&x, &y| { let (a, b) = (&list.batches[x], &list.batches[y]); clear(a).cmp(&clear(b)).then(a.key.order.cmp(&b.key.order)).then(if clear(a) { a.depth.total_cmp(&b.depth) } else { b.depth.total_cmp(&a.depth) }) });
        pass.set_vertex_buffer(1, self.copies.slice(..));
        let (mut pipe, mut shape) = (None, usize::MAX);
        for i in order {
            let b = &list.batches[i];
            let k = (b.key.surface, way, b.key.mirrored && !self.surfaces[b.key.surface].both);
            let Some(p) = self.pipes.get(&k) else { continue };
            if pipe != Some(k) { pass.set_pipeline(p); pipe = Some(k); }
            let s = &self.shapes[b.key.shape];
            if shape != b.key.shape { shape = b.key.shape; pass.set_vertex_buffer(0, s.vertices.slice(..)); pass.set_index_buffer(s.indices.slice(..), IndexFormat::Uint32); }
            let m = s.meshes[b.key.mesh];
            pass.draw_indexed(m.0..m.0 + m.1, m.2, b.start..b.start + b.copies.len() as u32);
            self.drawn.0 += 1; self.drawn.1 += m.1 / 3 * b.copies.len() as u32;
        }
    }

    /// Draws a whole picture. With `reuse`, the soft scenery of the last picture is kept.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(&mut self, enc: &mut CommandEncoder, target: &TextureView, list: &mut List, far: &Eye, near: &Eye, cut: f32, mood: &Mood, shadow: bool, reuse: bool) {
        self.prepare(); self.upload(list); self.look(0, far); self.look(1, near);
        self.drawn = (0, 0);
        self.queue.write_buffer(&self.post_uniforms[3], 0, bytemuck::cast_slice(&[0., 0., mood.glow, mood.wake, mood.hi.x, mood.hi.y, mood.hi.z, 0., mood.lo.x, mood.lo.y, mood.lo.z, 0., mood.sky.x, mood.sky.y, mood.sky.z, mood.sky.w]));
        if shadow && !self.unshaded {
            self.unshaded = self.shadow_size == 0;
            let view = self.shadow_map.clone();
            let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("shadow"), color_attachments: &[], depth_stencil_attachment: Some(depth(&view, true)), ..Default::default() });
            p.set_bind_group(0, &self.eye_groups[0], &[]); p.set_vertex_buffer(1, self.copies.slice(..));
            for b in list.batches.iter().filter(|b| b.key.cast && self.shadow_size > 0) {
                let both = b.key.surface != usize::MAX && self.surfaces[b.key.surface].both;
                let s = &self.shapes[b.key.shape]; let m = s.meshes[b.key.mesh];
                p.set_pipeline(&self.shades[if both { 2 } else { b.key.mirrored as usize }]); p.set_vertex_buffer(0, s.vertices.slice(..)); p.set_index_buffer(s.indices.slice(..), IndexFormat::Uint32);
                p.draw_indexed(m.0..m.0 + m.1, m.2, b.start..b.start + b.copies.len() as u32);
            }
        }
        let s = self.screens.take().expect("resize first");
        if !reuse {
            { let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("far"), color_attachments: &[Some(RenderPassColorAttachment { view: &s.far_ms, depth_slice: None, resolve_target: Some(&s.far), ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Discard } })], depth_stencil_attachment: Some(depth(&s.far_depth, false)), ..Default::default() });
              p.set_bind_group(0, &self.eye_groups[0], &[]); let g = self.far_group.clone(); p.set_bind_group(1, &g, &[]); self.draw(&mut p, list, Way::Soft, cut); }
            for (pipe, group, to) in [(0, 0, &s.mid), (0, 1, &s.soft), (1, 2, &s.g1), (2, 3, &s.g2)] {
                let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("soften"), color_attachments: &[Some(RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })], ..Default::default() });
                p.set_pipeline(&self.post[pipe]); p.set_bind_group(0, &s.groups[group], &[]); p.draw(0..3, 0..1);
            }
        }
        { let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("near"), color_attachments: &[Some(RenderPassColorAttachment { view: &s.near_ms, depth_slice: None, resolve_target: Some(target), ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Discard } })], depth_stencil_attachment: Some(depth(&s.near_depth, false)), ..Default::default() });
          p.set_pipeline(&self.post[3]); p.set_bind_group(0, &s.groups[4], &[]); p.draw(0..3, 0..1);
          p.set_bind_group(0, &self.eye_groups[1], &[]); let g = self.near_group.clone(); p.set_bind_group(1, &g, &[]); self.draw(&mut p, list, Way::Sharp, cut); }
        self.screens = Some(s);
    }

    /// Whether the scenery has been painted since the picture last changed its size.
    pub fn has_scenery(&self) -> bool { self.scenery.is_some() }
    /// Paints the scenery once, with all its light and shadow, for `quick` to lay behind the pieces.
    pub fn scenery(&mut self, list: &mut List, far: &Eye, near: &Eye, cut: f32, mood: &Mood) {
        let view = texture(&self.device, self.width, self.height, self.format, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        self.paint(&mut enc, &view, list, far, near, cut, mood, true, false);
        self.queue.submit([enc.finish()]);
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.post_layout, entries: &[BindGroupEntry { binding: 0, resource: self.post_uniforms[4].as_entire_binding() }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&view) }, BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&self.blank) }, BindGroupEntry { binding: 3, resource: BindingResource::Sampler(&self.linear) }] });
        self.scenery = Some((view, group));
    }
    /// The lightest way to draw: the finished scenery, then the pieces with simple light. `part` is the piece of the scenery that shows (left, top, width, height), `wake` its colour and light.
    pub fn quick(&mut self, target: &TextureView, list: &mut List, eye: &Eye, part: [f32; 4], wake: [f32; 2]) {
        self.prepare(); self.upload(list); self.look(1, eye);
        self.drawn = (0, 0);
        self.queue.write_buffer(&self.post_uniforms[4], 0, bytemuck::cast_slice(&[part[0], part[1], part[2], part[3], wake[0], wake[1], 0., 0.]));
        let (s, back) = (self.screens.take().expect("resize first"), self.scenery.take().expect("scenery first"));
        let mut enc = self.device.create_command_encoder(&Default::default());
        { let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("quick"), color_attachments: &[Some(RenderPassColorAttachment { view: &s.near_ms, depth_slice: None, resolve_target: Some(target), ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Discard } })], depth_stencil_attachment: Some(depth(&s.near_depth, false)), ..Default::default() });
          p.set_pipeline(&self.post[4]); p.set_bind_group(0, &back.1, &[]); p.draw(0..3, 0..1);
          p.set_bind_group(0, &self.eye_groups[1], &[]); let g = self.near_group.clone(); p.set_bind_group(1, &g, &[]); self.draw(&mut p, list, Way::Plain, f32::MIN); }
        self.queue.submit([enc.finish()]);
        (self.screens, self.scenery) = (Some(s), Some(back));
    }

    /// A small picture on its own, on a clear background (the gardeners' portraits).
    pub fn still(&mut self, list: &mut List, eye: &Eye, size: u32) -> Texture {
        self.prepare(); self.upload(list); self.look(2, eye);
        let t = texture(&self.device, size, size, self.format, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC);
        let (ms, dep) = (texture(&self.device, size, size, self.format, 4, TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()), texture(&self.device, size, size, DEPTH, 4, TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()));
        let mut enc = self.device.create_command_encoder(&Default::default());
        { let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("still"), color_attachments: &[Some(RenderPassColorAttachment { view: &ms, depth_slice: None, resolve_target: Some(&t.create_view(&Default::default())), ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Discard } })], depth_stencil_attachment: Some(depth(&dep, false)), ..Default::default() });
          p.set_bind_group(0, &self.eye_groups[2], &[]); let g = self.far_group.clone(); p.set_bind_group(1, &g, &[]); self.draw(&mut p, list, Way::Sharp, f32::MIN); }
        self.queue.submit([enc.finish()]);
        t
    }
}

fn depth(view: &TextureView, keep: bool) -> RenderPassDepthStencilAttachment<'_> { RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load: LoadOp::Clear(1.), store: if keep { StoreOp::Store } else { StoreOp::Discard } }), stencil_ops: None } }
fn lights(d: &Device, layout: &BindGroupLayout, map: &TextureView, compare: &Sampler, behind: &TextureView) -> BindGroup {
    d.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(map) }, BindGroupEntry { binding: 1, resource: BindingResource::Sampler(compare) }, BindGroupEntry { binding: 2, resource: BindingResource::TextureView(behind) }] })
}
pub fn halves(v: &[f32]) -> Vec<u8> { v.iter().flat_map(|v| half(*v).to_le_bytes()).collect() }
/// A number in the half-size form that graphics cards use for bright light.
fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let e = ((b >> 23) & 255) as i32 - 112;
    if e <= 0 { 0 } else if e > 30 { 0x7bff } else { ((e as u32) << 10 | (b >> 13) & 0x3ff) as u16 }
}

impl List {
    pub fn paint(&mut self, p: Paint) -> u32 { self.paints.push(p); self.paints.len() as u32 - 1 }
    pub fn paint_mut(&mut self, i: u32) -> &mut Paint { &mut self.paints[i as usize] }
    pub fn put(&mut self, g: &Gpu, shape: usize, mesh: usize, surface: usize, it: &Item) {
        let sh = &g.shapes[shape].meshes[mesh];
        let mirrored = it.at.determinant() < 0.;
        let key = Key { shape, mesh, surface: if it.ghost { usize::MAX } else { surface }, mirrored, cast: it.cast, layer: it.layer, order: it.order };
        let clear = !it.ghost && g.surfaces[surface].clear;
        let i = if clear { self.batches.last().filter(|b| b.key == key).map(|_| self.batches.len() - 1) } else { self.solid.get(&key).copied() }.unwrap_or_else(|| {
            self.batches.push(Batch { key, copies: vec![], near: f32::MIN, far: f32::MAX, depth: it.at.w_axis.z, start: 0 });
            if !clear { self.solid.insert(key, self.batches.len() - 1); }
            self.batches.len() - 1 });
        let b = &mut self.batches[i];
        let (z, r) = (it.at.transform_point3(sh.3).z, sh.4 * it.at.x_axis.length().max(it.at.y_axis.length()).max(it.at.z_axis.length()) * 1.1 + 2.);
        b.near = b.near.max(z + r); b.far = b.far.min(z - r);
        let m = it.at.transpose();
        b.copies.push(Copy_ { rows: [m.x_axis.into(), m.y_axis.into(), m.z_axis.into()], tint: it.tint.extend(it.own).into(), which: [it.paint, it.recv as u32 | (mirrored as u32) << 1] });
    }
}

/// Reads a picture back from the graphics card and writes it to a file.
pub fn save_png(g: &Gpu, t: &Texture, path: &str) {
    let (w, h) = (t.width(), t.height());
    let row = (w * 4).next_multiple_of(256);
    let b = g.device.create_buffer(&BufferDescriptor { label: None, size: (row * h) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut enc = g.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
    g.queue.submit([enc.finish()]);
    b.slice(..).map_async(MapMode::Read, |_| {});
    let _ = g.device.poll(PollType::wait_indefinitely());
    let data = b.slice(..).get_mapped_range().expect("could not read the picture");
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h { px.extend_from_slice(&data[(y * row) as usize..(y * row + w * 4) as usize]); }
    if t.format() == TextureFormat::Bgra8Unorm { for p in px.chunks_mut(4) { p.swap(0, 2); } }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w, h);
    e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&px).unwrap();
}

/// Turns the world so that `to` lies straight ahead of `from`.
pub fn look_at(from: Vec3, to: Vec3) -> Mat4 {
    let z = (from - to).normalize();
    let x = Vec3::Y.cross(z).normalize();
    Mat4::from_cols(x.extend(0.), z.cross(x).extend(0.), z.extend(0.), from.extend(1.)).inverse()
}
/// A picture without perspective, `w` and `h` being half its size.
pub fn ortho(w: f32, h: f32, near: f32, far: f32) -> Mat4 { Mat4::from_cols(Vec4::X / w, Vec4::Y / h, Vec4::Z / (near - far), Vec4::new(0., 0., near / (near - far), 1.)) }
/// A square picture with perspective.
pub fn lens(angle: f32, near: f32, far: f32) -> Mat4 { let k = 1. / (angle / 2.).tan(); Mat4::from_cols(Vec4::X * k, Vec4::Y * k, Vec4::new(0., 0., far / (near - far), -1.), Vec4::Z * (near * far / (near - far))) }
