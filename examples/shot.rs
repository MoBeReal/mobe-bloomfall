//! Draws one still picture to a file, for checking the look:
//! cargo run --profile quick --example shot -- <level> <hour> <width> <height> <out.png> [seconds]
//! TITLE=1 draws the title picture; FIRE=1 lets a drop fall first; PORTRAIT=n draws a gardener.
use bloomfall::{art::DROPS, game::Game, gpu::{save_png, texture, Gpu}, levels::Level, stage::{Face, Marks, Stage, View}};
use wgpu::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: usize| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (level, hour, w, h) = (n(1, 0), n(2, 0), n(3, 1280) as u32, n(4, 720) as u32);
    let seconds: f64 = a.get(6).and_then(|v| v.parse().ok()).unwrap_or(4.);
    let title = std::env::var("TITLE").is_ok();
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })).unwrap();
    let start = std::time::Instant::now();
    let mut s = Stage::new(Gpu::new(device, queue, TextureFormat::Rgba8Unorm));
    s.resize(w, h);
    if let Ok(i) = std::env::var("PORTRAIT") {
        let t = s.portrait(i.parse().unwrap(), Face::Calm, 256);
        return save_png(&s.gpu, &t, &a[5]);
    }
    let l = Level::stock(level);
    let world = l.world;
    let mut g = Game::new(l, world, 1);
    let marks = Marks::of(&g);
    s.visit(world, true);
    println!("ready after {:?}", start.elapsed());
    let out = texture(&s.gpu.device, w, h, TextureFormat::Rgba8Unorm, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
    let view = out.create_view(&Default::default());
    if std::env::var("FIRE").is_ok() { g.fire(0.3); for _ in 0..200 { g.step(); } }
    for i in 0..3 {
        let start = std::time::Instant::now();
        s.draw(&View { game: (!title).then_some(&g), marks: &marks, world, hour, clock: seconds, dt: 2., cam: [200., 350., 1.], jolt: [0.; 2], angle: 0.3, kick: 0., cheer: 0., squash: 0., gloom: false, snub: false, tilt: 0., powered: None, hit: None, petals: &[], sparks: &[], pops: &[], drop: &DROPS[0], calm: false,
            hero: title.then_some([w as f32 / 2., h as f32 * 0.8, h as f32 / 420.]), grown: &[(1, 1), (5, 2), (9, 0), (20, 3), (30, 1), (40, 2), (50, 0)] }, &view);
        s.gpu.device.poll(PollType::wait_indefinitely()).unwrap();
        println!("frame {i}: {:?}, {:?} draws and triangles", start.elapsed(), s.gpu.drawn);
    }
    save_png(&s.gpu, &out, &a[5]);
}
