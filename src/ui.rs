//! The flat layer on top of the 3D picture: text, buttons, icons and pictures. Screens draw it afresh every frame.
use crate::gpu::{texture, Gpu};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use wgpu::*;

pub const CREAM: Ink = rgb(0xfff4df);
pub const INK: Ink = rgb(0x2a1c33);
pub const CORAL: Ink = rgb(0xff6a4d);
pub const GOLD: Ink = rgb(0xffd75e);
pub const WHITE: Ink = rgb(0xffffff);

/// A colour as written on the web, with how solid it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ink(pub [f32; 4]);
pub const fn rgb(c: u32) -> Ink { Ink([(c >> 16 & 255) as f32 / 255., (c >> 8 & 255) as f32 / 255., (c & 255) as f32 / 255., 1.]) }
pub const fn rgba(c: u32, a: f32) -> Ink { let q = rgb(c).0; Ink([q[0], q[1], q[2], a]) }
impl Ink {
    pub fn fade(self, a: f32) -> Ink { Ink([self.0[0], self.0[1], self.0[2], self.0[3] * a]) }
    pub fn mix(self, o: Ink, u: f32) -> Ink { Ink(std::array::from_fn(|i| self.0[i] + (o.0[i] - self.0[i]) * u)) }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
impl Rect {
    pub fn holds(&self, p: [f32; 2]) -> bool { p[0] >= self.x && p[1] >= self.y && p[0] < self.x + self.w && p[1] < self.y + self.h }
    pub fn cx(&self) -> f32 { self.x + self.w / 2. }
    pub fn cy(&self) -> f32 { self.y + self.h / 2. }
    pub fn low(&self) -> f32 { self.y + self.h }
    pub fn inset(&self, d: f32) -> Rect { rect(self.x + d, self.y + d, self.w - 2. * d, self.h - 2. * d) }
}

/// Where drawing lands in the window: scale, then offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { pub k: f32, pub x: f32, pub y: f32 }
impl Place {
    pub fn back(&self, p: [f32; 2]) -> [f32; 2] { [(p[0] - self.x) / self.k, (p[1] - self.y) / self.k] }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight { Medium, Bold, Heavy }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side { Left, Middle }

/// Pictures drawn by `tools/icons.js`, in this order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon { Flower, NoFlower, Tool(usize), Pointer, Drop(usize), Dew, Bud, /** in the order of `GIFTS`, without the last */ Gift(usize), Jinx }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pic { Icons, View(usize), Face(usize, crate::stage::Face), Scene }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quad { at: [f32; 4], uv: [f32; 4], form: [f32; 4], line: [f32; 4], c0: [f32; 4], c1: [f32; 4], clip: [f32; 4] }

struct Glyph { adv: f32, uv: [f32; 4], size: [f32; 2], off: [f32; 2] }
struct Font { ascent: f32, descent: f32, glyphs: HashMap<char, Glyph>, kern: HashMap<(char, char), f32> }

/// What the player did since the last frame. Positions are window pixels.
#[derive(Default, Clone, Debug)]
pub struct Input { pub mouse: [f32; 2], pub down: bool, pub pressed: bool, pub released: bool, pub wheel: f32, /** Tab: +1 or -1 */ pub tab: i32, pub enter: bool }

pub struct Ui {
    quads: Vec<Quad>, runs: Vec<(Pic, u32)>, fonts: Vec<Font>,
    pub at: Place, clip: [f32; 4], pub alpha: f32, pub input: Input, pub size: [f32; 2],
    /// Where the press that is still held began.
    from: [f32; 2],
    /// Buttons met so far this frame, the one the keyboard is on, and its place.
    count: usize, pub focus: Option<usize>, last_count: usize, pub focus_at: Option<Rect>, pub hot: bool, /** clicks pass by, because something lies on top */ pub muted: bool,
    pipe: RenderPipeline, uniform: Buffer, base: BindGroup, layout: BindGroupLayout, pictures: HashMap<Pic, BindGroup>, buffer: Buffer, room: usize, linear: Sampler,
}

fn png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("a sound picture");
    let mut px = vec![0; r.output_buffer_size().expect("a sound picture")];
    let i = r.next_frame(&mut px).expect("a sound picture");
    px.truncate(i.buffer_size());
    (i.width, i.height, px)
}
fn upload(g: &Gpu, w: u32, h: u32, format: TextureFormat, texel: u32, px: &[u8]) -> TextureView {
    let t = texture(&g.device, w, h, format, 1, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
    g.queue.write_texture(t.as_image_copy(), px, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * texel), rows_per_image: None }, t.size());
    t.create_view(&Default::default())
}
const VIEWS: [&[u8]; 11] = [include_bytes!("../assets/view0.jpg"), include_bytes!("../assets/view1.jpg"), include_bytes!("../assets/view2.jpg"), include_bytes!("../assets/view3.jpg"), include_bytes!("../assets/view4.jpg"), include_bytes!("../assets/view5.jpg"), include_bytes!("../assets/view6.jpg"), include_bytes!("../assets/view7.jpg"), include_bytes!("../assets/view8.jpg"), include_bytes!("../assets/view9.jpg"), include_bytes!("../assets/view10.jpg")];
/// The menu pictures are 960 x 560.
const VIEW_SHAPE: f32 = 960. / 560.;

impl Ui {
    pub fn new(g: &Gpu) -> Ui {
        let d = &g.device;
        let (fw, fh, px) = png(include_bytes!("../assets/font.png"));
        let font = upload(g, fw, fh, TextureFormat::R8Unorm, 1, &px);
        let j: serde_json::Value = serde_json::from_slice(include_bytes!("../assets/font.json")).expect("sound letters");
        let num = |v: &serde_json::Value| v.as_f64().unwrap_or(0.) as f32;
        let em = num(&j["em"]);
        let fonts = j["faces"].as_array().unwrap().iter().map(|f| Font {
            ascent: num(&f["ascent"]), descent: num(&f["descent"]),
            glyphs: f["glyphs"].as_object().unwrap().iter().map(|(k, v)| { let n = |i: usize| num(&v[i]); (k.chars().next().unwrap(), Glyph { adv: n(0), uv: [n(1) / fw as f32, n(2) / fh as f32, (n(1) + n(3)) / fw as f32, (n(2) + n(4)) / fh as f32], size: [n(3) / em, n(4) / em], off: [n(5), n(6)] }) }).collect(),
            kern: f["kern"].as_object().unwrap().iter().map(|(k, v)| { let mut c = k.chars(); ((c.next().unwrap(), c.next().unwrap()), num(v)) }).collect(),
        }).collect();
        let uniform = d.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let entry = |binding, visibility, ty| BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let image = BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false };
        let l0 = d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[entry(0, ShaderStages::VERTEX_FRAGMENT, BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }), entry(1, ShaderStages::FRAGMENT, image), entry(2, ShaderStages::FRAGMENT, BindingType::Sampler(SamplerBindingType::Filtering))] });
        let layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[entry(0, ShaderStages::FRAGMENT, image)] });
        let linear = d.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let base = d.create_bind_group(&BindGroupDescriptor { label: None, layout: &l0, entries: &[BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&font) }, BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&linear) }] });
        let module = d.create_shader_module(ShaderModuleDescriptor { label: Some("ui"), source: ShaderSource::Wgsl(include_str!("shaders/ui.wgsl").into()) });
        let pl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&l0), Some(&layout)], immediate_size: 0 });
        let pipe = d.create_render_pipeline(&RenderPipelineDescriptor { label: Some("ui"), layout: Some(&pl),
            vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(VertexBufferLayout { array_stride: 112, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4] })] },
            primitive: PrimitiveState { topology: PrimitiveTopology::TriangleStrip, ..Default::default() }, depth_stencil: None, multisample: Default::default(),
            fragment: Some(FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: g.format, blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: ColorWrites::ALL })] }), multiview_mask: None, cache: None });
        let room = 4096;
        let buffer = Self::space(d, room);
        let mut ui = Ui { quads: vec![], runs: vec![], fonts, at: Place { k: 1., x: 0., y: 0. }, clip: [0., 0., 1e6, 1e6], alpha: 1., input: Input::default(), size: [1.; 2], from: [-1.; 2], count: 0, focus: None, last_count: 0, focus_at: None, hot: false, muted: false, pipe, uniform, base, layout, pictures: HashMap::new(), buffer, room, linear };
        let (w, h, mut px) = png(include_bytes!("../assets/icons.png"));
        for p in px.chunks_mut(4) { for i in 0..3 { p[i] = (p[i] as u32 * p[3] as u32 / 255) as u8; } }
        let v = upload(g, w, h, TextureFormat::Rgba8Unorm, 4, &px);
        ui.hold(g, Pic::Icons, &v);
        ui
    }
    fn space(d: &Device, n: usize) -> Buffer { d.create_buffer(&BufferDescriptor { label: None, size: 112 * n as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false }) }
    /// Keeps a picture ready for `image`.
    pub fn hold(&mut self, g: &Gpu, p: Pic, v: &TextureView) {
        let b = g.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.layout, entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(v) }] });
        self.pictures.insert(p, b);
    }
    pub fn has(&self, p: Pic) -> bool { self.pictures.contains_key(&p) }
    /// Reads the garden pictures behind the menu.
    pub fn views(&mut self, g: &Gpu) {
        let read = |b: &[u8]| {
            let mut d = zune_jpeg::JpegDecoder::new_with_options(zune_jpeg::zune_core::bytestream::ZCursor::new(b), zune_jpeg::zune_core::options::DecoderOptions::default().jpeg_set_out_colorspace(zune_jpeg::zune_core::colorspace::ColorSpace::RGBA));
            let px = d.decode().expect("a sound picture"); let i = d.info().expect("a sound picture"); (i.width as u32, i.height as u32, px)
        };
        let all: Vec<_> = std::thread::scope(|s| VIEWS.map(|b| s.spawn(move || read(b))).into_iter().map(|t| t.join().expect("a sound picture")).collect());
        for (i, (w, h, px)) in all.into_iter().enumerate() { let v = upload(g, w, h, TextureFormat::Rgba8Unorm, 4, &px); self.hold(g, Pic::View(i), &v); }
    }

    pub fn begin(&mut self, w: f32, h: f32, input: Input) {
        self.quads.clear(); self.runs.clear(); self.size = [w, h]; self.clip = [0., 0., w, h]; self.alpha = 1.; self.at = Place { k: 1., x: 0., y: 0. };
        self.input = input; self.hot = false; self.muted = false; self.focus_at = None;
        if self.input.pressed { self.from = self.input.mouse; self.focus = None; }
        self.last_count = self.count; self.count = 0;
        if self.input.tab != 0 && self.last_count > 0 { let n = self.last_count as i32; self.focus = Some(match self.focus { Some(f) => (f as i32 + self.input.tab).rem_euclid(n), None if self.input.tab > 0 => 0, None => n - 1 } as usize); }
    }
    pub fn end(&mut self, g: &Gpu, target: &TextureView) {
        if self.quads.is_empty() { return; }
        if self.quads.len() > self.room { self.room = self.quads.len() * 2; self.buffer = Self::space(&g.device, self.room); }
        g.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.quads));
        g.queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&[self.size[0], self.size[1], 11., 56.]));
        let mut enc = g.device.create_command_encoder(&Default::default());
        { let mut p = enc.begin_render_pass(&RenderPassDescriptor { label: Some("ui"), color_attachments: &[Some(RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Load, store: StoreOp::Store } })], ..Default::default() });
          p.set_pipeline(&self.pipe); p.set_bind_group(0, &self.base, &[]); p.set_vertex_buffer(0, self.buffer.slice(..));
          for (i, (pic, start)) in self.runs.iter().enumerate() {
              let end = self.runs.get(i + 1).map_or(self.quads.len() as u32, |r| r.1);
              p.set_bind_group(1, &self.pictures[pic], &[]); p.draw(0..4, *start..end);
          } }
        g.queue.submit([enc.finish()]);
    }

    /// Limits drawing (and clicks) to a part of the window while `f` runs.
    pub fn within(&mut self, r: Rect, f: impl FnOnce(&mut Ui)) {
        let (old, a) = (self.clip, self.at);
        let (x, y) = (r.x * a.k + a.x, r.y * a.k + a.y);
        self.clip = [old[0].max(x), old[1].max(y), old[2].min(x + r.w * a.k), old[3].min(y + r.h * a.k)];
        f(self);
        self.clip = old;
    }
    fn seen(&self, r: Rect) -> bool { let a = self.at; r.x * a.k + a.x < self.clip[2] && (r.x + r.w) * a.k + a.x > self.clip[0] && r.y * a.k + a.y < self.clip[3] && (r.y + r.h) * a.k + a.y > self.clip[1] }
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, pic: Option<Pic>, kind: f32, r: Rect, rot: f32, uv: [f32; 4], round: f32, line: [f32; 4], c0: Ink, c1: Ink) {
        let a = self.at;
        if c0.0[3].max(c1.0[3]) * self.alpha <= 0.002 { return; }
        match (pic, self.runs.last()) { (None, Some(_)) => {} (Some(p), Some(l)) if l.0 == p => {} _ => self.runs.push((pic.unwrap_or(Pic::Icons), self.quads.len() as u32)) }
        self.quads.push(Quad { at: [r.cx() * a.k + a.x, r.cy() * a.k + a.y, r.w / 2. * a.k, r.h / 2. * a.k], uv, form: [rot.cos(), rot.sin(), kind, round], line, c0: c0.fade(self.alpha).0, c1: c1.fade(self.alpha).0, clip: self.clip });
    }
    pub fn fill(&mut self, r: Rect, round: f32, c: Ink) { self.push(None, 0., r, 0., [0.; 4], round * self.at.k, [0.; 4], c, c); }
    pub fn slope(&mut self, r: Rect, round: f32, top: Ink, low: Ink) { self.push(None, 0., r, 0., [0.; 4], round * self.at.k, [0.; 4], top, low); }
    pub fn frame(&mut self, r: Rect, round: f32, line: f32, c: Ink) { let k = self.at.k; self.push(None, 0., r, 0., [0.; 4], round * k, [line * k, 0., 0., 0.], c, c); }
    /// A card with a light upper edge.
    fn raised(&mut self, r: Rect, round: f32, c: Ink) { let k = self.at.k; self.push(None, 0., r, 0., [0.; 4], round * k, [0., 0., 2. * k, 0.], c, c.mix(WHITE, 0.45)); }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Ink) { self.push(None, 1., rect(x - rx, y - ry, rx * 2., ry * 2.), rot, [0.; 4], 0., [0.; 4], c, c); }
    pub fn ring(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, line: f32, c: Ink) { self.push(None, 1., rect(x - rx, y - ry, rx * 2., ry * 2.), rot, [0.; 4], 0., [line * self.at.k, 0., 0., 0.], c, c); }
    pub fn glow(&mut self, x: f32, y: f32, r: f32, mid: Ink, half: Ink) { self.push(None, 5., rect(x - r, y - r, r * 2., r * 2.), 0., [0.; 4], 0., [0.; 4], mid, half); }
    /// Shade over the whole window, except around a point.
    pub fn spotlight(&mut self, x: f32, y: f32, near: f32, far: f32, c: Ink) {
        let (a, [w, h]) = (self.at, self.size);
        self.at = Place { k: 1., x: 0., y: 0. };
        self.push(None, 4., rect(0., 0., w, h), 0., [x * a.k + a.x, y * a.k + a.y, 0., 0.], near * a.k, [far * a.k, 0., 0., 0.], c, c);
        self.at = a;
    }
    /// A line of dashes (or dots, when they are short).
    pub fn dashes(&mut self, a: [f32; 2], b: [f32; 2], dash: f32, gap: f32, wide: f32, c: Ink) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let (len, rot) = (dx.hypot(dy).max(0.01), dy.atan2(dx));
        let mut at = 0.;
        while at < len { let l = dash.min(len - at); let m = (at + l / 2.) / len; let (x, y) = (a[0] + dx * m, a[1] + dy * m); let k = self.at.k; self.push(None, 0., rect(x - l / 2., y - wide / 2., l, wide), rot, [0.; 4], wide / 2. * k, [0.; 4], c, c); at += dash + gap; }
    }

    pub fn image(&mut self, p: Pic, r: Rect, uv: [f32; 4], round: f32, tint: Ink, grey: f32) { if self.has(p) && self.seen(r) { self.push(Some(p), 3., r, 0., uv, round * self.at.k, [0., 0., 0., grey], tint, tint); } }
    /// A garden picture that fills a box, keeping its shape.
    pub fn view(&mut self, i: usize, r: Rect) {
        let shape = r.w / r.h.max(1.);
        let (w, h) = if shape > VIEW_SHAPE { (1., VIEW_SHAPE / shape) } else { (shape / VIEW_SHAPE, 1.) };
        self.image(Pic::View(i), r, [0.5 - w / 2., 0.5 - h / 2., 0.5 + w / 2., 0.5 + h / 2.], 0., WHITE, 0.);
    }
    pub fn icon(&mut self, i: Icon, r: Rect, tint: Ink) { self.icon_grey(i, r, tint, 0.); }
    pub fn icon_grey(&mut self, i: Icon, r: Rect, tint: Ink, grey: f32) {
        let n = match i { Icon::Flower => 0, Icon::NoFlower => 1, Icon::Tool(k) => 2 + k, Icon::Pointer => 11, Icon::Drop(k) => 12 + k, Icon::Dew => 21, Icon::Bud => 22, Icon::Gift(k) => 23 + k, Icon::Jinx => 31 };
        let (u, v) = (((n % 8) * 128 + 8) as f32 / 1024., ((n / 8) * 128 + 8) as f32 / 512.);
        self.image(Pic::Icons, r, [u, v, u + 112. / 1024., v + 112. / 512.], 0., tint, grey);
    }

    fn steps<'a>(&'a self, s: &'a str, w: Weight) -> impl Iterator<Item = (char, f32)> + 'a {
        let f = &self.fonts[w as usize];
        let mut last = None;
        s.chars().map(move |c| { let k = last.and_then(|l| f.kern.get(&(l, c))).copied().unwrap_or(0.); last = Some(c); (c, k) })
    }
    pub fn width(&self, s: &str, size: f32, w: Weight) -> f32 { let f = &self.fonts[w as usize]; self.steps(s, w).map(|(c, k)| k + f.glyphs.get(&c).map_or(0.5, |g| g.adv)).sum::<f32>() * size }
    /// How far below the top of a line of this height its letters stand.
    pub fn stand(&self, size: f32, line: f32) -> f32 { let f = &self.fonts[0]; (line - (f.ascent + f.descent) * size) / 2. + f.ascent * size }
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, s: &str, x: f32, y: f32, size: f32, w: Weight, c: Ink, stroke: f32, soft: f32, gold: bool) {
        let chars: Vec<_> = self.steps(s, w).collect();
        let (mut x, k) = (x, self.at.k);
        for (c_, kern) in chars {
            x += kern * size;
            let Some(g) = self.fonts[w as usize].glyphs.get(&c_) else { x += size / 2.; continue };
            let (r, uv, adv, mid) = (rect(x + g.off[0] * size, y + g.off[1] * size, g.size[0] * size, g.size[1] * size), g.uv, g.adv, g.off[1] + g.size[1] / 2.);
            if g.size[0] > 0. && self.seen(r) { self.push(None, 2., r, 0., uv, size * k, [stroke * k, soft * k, mid, gold as u8 as f32], c, c); }
            x += adv * size;
        }
    }
    /// Plain text standing on `y`. Returns its width.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, s: &str, x: f32, y: f32, size: f32, w: Weight, c: Ink, side: Side) -> f32 {
        let wide = self.width(s, size, w);
        self.run(s, if side == Side::Middle { x - wide / 2. } else { x }, y, size, w, c, 0., 0., false);
        wide
    }
    /// Text with a soft shadow, for pictures behind it.
    #[allow(clippy::too_many_arguments)]
    pub fn shaded(&mut self, s: &str, x: f32, y: f32, size: f32, w: Weight, c: Ink, side: Side) {
        let x = if side == Side::Middle { x - self.width(s, size, w) / 2. } else { x };
        self.run(s, x, y, size, w, rgba(0x0a0528, 0.5), 2.5, 5., false);
        self.run(s, x, y + 1., size, w, rgba(0x0a0528, 0.8), 0.5, 1.5, false);
        self.run(s, x, y, size, w, c, 0., 0., false);
    }
    /// Text with a dark outline, for the play field. Returns its width.
    #[allow(clippy::too_many_arguments)]
    pub fn label(&mut self, s: &str, x: f32, y: f32, size: f32, w: Weight, c: Ink, side: Side) -> f32 {
        let wide = self.width(s, size, w);
        let x = if side == Side::Middle { x - wide / 2. } else { x };
        self.run(s, x, y, size, w, if size > 30. { rgb(0x4a2a5c) } else { rgba(0x140828, 0.55) }, size * 0.2, 0., false);
        self.run(s, x, y, size, w, c, 0., 0., false);
        wide
    }
    /// Big golden words, letter by letter: `pose` gives each letter's size and height for its number.
    pub fn letters(&mut self, s: &str, x: f32, y: f32, size: f32, stroke: f32, mut pose: impl FnMut(usize) -> Option<(f32, f32)>) {
        let f = |ui: &Ui, n: usize| ui.width(&s.chars().take(n).collect::<String>(), size, Weight::Heavy);
        let left = x - self.width(s, size, Weight::Heavy) / 2.;
        let set: Vec<_> = s.chars().enumerate().filter(|(_, c)| *c != ' ').filter_map(|(i, c)| { let (k, dy) = pose(i)?; let (a, b) = (f(self, i), f(self, i + 1)); Some((c.to_string(), left + (a + b) / 2. - (b - a) / 2. * k, y + dy, size * k.max(0.01))) }).collect();
        for pass in 0..3 { for (c, x, y, z) in &set { let (dy, ink, line) = match pass { 0 => (size * 0.08, rgb(0x2e1640), stroke * z), 1 => (0., rgb(0x5a2f6e), stroke * z), _ => (0., WHITE, 0.) }; self.run(c, *x, y + dy, *z, Weight::Heavy, ink, line, 0., pass == 2); } }
    }
    /// The size at which every word of a text fits into a width: the given one, or less.
    pub fn fit(&self, s: &str, size: f32, w: Weight, room: f32) -> f32 { size * (room / s.split(' ').map(|q| self.width(q, size, w)).fold(1., f32::max)).min(1.) }
    /// Forgets the press that is still held, so letting go clicks nothing.
    pub fn let_go(&mut self) { self.from = [-1e6; 2]; }
    /// Breaks text into lines. `even` makes the lines about the same length.
    pub fn wrap(&self, s: &str, size: f32, w: Weight, wide: f32, even: bool) -> Vec<String> {
        let cut = |wide: f32| { let mut out = vec![String::new()]; for q in s.split(' ') { let l = out.last_mut().unwrap(); let t = if l.is_empty() { q.to_string() } else { format!("{l} {q}") }; if !l.is_empty() && self.width(&t, size, w) > wide { out.push(q.into()); } else { *l = t; } } out };
        let full = cut(wide);
        if !even || full.len() < 2 { return full; }
        let (mut lo, mut hi) = (wide / full.len() as f32 * 0.8, wide);
        for _ in 0..9 { let mid = (lo + hi) / 2.; if cut(mid).len() > full.len() || s.split(' ').any(|q| self.width(q, size, w) > mid) { lo = mid; } else { hi = mid; } }
        cut(hi)
    }

    /// Whether the mouse was clicked inside `r`, or Enter pressed on it. Draws nothing.
    pub fn press(&mut self, r: Rect, on: bool) -> (bool, bool) {
        if !on || self.muted { return (false, false); }
        let i = self.count; self.count += 1;
        let inside = |ui: &Ui, p: [f32; 2]| p[0] >= ui.clip[0] && p[1] >= ui.clip[1] && p[0] <= ui.clip[2] && p[1] <= ui.clip[3] && r.holds(ui.at.back(p));
        let over = inside(self, self.input.mouse);
        self.hot |= over;
        let key = self.focus == Some(i);
        if key { let a = self.at; self.focus_at = Some(rect(r.x * a.k + a.x, r.y * a.k + a.y, r.w * a.k, r.h * a.k)); }
        let held = over && self.input.down && inside(self, self.from);
        (over && self.input.released && inside(self, self.from) || key && self.input.enter, held)
    }
    /// The body of a button in one colour. Returns whether it was clicked and how far it is pushed down.
    pub fn plate(&mut self, r: Rect, round: f32, c: Ink, on: bool, flat: bool) -> (bool, f32) {
        let i = self.count;
        let (hit, held) = self.press(r, on);
        let over = on && !self.muted && r.holds(self.at.back(self.input.mouse)) && !self.input.down;
        let c = if over { if flat { c.fade(1.45) } else { c.mix(WHITE, 0.28) } } else { c };
        let dy = if held { 3. } else { 0. };
        let b = rect(r.x, r.y + dy, r.w, r.h);
        if self.seen(rect(r.x, r.y, r.w, r.h + 6.)) {
            if flat { self.fill(b, round, c); } else { self.fill(rect(b.x, b.y + if held { 1. } else { 4. }, b.w, b.h), round, rgba(0x14051e, 0.35)); self.raised(b, round, c); }
            if on && !self.muted && self.focus == Some(i) { self.frame(b.inset(-4.5), round + 4.5, 3., rgb(0xffe27a)); }
        }
        (hit, dy)
    }
    pub fn button(&mut self, r: Rect, s: &str, size: f32, w: Weight, c: Ink, ink: Ink, flat: bool) -> bool {
        let (hit, dy) = self.plate(r, 16., c, true, flat);
        let y = r.y + dy + (r.h - size * 1.1) / 2. + self.stand(size, size * 1.1) + 1.;
        self.text(s, r.cx(), y, size, w, ink, Side::Middle);
        hit
    }
    pub fn sampler(&self) -> &Sampler { &self.linear }
}
