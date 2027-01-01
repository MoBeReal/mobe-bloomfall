//! Bloomfall on Android: the screen, the finger and the way in and out. The game itself is the `bloomfall` library.
#![cfg(target_os = "android")]
use android_activity::input::{InputEvent, KeyAction, Keycode, MotionAction};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use bloomfall::{gpu::Gpu, play::{App, Key, Keys, Wish}, save::Store, sound::Sound, stage::Stage, ui::Input, update};
use jni::objects::{JObject, JString, JValue};
use jni::{jni_sig, jni_str, JavaVM};
use ndk::native_window::NativeWindow;
use raw_window_handle::{AndroidDisplayHandle, HasWindowHandle, RawDisplayHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wgpu::*;

/// Where the mouse would be when no finger is down: nowhere.
const AWAY: [f32; 2] = [-1e4; 2];

/// Calls to `MainActivity.java`.
struct Java(AndroidApp);
/// What the activity knows that the game asks for every frame.
#[derive(Clone, Copy, Default, PartialEq)]
struct Look { /** covered at the top and bottom, in dots */ safe: [f32; 2], /** how often Back was used so far */ backs: i64, /** the player turned animations off */ calm: bool }
impl Java {
    fn with<T>(&self, f: impl FnOnce(&mut jni::Env, &JObject) -> jni::errors::Result<T>) -> Option<T> {
        // SAFETY: the pointers belong to the running activity, which outlives `android_main`.
        let vm = unsafe { JavaVM::from_raw(self.0.vm_as_ptr().cast()) };
        let r = vm.attach_current_thread(|env| { let a = unsafe { env.as_cast_raw::<JObject>(&(self.0.activity_as_ptr() as jni::sys::jobject)) }.map(|a| f(env, &a)); a? });
        r.map_err(|e: jni::errors::Error| log::error!("java: {e}")).ok()
    }
    fn look(&self) -> Look {
        let v = self.with(|env, a| env.call_method(a, jni_str!("look"), jni_sig!("()J"), &[])?.j()).unwrap_or(0);
        Look { safe: [(v & 0xfff) as f32, (v >> 12 & 0xfff) as f32], calm: v >> 24 & 1 == 1, backs: v >> 25 }
    }
    fn leave(&self) { self.with(|env, a| env.call_method(a, jni_str!("leave"), jni_sig!("()V"), &[])?.v()); }
    fn copy(&self, s: &str) { self.with(|env, a| { let s = env.new_string(s)?; env.call_method(a, jni_str!("copy"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&s)])?.v() }); }
    fn paste(&self) -> Option<String> { self.with(|env, a| { let o = env.call_method(a, jni_str!("paste"), jni_sig!("()Ljava/lang/String;"), &[])?.l()?; let s = env.cast_local::<JString>(o)?; s.try_to_string(env) }) }
    fn install(&self, s: &str) { self.with(|env, a| { let s = env.new_string(s)?; env.call_method(a, jni_str!("install"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&s)])?.v() }); }
    fn page(&self, s: &str) { self.with(|env, a| { let s = env.new_string(s)?; env.call_method(a, jni_str!("page"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&s)])?.v() }); }
    /// Tells the player why the game can't go on, then closes it.
    fn fail(&self, s: &str) { self.with(|env, a| { let s = env.new_string(s)?; env.call_method(a, jni_str!("fail"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&s)])?.v() }); }
}

/// The part of the graphics card's work that ends whenever the app leaves the screen.
struct Pane { surface: Surface<'static>, config: SurfaceConfiguration, /** dropped after the surface that draws on it */ window: NativeWindow }
/// The part that stays until the graphics card is lost.
struct Run { instance: Instance, adapter: Adapter, pane: Option<Pane>, stage: Stage, app: App, lost: Arc<AtomicBool> }

struct Game { android: AndroidApp, java: Java, run: Option<Run>, window: Option<NativeWindow>, input: Input, keys: Keys, finger: Option<i32>, /** between Android's resume and pause */ here: bool, last: Option<Instant>, backs: i64, tries: u32, over: bool }

fn surface(instance: &Instance, window: &NativeWindow) -> Result<Surface<'static>, String> {
    let raw_window_handle = window.window_handle().map_err(|e| e.to_string())?.as_raw();
    // SAFETY: `Pane` keeps the window for as long as the surface.
    unsafe { instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle { raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())), raw_window_handle }) }.map_err(|e| e.to_string())
}
impl Pane {
    fn new(surface: Surface<'static>, window: NativeWindow, adapter: &Adapter, device: &Device) -> Result<Pane, String> {
        let (w, h) = (window.width().max(1) as u32, window.height().max(1) as u32);
        let caps = surface.get_capabilities(adapter);
        // colours are worked out in full by the shaders, so the screen must not change them again
        let format = [TextureFormat::Rgba8Unorm, TextureFormat::Bgra8Unorm].into_iter().find(|f| caps.formats.contains(f)).ok_or("This phone can't show the game's colours.")?;
        let mut config = surface.get_default_config(adapter, w, h).ok_or("This phone can't draw to the screen.")?;
        config.format = format; config.present_mode = PresentMode::Fifo; config.desired_maximum_frame_latency = 2; config.view_formats = vec![];
        surface.configure(device, &config);
        Ok(Pane { surface, config, window })
    }
}
impl Run {
    fn new(window: NativeWindow, java: &Java, files: Option<std::path::PathBuf>) -> Result<Run, String> {
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::VULKAN;
        let instance = Instance::new(d);
        let s = surface(&instance, &window)?;
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&s), ..Default::default() })).map_err(|e| e.to_string())?;
        let i = adapter.get_info();
        log::info!("{} ({}, {})", i.name, i.driver, i.driver_info);
        let desc = DeviceDescriptor { required_limits: adapter.limits(), required_features: adapter.features() & Features::PIPELINE_CACHE, ..Default::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&desc)).map_err(|e| e.to_string())?;
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        device.set_device_lost_callback(move |why, s| if why != DeviceLostReason::Destroyed { log::error!("graphics lost: {s}"); l.store(true, Ordering::Relaxed); });
        let pane = Pane::new(s, window, &adapter, &device)?;
        // a plain colour while everything loads
        if let CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) = pane.surface.get_current_texture() {
            let mut enc = device.create_command_encoder(&Default::default());
            enc.begin_render_pass(&RenderPassDescriptor { color_attachments: &[Some(RenderPassColorAttachment { view: &f.texture.create_view(&Default::default()), depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color { r: 0.055, g: 0.184, b: 0.227, a: 1. }), store: StoreOp::Store } })], ..Default::default() });
            queue.submit([enc.finish()]); queue.present(f);
        }
        let t = Instant::now();
        // the phone keeps the finished GPU programs, so only the first start has to build them
        let kept = files.map(|p| p.join(format!("programs-{:x}-{:x}", i.vendor, i.device)));
        let mut stage = Stage::new(Gpu::kept(device, queue, pane.config.format, kept));
        let mut app = App::new(&mut stage, Store::load(), Sound::new(), java.look().calm);
        app.update.look(false);
        log::info!("ready after {:.1} s, sound {}", t.elapsed().as_secs_f32(), if app.sound.is_silent() { "off" } else { "on" });
        Ok(Run { instance, adapter, pane: Some(pane), stage, app, lost })
    }
}

impl Game {
    fn event(&mut self, e: MainEvent) {
        match e {
            MainEvent::InitWindow { .. } => { self.window = self.android.native_window(); self.last = None; }
            MainEvent::TerminateWindow { .. } => { if let Some(r) = &mut self.run { r.pane = None; } self.window = None; } // the surface has to be gone when this returns
            MainEvent::Resume { .. } => { self.here = true; self.last = None; if let Some(r) = &mut self.run { r.app.sound.rest(false); } }
            MainEvent::Pause => { self.here = false; self.let_go(); if let Some(r) = &mut self.run { r.app.attend(false); r.app.sound.rest(true); } }
            MainEvent::GainedFocus => if let Some(r) = &mut self.run { r.app.attend(true); },
            MainEvent::LostFocus => { self.let_go(); if let Some(r) = &mut self.run { r.app.attend(false); } }
            MainEvent::Destroy => self.over = true,
            _ => {}
        }
    }
    /// The finger is gone without having chosen anything.
    fn let_go(&mut self) { self.finger = None; self.input = Input { mouse: AWAY, ..Default::default() }; self.keys = Keys::default(); }

    fn listen(&mut self) {
        let android = self.android.clone();
        let Ok(mut all) = android.input_events_iter() else { return };
        while all.next(|e| match e {
            InputEvent::MotionEvent(m) => {
                let (p, i) = (m.pointer_at_index(m.pointer_index()), &mut self.input);
                let at = [p.x(), p.y()];
                match m.action() {
                    // the first finger plays; others are ignored until it lifts
                    MotionAction::Down | MotionAction::PointerDown => if self.finger.is_none() { self.finger = Some(p.pointer_id()); (i.mouse, i.down, i.pressed) = (at, true, true); },
                    MotionAction::Move => if let Some(p) = m.pointers().find(|p| Some(p.pointer_id()) == self.finger) { i.mouse = [p.x(), p.y()]; },
                    MotionAction::Up | MotionAction::PointerUp => if Some(p.pointer_id()) == self.finger { self.finger = None; (i.mouse, i.down, i.released) = (at, false, true); },
                    MotionAction::Cancel => { self.finger = None; (i.mouse, i.down, i.pressed) = (AWAY, false, false); }
                    _ => return InputStatus::Unhandled,
                }
                InputStatus::Handled
            }
            InputEvent::KeyEvent(k) => {
                let (down, first) = (k.action() == KeyAction::Down, k.repeat_count() == 0);
                match k.key_code() {
                    Keycode::Back => { if !down { self.backs -= 1; } return InputStatus::Handled; } // before Android 13; later ones tell the activity
                    Keycode::DpadLeft => { self.keys.left = down; if down && first { self.keys.hit.push(Key::Left); } }
                    Keycode::DpadRight => { self.keys.right = down; if down && first { self.keys.hit.push(Key::Right); } }
                    Keycode::DpadUp if down => self.input.wheel += 1., Keycode::DpadDown if down => self.input.wheel -= 1.,
                    Keycode::Space | Keycode::Enter | Keycode::DpadCenter | Keycode::ButtonA if down && first => { self.keys.hit.push(Key::Drop); self.input.enter = true; }
                    Keycode::Tab if down => self.input.tab = 1,
                    Keycode::Escape | Keycode::ButtonStart if down && first => self.keys.hit.push(Key::Pause),
                    _ => return InputStatus::Unhandled,
                }
                InputStatus::Handled
            }
            _ => InputStatus::Unhandled,
        }) {}
    }

    fn draw(&mut self) {
        let Some(window) = self.window.clone() else { return };
        if self.run.as_ref().is_some_and(|r| r.lost.load(Ordering::Relaxed)) { self.run = None; self.tries += 1; if self.tries > 5 { self.java.fail("The graphics chip stopped answering. Your progress is saved."); self.window = None; return; } }
        if self.run.is_none() {
            match Run::new(window.clone(), &self.java, Store::folder()) { Ok(r) => { self.run = Some(r); self.last = None; self.backs = self.java.look().backs; } Err(e) => { log::error!("{e}"); self.java.fail(&format!("Bloomfall needs a phone with Vulkan graphics.\n\n{e}")); self.window = None; } }
            return; // hear first whether the window is still there
        }
        let r = self.run.as_mut().unwrap();
        let device = r.stage.gpu.device.clone();
        if r.pane.is_none() {
            match surface(&r.instance, &window).and_then(|s| Pane::new(s, window.clone(), &r.adapter, &device)) { Ok(p) => r.pane = Some(p), Err(e) => { log::error!("{e}"); r.lost.store(true, Ordering::Relaxed); return; } }
        }
        let pane = r.pane.as_mut().unwrap();
        // the lightest graphics draw fewer dots than the screen has, and Android enlarges the picture
        let (wide, high) = (pane.window.width().max(1) as f32, pane.window.height().max(1) as f32);
        let k = (r.app.enough() / wide.min(high)).min(1.);
        let (w, h) = (((wide * k).round() as u32).max(1), ((high * k).round() as u32).max(1));
        if (w, h) != (pane.config.width, pane.config.height) { (pane.config.width, pane.config.height) = (w, h); pane.surface.configure(&device, &pane.config); }
        let frame = match pane.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => { std::thread::sleep(Duration::from_millis(30)); return; }
            CurrentSurfaceTexture::Lost => { r.pane = None; return; }
            _ => { pane.surface.configure(&device, &pane.config); return; }
        };
        let look = self.java.look();
        r.app.handheld(self.android.config().density().unwrap_or(420) as f32 / 160. * k, look.safe.map(|v| v * k));
        r.app.calm = look.calm;
        if look.backs != self.backs { self.backs = look.backs; if !r.app.back() { self.java.leave(); } }
        r.app.sound.mend();
        let now = Instant::now();
        let real = self.last.map_or(0., |t| (now - t).as_secs_f64());
        self.last = Some(now);
        let mut input = self.input.clone();
        if input.mouse != AWAY { input.mouse = input.mouse.map(|v| v * k); }
        r.app.frame(&mut r.stage, w, h, input, &self.keys, real, &frame.texture.create_view(&Default::default()));
        r.stage.gpu.queue.present(frame);
        let i = &mut self.input;
        if !i.down { i.mouse = AWAY; }
        (i.pressed, i.released, i.enter, i.wheel, i.tab) = (false, false, false, 0., 0);
        self.keys.hit.clear();
        for w in std::mem::take(&mut r.app.wishes) { match w { Wish::Copy(s) => self.java.copy(&s), Wish::Paste => r.app.pasted(self.java.paste()), Wish::Quit => self.java.leave(), Wish::Page(s) => self.java.page(s), Wish::Install(p) => self.java.install(&p.to_string_lossy()), Wish::FullScreen => {} } }
    }
}

#[no_mangle]
fn android_main(android: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("Bloomfall"));
    if let Some(p) = android.internal_data_path() { std::env::set_var("BLOOMFALL_DIR", p); }
    update::tidy();
    let java = Java(android.clone());
    std::panic::set_hook(Box::new(move |p| {
        let s = format!("{p}\n{}", std::backtrace::Backtrace::force_capture());
        log::error!("{s}");
        if let Some(d) = Store::folder() { let _ = std::fs::write(d.join("problem.txt"), &s); }
    }));
    let mut g = Game { android: android.clone(), java: Java(android.clone()), run: None, window: None, input: Input { mouse: AWAY, ..Default::default() }, keys: Keys::default(), finger: None, here: false, last: None, backs: 0, tries: 0, over: false };
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| while !g.over {
        let busy = g.window.is_some() && g.here;
        android.poll_events(if busy { Some(Duration::ZERO) } else { None }, |e| if let PollEvent::Main(e) = e { g.event(e); });
        g.listen();
        if g.window.is_some() && g.here { g.draw(); }
    }));
    if done.is_err() {
        g.run = None;
        java.fail("Bloomfall ran into a problem and has to close. Your progress is saved.");
        let mut over = false;
        while !over { android.poll_events(None, |e| if let PollEvent::Main(MainEvent::Destroy) = e { over = true; }); }
    }
}
