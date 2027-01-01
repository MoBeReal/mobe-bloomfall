//! Plays the whole game without a window and takes pictures, for checking screens:
//! cargo run --profile quick --example tour -- <width> <height> <folder> <step> ...
//! Steps: wait:<seconds>  move:<x>,<y>  click:<x>,<y>  press:<x>,<y>  release  wheel:<n>  key:<space|esc|tab|left|right|undo>  open:<level id>  start  fire:<angle>  step:<seconds> (without drawing)
//! touch:<screen density>[,<covered at the top>] (the phone version; click, press and move are then a finger)
//! find:<event, such as Finale or Catch>  see:<event>  until:<fly|aim|won|lost|bloom>  drops:<n>  wake:<buds left>  shot:<name>  save:<file> (loads a save first)  speed:<name>  slow:<milliseconds> (plays 400 frames that take this long)
use bloomfall::{gpu::{save_png, texture, Gpu}, game::{PegKind, Phase}, play::{App, Key, Keys}, save::{Id, Store}, sound::Sound, stage::Stage, ui::Input};
use wgpu::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h, dir) = (a[0].parse::<u32>().unwrap(), a[1].parse::<u32>().unwrap(), &a[2]);
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })).unwrap();
    let mut stage = Stage::new(Gpu::new(device, queue, TextureFormat::Rgba8Unorm));
    let file = a.iter().find_map(|s| s.strip_prefix("save:")).map(std::path::PathBuf::from);
    let mut app = App::new(&mut stage, Store::load_from(file), Sound::silent(), false);
    let out = texture(&stage.gpu.device, w, h, TextureFormat::Rgba8Unorm, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
    let view = out.create_view(&Default::default());
    let (mut mouse, mut down) = ([w as f32 / 2., 5.], false);
    const D: f64 = 1. / 60.;
    let go = |app: &mut App, stage: &mut Stage, i: Input, k: Keys| { app.frame(stage, w, h, i, &k, D, &view); app.store.pace = 0; stage.gpu.device.poll(PollType::wait_indefinitely()).unwrap(); };
    for s in &a[3..] {
        let (c, v) = s.split_once(':').unwrap_or((s, ""));
        let xy = || { let (x, y) = v.split_once(',').unwrap(); [x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap()] };
        let num = || v.parse::<f64>().unwrap();
        let plain = |m: [f32; 2], d: bool| Input { mouse: m, down: d, ..Default::default() };
        match c {
            "touch" => { let (k, top) = v.split_once(',').unwrap_or((v, "0")); app.handheld(k.parse().unwrap(), [top.parse().unwrap(), 0.]); mouse = [-1e4; 2]; go(&mut app, &mut stage, plain(mouse, false), Keys::default()); }
            "wait" => for _ in 0..(num() * 60.).ceil() as usize { go(&mut app, &mut stage, plain(mouse, down), Keys::default()); },
            "move" => { mouse = xy(); go(&mut app, &mut stage, plain(mouse, down), Keys::default()); }
            "press" => { mouse = xy(); down = true; go(&mut app, &mut stage, Input { pressed: true, ..plain(mouse, true) }, Keys::default()); }
            "release" => { down = false; go(&mut app, &mut stage, Input { released: true, ..plain(mouse, false) }, Keys::default()); if app.touch { mouse = [-1e4; 2]; } }
            "click" => { mouse = xy(); go(&mut app, &mut stage, Input { pressed: true, ..plain(mouse, true) }, Keys::default()); go(&mut app, &mut stage, Input { released: true, ..plain(mouse, false) }, Keys::default()); }
            "wheel" => { go(&mut app, &mut stage, Input { wheel: num() as f32, ..plain(mouse, false) }, Keys::default()); for _ in 0..30 { go(&mut app, &mut stage, plain(mouse, false), Keys::default()); } }
            "key" => { let k = match v { "space" => vec![Key::Drop], "esc" => vec![Key::Pause], "left" => vec![Key::Left], "right" => vec![Key::Right], "undo" => vec![Key::Undo], _ => vec![] }; go(&mut app, &mut stage, Input { enter: v == "space", tab: (v == "tab") as i32, ..plain(mouse, false) }, Keys { hit: k, ..Default::default() }); }
            "type" => go(&mut app, &mut stage, plain(mouse, false), Keys { hit: v.chars().map(Key::Letter).collect(), ..Default::default() }),
            "open" => app.visit(Id::try_from(v.to_string()).unwrap()),
            "start" => app.start(),
            "fire" => { app.angle = num(); app.game.as_mut().unwrap().fire(num()); }
            "find" => { // fires the first shot that does this
                let g = app.g().clone();
                let hit = (0..600).map(|i| (i as f64 * 0.61803 % 1. - 0.5) * 2.9).find(|a| { let mut g = g.clone(); g.fire(*a); for _ in 0..240 * 40 { if g.phase != Phase::Fly { break; } g.step(); for e in std::mem::take(&mut g.events) { if format!("{e:?}").starts_with(v) { return true; } } } false });
                match hit { Some(a) => { println!("{v} at {a:.3}"); app.angle = a; app.game.as_mut().unwrap().fire(a); } None => println!("no {v}") }
            }
            "see" => 'o: for _ in 0..4000 { app.advance(D); if app.seen_event(v) { break 'o; } }, // until this has just happened
            "step" => for _ in 0..(num() * 60.) as usize { app.advance(D); },
            "drops" => app.game.as_mut().unwrap().drops = num() as i32,
            "wake" => { let n = num() as usize; let g = app.game.as_mut().unwrap(); let mut left = g.coral_left(); for p in &mut g.pegs { if p.kind == PegKind::Coral && !p.gone && left > n { p.gone = true; p.lit = true; left -= 1; } } }
            "until" => for i in 0..6000 { let g = app.g(); if match v { "fly" => g.phase == Phase::Fly, "aim" => g.phase == Phase::Aim, "won" => g.phase == Phase::Won, "lost" => g.phase == Phase::Lost, "done" => app.done_shown, _ => g.finale } { println!("{v} after {:.2} s", i as f64 * D); break; } app.advance(D); },
            "speed" => { // the processor's share and the whole, with a processor drawing the picture too if there is no graphics card
                let (mut cpu, mut all, mut n) = (0., 0., (0, 0));
                for _ in 0..24 { let t = std::time::Instant::now(); app.frame(&mut stage, w, h, plain(mouse, down), &Keys::default(), D, &view); cpu += t.elapsed().as_secs_f64(); app.store.pace = 0; stage.gpu.device.poll(PollType::wait_indefinitely()).unwrap(); all += t.elapsed().as_secs_f64(); n.0 += stage.gpu.drawn.0; n.1 += stage.gpu.drawn.1; }
                println!("{v}: {:.1} ms, of it {:.2} ms before drawing; {} pieces, {} triangles", all / 24. * 1e3, cpu / 24. * 1e3, n.0 / 24, n.1 / 24);
            }
            "slow" => { for _ in 0..400 { app.frame(&mut stage, w, h, plain(mouse, down), &Keys::default(), num() / 1e3, &view); stage.gpu.device.poll(PollType::wait_indefinitely()).unwrap(); } println!("light {}, lightest {}, pace {}", app.store.light, app.store.bare, app.store.pace); }
            "shot" => { go(&mut app, &mut stage, plain(mouse, down), Keys::default()); save_png(&stage.gpu, &out, &format!("{dir}/{v}.png")); }
            "save" => {}
            _ => panic!("what is {s}?"),
        }
    }
}
