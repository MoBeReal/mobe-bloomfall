//! The window, the mouse and the keyboard. Everything else lives in the library.
#![windows_subsystem = "windows"]
use bloomfall::{gpu::Gpu, play::{App, Key, Keys, Wish}, save::Store, sound::Sound, stage::Stage, ui::Input, update};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use wgpu::*;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key as K, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{CursorIcon, Fullscreen, Icon, Window, WindowId};

/// Everything that lives on the graphics card, rebuilt if the card is ever lost.
struct Run { surface: Surface<'static>, config: SurfaceConfiguration, stage: Stage, app: App, lost: Arc<AtomicBool> }
#[derive(Default)]
struct Game { window: Option<Arc<Window>>, run: Option<Run>, input: Input, keys: Keys, mods: ModifiersState, last: Option<Instant>, hidden: bool, hand: bool, shown: bool, full: bool, tries: u32 }

/// A surface and a graphics card that can draw to it: Vulkan first (it starts fastest), then DirectX 12, then whatever there is.
fn card(window: &Arc<Window>) -> Result<(Instance, Surface<'static>, Adapter), String> {
    let mut why = String::from("No graphics card was found.");
    let picks = if std::env::var_os("WGPU_BACKEND").is_some() { vec![Backends::from_env().unwrap_or(Backends::all())] } else { vec![Backends::VULKAN, Backends::DX12, Backends::all()] };
    for (i, backends) in picks.iter().enumerate() {
        let mut d = InstanceDescriptor::new_without_display_handle_from_env();
        d.backends = *backends;
        let instance = Instance::new(d);
        let surface = match instance.create_surface(window.clone()) { Ok(s) => s, Err(e) => { why = e.to_string(); continue } };
        match pollster::block_on(instance.request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&surface), force_fallback_adapter: false, ..Default::default() })) {
            // a processor pretending to be a graphics card is the last resort
            Ok(a) if a.get_info().device_type != DeviceType::Cpu || i + 1 == picks.len() => return Ok((instance, surface, a)),
            Ok(_) => {}
            Err(e) => why = e.to_string(),
        }
    }
    Err(why)
}

fn build(window: &Arc<Window>) -> Result<Run, String> {
    let (_instance, surface, adapter) = card(window)?;
    let limits = Limits { max_texture_dimension_2d: adapter.limits().max_texture_dimension_2d, ..Limits::default() };
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits: limits, ..Default::default() })).map_err(|e| e.to_string())?;
    let lost = Arc::new(AtomicBool::new(false));
    let l = lost.clone();
    device.set_device_lost_callback(move |why, _| if why != DeviceLostReason::Destroyed { l.store(true, Ordering::Relaxed); });
    let size = window.inner_size();
    let caps = surface.get_capabilities(&adapter);
    // colours are worked out in full by the shaders, so the screen must not change them again
    let format = [TextureFormat::Bgra8Unorm, TextureFormat::Rgba8Unorm].into_iter().find(|f| caps.formats.contains(f)).ok_or("This graphics card can't show the game's colours.")?;
    let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("This graphics card can't draw to the window.")?;
    config.format = format; config.present_mode = PresentMode::AutoVsync; config.desired_maximum_frame_latency = 2; config.view_formats = vec![];
    surface.configure(&device, &config);
    // a plain colour while everything loads
    if let CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) = surface.get_current_texture() {
        let mut enc = device.create_command_encoder(&Default::default());
        enc.begin_render_pass(&RenderPassDescriptor { color_attachments: &[Some(RenderPassColorAttachment { view: &f.texture.create_view(&Default::default()), depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color { r: 0.055, g: 0.184, b: 0.227, a: 1. }), store: StoreOp::Store } })], ..Default::default() });
        queue.submit([enc.finish()]); queue.present(f);
    }
    let mut stage = Stage::new(Gpu::new(device, queue, format));
    let mut app = App::new(&mut stage, Store::load(), Sound::new(), still());
    app.update.look(false);
    Ok(Run { surface, config, stage, app, lost })
}

impl Game {
    fn full(&mut self, on: bool) {
        self.full = on;
        if let Some(w) = &self.window { w.set_fullscreen(on.then_some(Fullscreen::Borderless(None))); }
        if let Some(r) = &mut self.run { if r.app.store.full != on { r.app.store.full = on; r.app.store.keep(); } }
    }
    fn draw(&mut self, el: &ActiveEventLoop) {
        let Some(window) = self.window.clone() else { return };
        if self.run.as_ref().is_some_and(|r| r.lost.load(Ordering::Relaxed)) { self.run = None; self.tries += 1; if self.tries > 5 { fail("The graphics card stopped answering. Your progress is saved."); el.exit(); return; } }
        if self.run.is_none() {
            match build(&window) { Ok(r) => { self.run = Some(r); self.last = None; } Err(e) => { fail(&format!("Bloomfall needs a graphics card with Vulkan or DirectX 12.\n\n{e}")); el.exit(); return; } }
        }
        let r = self.run.as_mut().unwrap();
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 || self.hidden { std::thread::sleep(std::time::Duration::from_millis(50)); return; }
        if (size.width, size.height) != (r.config.width, r.config.height) { (r.config.width, r.config.height) = (size.width, size.height); r.surface.configure(&r.stage.gpu.device, &r.config); }
        let frame = match r.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => { std::thread::sleep(std::time::Duration::from_millis(30)); return; }
            _ => { r.surface.configure(&r.stage.gpu.device, &r.config); return; }
        };
        let now = Instant::now();
        let real = self.last.map_or(0., |t| (now - t).as_secs_f64());
        self.last = Some(now);
        let input = self.input.clone();
        r.app.frame(&mut r.stage, size.width, size.height, input, &self.keys, real, &frame.texture.create_view(&Default::default()));
        window.pre_present_notify();
        r.stage.gpu.queue.present(frame);
        let i = &mut self.input;
        (i.pressed, i.released, i.enter, i.wheel, i.tab) = (false, false, false, 0., 0);
        self.keys.hit.clear();
        let hand = r.app.ui.hot;
        if hand != self.hand { self.hand = hand; window.set_cursor(if hand { CursorIcon::Pointer } else { CursorIcon::Default }); }
        let wishes = std::mem::take(&mut r.app.wishes);
        for w in wishes { match w { Wish::Quit => el.exit(), Wish::FullScreen => self.full(!self.full), Wish::Page(p) => page(p),
            Wish::Install(p) => match update::swap(&p) { Ok(()) => { window.set_visible(false); el.exit(); } Err(e) => if let Some(r) = &mut self.run { r.app.update.failed(&e); } },
            Wish::Copy(_) | Wish::Paste => {} } }
        if !self.shown { self.shown = true; self.last = None; update::tidy(); }
    }
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        let icon = png(include_bytes!("../assets/icon.png"));
        let mut a = Window::default_attributes().with_title("Bloomfall").with_min_inner_size(LogicalSize::new(800, 560)).with_window_icon(icon);
        // most of the screen, in the shape of a wide picture
        if let Some(m) = el.primary_monitor().or_else(|| el.available_monitors().next()) { let s = m.size(); let h = (s.height as f64 * 0.8).min(s.width as f64 * 0.85 / 1.6); if h > 100. { a = a.with_inner_size(PhysicalSize::new((h * 1.6) as u32, h as u32)); } }
        self.full = Store::load().full;
        if self.full { a = a.with_fullscreen(Some(Fullscreen::Borderless(None))); }
        match el.create_window(a) { Ok(w) => { let w = Arc::new(w); w.request_redraw(); self.window = Some(w); } Err(e) => { fail(&format!("The window could not be opened.\n\n{e}")); el.exit(); } }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => { self.draw(el); if let Some(w) = &self.window { w.request_redraw(); } }
            WindowEvent::Occluded(h) => self.hidden = h,
            WindowEvent::Focused(here) => { self.keys = Keys::default(); if !here { self.input.down = false; } if let Some(r) = &mut self.run { r.app.attend(here); } }
            WindowEvent::ModifiersChanged(m) => { self.mods = m.state(); self.keys.fine = self.mods.shift_key(); }
            WindowEvent::CursorMoved { position, .. } => self.input.mouse = [position.x as f32, position.y as f32],
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => { let down = state == ElementState::Pressed; self.input.down = down; if down { self.input.pressed = true; } else { self.input.released = true; } }
            WindowEvent::MouseWheel { delta, .. } => self.input.wheel += match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 90. },
            WindowEvent::KeyboardInput { event: k, .. } => {
                let down = k.state == ElementState::Pressed;
                match k.physical_key { PhysicalKey::Code(KeyCode::ArrowLeft) => self.keys.left = down, PhysicalKey::Code(KeyCode::ArrowRight) => self.keys.right = down, _ => {} }
                if !down { return; }
                let (first, ctrl, alt) = (!k.repeat, self.mods.control_key(), self.mods.alt_key());
                let mut hit = |q: Key| self.keys.hit.push(q);
                match &k.logical_key {
                    K::Named(NamedKey::F11) if first => self.full(!self.full),
                    K::Named(NamedKey::Enter) if first && alt => self.full(!self.full),
                    K::Named(NamedKey::Enter | NamedKey::Space) if first => { hit(Key::Drop); self.input.enter = true; }
                    K::Named(NamedKey::Escape) if first => hit(Key::Pause),
                    K::Named(NamedKey::Tab) => self.input.tab = if self.mods.shift_key() { -1 } else { 1 },
                    K::Named(NamedKey::Backspace) => hit(Key::Erase),
                    K::Named(NamedKey::ArrowLeft) if first => hit(Key::Left),
                    K::Named(NamedKey::ArrowRight) if first => hit(Key::Right),
                    K::Named(NamedKey::ArrowDown) => self.input.wheel -= 1.,
                    K::Named(NamedKey::ArrowUp) => self.input.wheel += 1.,
                    K::Named(NamedKey::PageDown) => self.input.wheel -= 6.,
                    K::Named(NamedKey::PageUp) => self.input.wheel += 6.,
                    K::Named(NamedKey::Home) => self.input.wheel += 1000.,
                    K::Named(NamedKey::End) => self.input.wheel -= 1000.,
                    K::Character(c) if ctrl => match c.to_lowercase().as_str() { "z" => hit(Key::Undo), "v" if first => hit(Key::Paste), "c" if first => hit(Key::Copy), _ => {} },
                    K::Character(c) if !alt => if let Some(c) = c.chars().next() { hit(Key::Letter(c)); },
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn png(bytes: &[u8]) -> Option<Icon> {
    let mut r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().ok()?;
    let mut px = vec![0; r.output_buffer_size()?];
    let i = r.next_frame(&mut px).ok()?;
    px.truncate(i.buffer_size());
    Icon::from_rgba(px, i.width, i.height).ok()
}

/// Whether the player asked Windows for less movement on screen.
#[cfg(windows)]
fn still() -> bool {
    #[link(name = "user32")] extern "system" { fn SystemParametersInfoW(what: u32, n: u32, out: *mut i32, how: u32) -> i32; }
    let mut on = 1;
    unsafe { SystemParametersInfoW(0x1042, 0, &mut on, 0) != 0 && on == 0 }
}
#[cfg(not(windows))]
fn still() -> bool { false }

/// Opens a web page in the player's browser.
#[cfg(windows)]
fn page(url: &str) {
    #[link(name = "shell32")] extern "system" { fn ShellExecuteW(owner: isize, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize; }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { ShellExecuteW(0, w("open").as_ptr(), w(url).as_ptr(), std::ptr::null(), std::ptr::null(), 1); }
}
#[cfg(not(windows))]
fn page(url: &str) { println!("{url}"); }

/// Tells the player why the game can't go on.
#[cfg(windows)]
fn fail(s: &str) {
    #[link(name = "user32")] extern "system" { fn MessageBoxW(owner: isize, text: *const u16, title: *const u16, kind: u32) -> i32; }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, w(s).as_ptr(), w("Bloomfall").as_ptr(), 0x10); }
}
#[cfg(not(windows))]
fn fail(s: &str) { eprintln!("{s}"); }

fn main() {
    std::panic::set_hook(Box::new(|p| {
        let s = format!("{p}\n{}", std::backtrace::Backtrace::force_capture());
        eprintln!("{s}");
        if let Some(d) = Store::folder() { let _ = std::fs::create_dir_all(&d); let _ = std::fs::write(d.join("problem.txt"), &s); }
        if std::thread::current().name() == Some("main") { fail("Bloomfall ran into a problem and has to close. Your progress is saved.\n\nThe details are in problem.txt in %APPDATA%\\Bloomfall."); }
    }));
    let el = match EventLoop::new() { Ok(e) => e, Err(e) => return fail(&e.to_string()) };
    el.set_control_flow(ControlFlow::Poll);
    let _ = el.run_app(&mut Game::default());
}
