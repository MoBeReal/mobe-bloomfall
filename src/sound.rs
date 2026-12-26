//! Music and effects, all made in code: no audio files. The game sends short orders; the sound card's own thread plays them.
use crate::num::Rng;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

const N: i32 = -99; // a rest
/// One tune per garden, eight half-beats a bar, over the chords below.
const SONG: [[i32; 32]; 11] = [
    [7, N, 4, 7, N, 9, 7, N, 9, N, 4, 9, N, 12, 9, N, 9, N, 5, 9, N, 12, 14, 12, 11, N, 7, 11, N, 14, N, N],
    [11, N, N, 7, N, N, 4, N, 9, N, N, 12, N, N, 16, N, 14, N, N, 12, N, N, 9, N, 7, N, N, 12, N, 14, N, N],
    [7, N, 3, N, 7, 8, 7, N, 12, N, 8, N, 12, 15, 12, N, 10, N, 7, N, 10, 12, 10, 7, 14, N, 10, N, 14, 17, 14, N],
    [10, N, N, N, 7, N, 3, N, 9, N, N, N, 12, N, 9, N, 7, N, N, N, 14, N, 10, N, 14, N, 10, N, 7, N, N, N],
    [4, N, 7, 9, N, 7, 4, N, 5, N, 9, 12, N, 9, 5, N, 9, N, 12, 14, N, 12, 9, N, 7, N, 4, 7, N, 12, N, N],
    [12, N, 7, N, 4, N, 7, N, 9, N, 12, N, 16, N, 12, N, 12, N, 9, N, 5, N, 9, N, 14, N, 11, N, 7, N, 11, 12],
    [0, N, 4, N, 9, N, 7, N, 12, N, N, 9, N, 5, 9, N, 9, N, 12, N, 16, N, 14, 12, 14, N, N, 11, N, 7, N, N],
    [12, N, 10, 7, N, 3, N, 7, 14, N, 10, N, 5, N, 10, N, 12, N, 8, N, 3, 8, 12, N, 14, N, 10, 7, N, 2, 7, N],
    [16, N, 14, 12, N, 9, N, 12, 14, N, N, 11, N, 7, N, N, 12, N, 9, 12, N, 16, N, 12, 17, N, 16, N, 14, N, N, N],
    [12, N, N, 7, N, N, 3, N, 15, N, N, 12, N, N, 8, N, 17, N, N, 12, N, 8, N, N, 14, N, N, 10, N, 7, N, N],
    [9, N, 7, 4, N, 7, N, 9, 12, N, N, 9, N, N, 7, N, 14, N, 12, 9, N, 12, N, 14, 16, N, 14, N, 12, N, 9, N],
];
const BRIGHT: [i32; 5] = [0, 2, 4, 7, 9];
const DARK: [i32; 5] = [0, 3, 5, 7, 10];
struct Tune { root: i32, scale: [i32; 5], chords: [[i32; 3]; 4], bpm: f64 }
const fn tune(root: i32, scale: [i32; 5], chords: [[i32; 3]; 4], bpm: f64) -> Tune { Tune { root, scale, chords, bpm } }
const TUNES: [Tune; 11] = [
    tune(62, BRIGHT, [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], 96.),
    tune(57, BRIGHT, [[0, 4, 11], [5, 9, 16], [2, 5, 12], [7, 12, 14]], 84.),
    tune(60, DARK, [[0, 3, 7], [8, 12, 15], [3, 7, 10], [10, 14, 17]], 104.),
    tune(59, [0, 2, 3, 7, 9], [[0, 3, 10], [5, 9, 12], [3, 7, 14], [7, 10, 14]], 76.),
    tune(55, BRIGHT, [[0, 4, 9], [2, 5, 12], [5, 9, 14], [0, 7, 16]], 112.),
    tune(60, BRIGHT, [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], 88.),
    tune(57, BRIGHT, [[0, 4, 9], [5, 9, 12], [2, 9, 12], [7, 11, 14]], 92.),
    tune(57, DARK, [[0, 3, 7], [10, 14, 17], [8, 12, 15], [7, 10, 14]], 100.),
    tune(60, BRIGHT, [[0, 4, 12], [7, 11, 14], [9, 12, 16], [5, 9, 12]], 90.),
    tune(57, DARK, [[0, 7, 12], [8, 12, 15], [5, 8, 12], [7, 10, 14]], 82.),
    tune(62, BRIGHT, [[0, 7, 9], [5, 9, 12], [2, 9, 14], [7, 9, 14]], 94.),
];
fn hz(m: i32) -> f64 { 440. * 2f64.powf((m - 69) as f64 / 12.) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Wave { Sine, Triangle, /** noise above this pitch */ Hiss(f64) }
use Wave::*;
/// One note: pitch, when it starts (seconds from now), how long, how loud, and the pitch it slides to (0 = none).
#[derive(Clone, Copy, Debug)]
struct Tone { f: f64, at: f64, len: f64, vol: f64, wave: Wave, bend: f64, attack: f64 }
fn tone(f: f64, at: f64, len: f64, vol: f64, wave: Wave) -> Tone { Tone { f, at, len, vol, wave, bend: 0., attack: 0.005 } }
impl Tone {
    fn to(self, bend: f64) -> Tone { Tone { bend, ..self } }
    fn soft(self, attack: f64) -> Tone { Tone { attack, ..self } }
}
enum Order { Play(Tone), World(usize, bool), Level(u8), Hush(bool), Duck(f64), On(bool, bool), Sleep(bool) }

/// The game's side: turns what happens into notes in the key of the garden.
pub struct Sound { to: Sender<Order>, world: usize, hushed: bool, synth: Option<Arc<Mutex<Synth>>>, stream: Option<cpal::Stream>, /** the device went away */ gone: Arc<AtomicBool> }

impl Sound {
    /// Opens the sound card. Without one the game simply stays silent.
    pub fn new() -> Sound {
        let (to, from) = channel();
        let gone = Arc::new(AtomicBool::new(false));
        let (synth, stream) = open(from, &gone).unzip();
        Sound { to, world: 0, hushed: false, synth, stream, gone }
    }
    pub fn silent() -> Sound { Sound { to: channel().0, world: 0, hushed: false, synth: None, stream: None, gone: Default::default() } }
    pub fn is_silent(&self) -> bool { self.stream.is_none() }
    /// Gives the sound card back while the game is out of sight, and takes it again. The music carries on where it was.
    pub fn rest(&mut self, yes: bool) { self.stream = None; if !yes { self.gone.store(false, Ordering::Relaxed); self.stream = self.synth.as_ref().and_then(|s| listen(s, &self.gone)); } }
    /// Moves to the new device after headphones were plugged in or pulled out.
    pub fn mend(&mut self) { if self.stream.is_some() && self.gone.load(Ordering::Relaxed) { self.rest(false); } }
    fn send(&self, o: Order) { let _ = self.to.send(o); }
    fn play(&self, t: Tone) { self.send(Order::Play(t)); }
    fn note(&self, i: i64) -> f64 { let (u, n) = (&TUNES[self.world], i.clamp(0, 21) as usize); hz(u.root + u.scale[n % 5] + 12 * (n / 5) as i32) }

    pub fn on(&self, sfx: bool, music: bool) { self.send(Order::On(sfx, music)); }
    pub fn sleep(&self, yes: bool) { self.send(Order::Sleep(yes)); }
    pub fn world(&mut self, w: usize, night: bool) { self.world = w; self.send(Order::World(w, night)); }
    /// 0 to 3: more players join as the multiplier climbs.
    pub fn level(&self, n: u8) { self.send(Order::Level(n)); }
    /// Muffles the music while time runs slow.
    pub fn hush(&mut self, h: bool) {
        if h == self.hushed { return; }
        self.hushed = h; self.send(Order::Hush(h));
        if h { self.play(tone(62., 0., 0.5, 0.5, Sine).to(48.)); self.play(tone(62., 0.28, 0.4, 0.35, Sine).to(48.)); }
    }
    pub fn duck(&self, secs: f64) { self.send(Order::Duck(secs)); }
    pub fn fire(&self) { self.play(tone(260., 0., 0.16, 0.4, Sine).to(720.)); }
    pub fn hit(&self, chain: i64, coral: bool) {
        let f = self.note(chain - 1);
        self.play(tone(f, 0., 0.38, 0.34, Triangle)); self.play(tone(f * 2., 0., 0.2, 0.12, Sine));
        if coral { self.play(tone(f * 1.5, 0.03, 0.4, 0.2, Triangle)); }
    }
    pub fn tap(&self, v: f64) { self.play(tone(170., 0., 0.06, (v / 2200.).min(0.25), Sine).to(110.)); }
    pub fn chime(&self, up: bool) { for (i, n) in [0, 2, 4, 7].into_iter().enumerate() { self.play(tone(self.note(if up { n + 3 } else { 9 - n }), i as f64 * 0.07, 0.45, 0.25, Triangle)); } }
    pub fn pop(&self, i: i64) { self.play(tone(self.note(4 + i % 8) * 2., 0., 0.09, 0.1, Sine)); }
    /// A short phrase for each gardener.
    pub fn power(&self, g: usize) {
        const P: [&[i64]; 11] = [&[4, 7, 4, 9], &[12, 10, 9, 7, 5], &[0, 0, 2], &[2, 5, 7, 10], &[7, 9, 12, 14, 12], &[5, 7, 9, 10, 12, 14], &[9, 7, 9, 5, 9], &[0, 4, 5], &[15, 13, 14, 11, 12, 9, 10], &[12, 9, 12, 9, 14], &[7, 7, 9, 12, 14]];
        const GAP: [f64; 11] = [0.07, 0.11, 0.13, 0.06, 0.045, 0.05, 0.09, 0.12, 0.08, 0.11, 0.06];
        let long = g == 1 || g == 6;
        for (i, n) in P[g].iter().enumerate() { self.play(tone(self.note(*n), i as f64 * GAP[g], if long { 0.9 } else { 0.45 }, 0.24, if long { Sine } else { Triangle })); }
        match g { 2 => self.play(tone(90., 0., 0.4, 0.5, Triangle).to(42.)), 7 => self.play(tone(110., 0., 0.6, 0.4, Sine).to(260.)), 3 => self.play(tone(150., 0., 0.4, 0.35, Sine).to(520.)), _ => {} }
    }
    pub fn skill(&self) { for (i, n) in [7, 9, 11].into_iter().enumerate() { self.play(tone(self.note(n), i as f64 * 0.055, 0.3, 0.16, Triangle)); } }
    pub fn firefly(&self) { for (i, n) in [10, 12, 11, 14, 13, 16].into_iter().enumerate() { let t = i as f64 * 0.05; self.play(tone(self.note(n), t, 0.35, 0.13, Sine)); self.play(tone(self.note(n) * 2., t, 0.15, 0.04, Sine)); } }
    /// The last drop leaves the bell.
    pub fn breath(&self) {
        self.play(tone(196., 0., 1.5, 0.16, Sine).to(98.).soft(0.25)); self.play(tone(392., 0.05, 1.2, 0.07, Sine).to(196.).soft(0.3));
        for (i, n) in [9, 7, 5].into_iter().enumerate() { self.play(tone(self.note(n), i as f64 * 0.16, 0.9, 0.1, Sine)); }
    }
    /// Like a wet finger on glasses, higher as the drop comes near.
    pub fn rise(&self, i: i64) { let f = self.note(6 + i.min(14)); self.play(tone(f, 0., 0.55, 0.1 + i.min(10) as f64 * 0.012, Sine)); self.play(tone(f * 2.01, 0., 0.3, 0.035, Sine)); }
    pub fn sigh(&self) { self.play(tone(self.note(6), 0., 0.3, 0.2, Triangle)); self.play(tone(self.note(4), 0.16, 0.5, 0.2, Triangle)); }
    pub fn split(&self) { for (i, n) in [9, 11, 13].into_iter().enumerate() { let t = i as f64 * 0.03; self.play(tone(self.note(n), t, 0.7, 0.16, Sine)); self.play(tone(self.note(n) * 3., t, 0.25, 0.04, Sine)); } }
    pub fn echo(&self, i: i64) { self.play(tone(self.note(8 + i % 6), 0.09, 0.4, 0.1, Sine)); }
    pub fn ride(&self) { self.play(tone(self.note(5), 0., 0.5, 0.16, Sine).to(self.note(9)).soft(0.05)); self.play(tone(self.note(9), 0.1, 0.6, 0.1, Sine)); }
    pub fn leave(&self) { self.play(tone(self.note(9), 0., 0.3, 0.2, Sine).to(self.note(5))); }
    pub fn plip(&self, i: i64) { let f = self.note(8 + i % 7); self.play(tone(f, 0., 0.16, 0.16, Sine).to(f * 1.4)); }
    pub fn whoosh(&self, i: usize) { let i = i as f64; self.play(tone(320. + i * 14., 0., 0.5, 0.07, Sine).to(1100. + i * 30.).soft(0.1)); }
    pub fn bang(&self, i: i64) { self.play(tone(self.note(5 + i), 0., 0.5, 0.2, Triangle)); self.play(tone(self.note(7 + i), 0.05, 0.45, 0.12, Triangle)); self.play(tone(120., 0., 0.16, 0.22, Sine).to(55.)); }
    pub fn lost(&self) { self.play(tone(300., 0., 0.4, 0.25, Sine).to(90.)); }
    pub fn boing(&self) { self.play(tone(140., 0., 0.28, 0.4, Triangle).to(480.)); }
    pub fn crack(&self) { for (i, f) in [2100., 3150., 2700.].into_iter().enumerate() { self.play(tone(f, i as f64 * 0.025, 0.09, 0.13, Triangle)); } }
    pub fn hop(&self) { self.play(tone(500., 0., 0.18, 0.3, Sine).to(150.)); self.play(tone(180., 0.12, 0.22, 0.3, Sine).to(640.)); }
    pub fn finale(&self) {
        for (i, n) in [0, 4, 7, 12, 7, 12, 16, 12, 16, 19, 16, 19, 24, 19, 24, 28].into_iter().enumerate() { let t = 0.12 + i as f64 * 0.13; self.play(tone(hz(62 + n), t, 0.7, 0.26, Triangle)); self.play(tone(hz(74 + n), t, 0.4, 0.08, Sine)); }
        for n in [0, 4, 7, 12, 16] { self.play(tone(hz(62 + n), 2.3, 2.6, 0.2, Triangle).soft(0.05)); }
    }
}
impl Default for Sound { fn default() -> Self { Self::new() } }

fn open(from: Receiver<Order>, gone: &Arc<AtomicBool>) -> Option<(Arc<Mutex<Synth>>, cpal::Stream)> {
    let rate = cpal::default_host().default_output_device()?.default_output_config().ok()?.sample_rate();
    let synth = Arc::new(Mutex::new(Synth::new(rate as f64, from)));
    let stream = listen(&synth, gone)?;
    Some((synth, stream))
}
/// Connects the synth to the sound card.
fn listen(synth: &Arc<Mutex<Synth>>, gone: &Arc<AtomicBool>) -> Option<cpal::Stream> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    let rate = synth.lock().ok()?.rate as u32;
    let (channels, synth, gone) = (config.channels() as usize, synth.clone(), gone.clone());
    let fill = move |put: &mut dyn FnMut(usize, f32), n: usize| { let Ok(mut synth) = synth.lock() else { return }; for i in 0..n / channels { let s = synth.next(); for c in 0..channels { put(i * channels + c, if channels == 1 { (s[0] + s[1]) / 2. } else if c < 2 { s[c] } else { 0. }); } } };
    let oops = move |e: cpal::Error| { if matches!(e.kind(), cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated) { gone.store(true, Ordering::Relaxed); } eprintln!("sound: {e}"); };
    let mut c = config.config();
    c.sample_rate = rate;
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(c, move |d: &mut [f32], _: &_| { let n = d.len(); fill(&mut |i, v| d[i] = v, n) }, oops, None),
        cpal::SampleFormat::I16 => device.build_output_stream(c, move |d: &mut [i16], _: &_| { let n = d.len(); fill(&mut |i, v| d[i] = (v * 32767.) as i16, n) }, oops, None),
        cpal::SampleFormat::I32 => device.build_output_stream(c, move |d: &mut [i32], _: &_| { let n = d.len(); fill(&mut |i, v| d[i] = (v as f64 * 2147483647.) as i32, n) }, oops, None),
        _ => return None,
    }.ok()?;
    stream.play().ok()?;
    Some(stream)
}

struct Voice { t: Tone, /** seconds until it starts, then how long it has sounded */ age: f64, phase: f64, last: [f64; 4], music: bool }
/// A value that glides to its goal.
#[derive(Clone, Copy)] struct Glide { v: f64, to: f64, rate: f64 }
impl Glide { fn go(&mut self, dt: f64) -> f64 { self.v += (self.to - self.v) * (dt / self.rate).min(1.); self.v } }

/// Plays the notes: voices, the band, a muffling filter, a small echo and a gentle limiter.
struct Synth {
    from: Receiver<Order>, rate: f64, voices: Vec<Voice>, r: Rng, clock: u32,
    world: usize, night: bool, build: u8, beat: usize, next: f64, asleep: bool,
    sfx: Glide, music: Glide, wants_music: bool, unduck: f64, muffle: Glide, coef: (f64, f64, f64, f64, f64), hist: [f64; 4],
    echo: Vec<Vec<f64>>, at: usize, damp: [f64; 8], squeeze: f64,
}
const ECHO: [f64; 8] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797];

impl Synth {
    fn new(rate: f64, from: Receiver<Order>) -> Synth {
        Synth { from, rate, voices: vec![], r: Rng::new(9), clock: 0, world: 0, night: false, build: 0, beat: 0, next: 0.1, asleep: false, sfx: Glide { v: 0., to: 0.55, rate: 0.02 }, music: Glide { v: 0., to: 0.5, rate: 0.1 }, wants_music: true, unduck: 0., muffle: Glide { v: 5200., to: 5200., rate: 0.35 }, coef: (0., 0., 0., 0., 0.), hist: [0.; 4],
            echo: ECHO.iter().map(|d| vec![0.; (d * rate) as usize]).collect(), at: 0, damp: [0.; 8], squeeze: 0. }
    }
    fn order(&mut self, o: Order) {
        match o {
            Order::Play(t) => self.add(t, false),
            Order::World(w, n) => { self.world = w; self.night = n; self.beat = 0; self.build = 0; }
            Order::Level(n) => self.build = n,
            Order::Hush(h) => { self.muffle.to = if h { 380. } else { 5200. }; self.muffle.rate = if h { 0.06 } else { 0.35 }; }
            Order::Duck(s) => if self.wants_music { self.music = Glide { v: self.music.v, to: 0.05, rate: 0.08 }; self.unduck = s; },
            Order::On(s, m) => { self.sfx.to = if s { 0.55 } else { 0. }; self.wants_music = m; self.music.to = if m { 0.5 } else { 0. }; self.music.rate = 0.1; }
            Order::Sleep(s) => self.asleep = s,
        }
    }
    fn add(&mut self, t: Tone, music: bool) { if self.voices.len() < 160 { self.voices.push(Voice { t, age: -t.at, phase: 0., last: [0.; 4], music }); } }
    /// Writes the next half-beat of the tune.
    fn band(&mut self) {
        let (u, w) = (&TUNES[self.world], self.world);
        let s = 30. / u.bpm * if self.night { 1.13 } else { 1. };
        let (bar, k) = (self.beat / 8 % 4, self.beat % 8);
        let ch = u.chords[bar];
        if k == 0 { for n in ch { self.add(tone(hz(u.root + n), 0., s * 8.5, 0.09, Triangle).soft(0.5), true); } self.add(tone(hz(u.root - 24 + ch[0]), 0., s * 5., 0.32, Sine).soft(0.02), true); }
        if k == 5 { self.add(tone(hz(u.root - 24 + ch[0]), 0., s * 2., 0.2, Sine).soft(0.02), true); }
        let (verse, m, t) = (self.beat / 32 % 4, SONG[w][self.beat % 32], if k % 2 == 1 { s * 0.08 } else { 0. });
        if verse != 1 && m != N {
            let f = hz(u.root + 12 + m);
            self.add(tone(f, t, 0.7, 0.17, Triangle), true); self.add(tone(f * 2., t, 0.35, 0.045, Sine), true);
            if verse == 3 && k == 0 { self.add(tone(f * 2., t + s, 0.6, 0.05, Sine), true); }
        }
        if verse == 1 || self.build > 1 { self.add(tone(hz(u.root + 12 + ch[[0, 1, 2, 1, 2, 0, 2, 1][k]]), t, 0.34, if self.build > 1 { 0.075 } else { 0.11 }, Sine), true); }
        // crickets on evening levels
        if self.night && (self.beat % 16 == 3 || self.beat % 32 == 26) { for i in 0..4 { self.add(tone(if self.beat % 32 == 26 { 3900. } else { 4350. }, t + i as f64 * 0.055, 0.045, 0.02, Sine).soft(0.012), true); } }
        if self.build > 0 { let v = if k % 2 == 1 { 0.035 } else { 0.06 }; self.add(tone(0., t, v, v, Hiss(6500.)).soft(0.), true); }
        if self.build > 1 && k % 4 == 0 { self.add(tone(120., 0., 0.16, 0.34, Sine).to(46.), true); }
        if self.build > 2 && k % 4 == 2 { self.add(tone(0., 0., 0.13, 0.11, Hiss(1500.)).soft(0.), true); self.add(tone(hz(u.root + 24 + ch[(k / 2 + bar) % 3]), t, 0.3, 0.05, Triangle), true); }
        self.next += s; self.beat += 1;
    }
    fn next(&mut self) -> [f32; 2] {
        let dt = 1. / self.rate;
        self.clock = self.clock.wrapping_add(1);
        if self.clock % 32 == 0 {
            while let Ok(o) = self.from.try_recv() { self.order(o); }
            if self.unduck > 0. { self.unduck -= 32. * dt; if self.unduck <= 0. && self.wants_music { self.music.to = 0.5; self.music.rate = 0.8; } }
            // a low-pass filter for the music, worked out afresh as it glides
            let w = (std::f64::consts::TAU * self.muffle.go(32. * dt) / self.rate).min(3.);
            let (a, c) = (w.sin() / (2. * 10f64.powf(1. / 20.)), w.cos());
            self.coef = ((1. - c) / 2. / (1. + a), (1. - c) / (1. + a), (1. - c) / 2. / (1. + a), -2. * c / (1. + a), (1. - a) / (1. + a));
        }
        if self.asleep { return [0.; 2]; }
        self.next -= dt;
        if self.next <= 0. { self.band(); }
        let (mut sfx, mut mus) = (0., 0.);
        for v in &mut self.voices {
            v.age += dt;
            if v.age < 0. { continue; }
            let t = &v.t;
            let u = (v.age / t.len).min(1.);
            let wave = match t.wave {
                Hiss(f) => { let x = self.r.next() * 2. - 1.; let w = std::f64::consts::TAU * f * dt; let (a, c) = (w.sin() / 2.24, w.cos()); let [x1, x2, y1, y2] = v.last; let y = ((1. + c) / 2. * (x - 2. * x1 + x2) + 2. * c * y1 - (1. - a) * y2) / (1. + a); v.last = [x, x1, y, y1]; y }
                w => { v.phase += dt * if t.bend > 0. { t.f * (t.bend / t.f).powf(u) } else { t.f }; v.phase -= v.phase.floor(); if w == Sine { (v.phase * std::f64::consts::TAU).sin() } else { let p = (v.phase + 0.25) % 1.; 1. - 4. * (p - 0.5).abs() } }
            };
            let g = if v.age < t.attack { t.vol * v.age / t.attack } else { t.vol * (0.0001 / t.vol.max(0.0002)).powf(((v.age - t.attack) / (t.len - t.attack)).min(1.)) };
            if v.music { mus += wave * g } else { sfx += wave * g }
        }
        self.voices.retain(|v| v.age < v.t.len);
        sfx *= self.sfx.go(dt); mus *= self.music.go(dt);
        let (c, [x1, x2, y1, y2]) = (self.coef, self.hist);
        let y = c.0 * mus + c.1 * x1 + c.2 * x2 - c.3 * y1 - c.4 * y2;
        self.hist = [mus, x1, y, y1]; mus = y;
        // a small garden-sized echo
        let dry = sfx + mus;
        let mut tail = [0.; 8];
        for i in 0..8 { let n = self.echo[i].len(); let v = self.echo[i][self.at % n]; self.damp[i] += (v - self.damp[i]) * 0.72; tail[i] = self.damp[i]; }
        let sum = tail.iter().sum::<f64>() / 4.;
        for i in 0..8 { let n = self.echo[i].len(); let back = 0.001f64.powf(ECHO[i] / 1.05); self.echo[i][self.at % n] = dry * 0.35 + (tail[i] - sum) * back; }
        self.at += 1;
        let wet = |k: usize| (0..8).map(|i| tail[i] * if (i >> k) & 1 == 0 { 1. } else { -1. }).sum::<f64>() * 0.15;
        let mut out = [dry + wet(0), dry + wet(1)];
        // evens out loud moments
        let loud = out[0].abs().max(out[1].abs()).max(1e-6);
        let over = (20. * loud.log10() + 16.).max(0.);
        let cut = if over < 30. { 0.8 * over * over / 60. } else { 0.8 * (over - 15.) };
        self.squeeze += (cut - self.squeeze) * (dt / if cut > self.squeeze { 0.003 } else { 0.25 });
        let g = 10f64.powf((2. - self.squeeze) / 20.);
        for o in &mut out { *o = (*o * g).clamp(-1., 1.); }
        out.map(|v| v as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Loudness of each second: (average, peak).
    fn listen(orders: Vec<Order>, secs: usize) -> Vec<(f64, f64)> {
        let (to, from) = channel();
        for o in orders { to.send(o).unwrap(); }
        let mut s = Synth::new(44100., from);
        (0..secs).map(|_| { let (mut e, mut m) = (0., 0f64); for _ in 0..44100 { let v = s.next()[0] as f64; assert!(v.is_finite()); e += v * v; m = m.max(v.abs()); } ((e / 44100.).sqrt(), m) }).collect()
    }
    #[test]
    fn music_is_as_loud_as_in_the_browser() {
        // 12 seconds of the first garden in the browser version average 0.037, and never pass 0.28
        let a = listen(vec![], 12);
        let mean = a.iter().map(|q| q.0).sum::<f64>() / 12.;
        println!("{mean:.4} {a:.3?}");
        assert!((0.028..0.048).contains(&mean));
        assert!(a.iter().all(|q| q.1 < 0.5));
    }
    #[test]
    fn every_tune_and_effect_plays_and_ends() {
        for w in 0..11 { let a = listen(vec![Order::World(w, w % 2 == 0), Order::Level(3)], 3); assert!(a.iter().any(|q| q.0 > 0.01), "tune {w}"); }
        let (to, from) = channel();
        let mut s = Sound { to, world: 3, hushed: false, synth: None, stream: None, gone: Default::default() };
        s.on(true, false); s.hush(true); s.hush(false); s.duck(1.); s.fire(); s.hit(5, true); s.tap(500.); s.chime(true); s.pop(3); for g in 0..11 { s.power(g); } s.skill(); s.firefly(); s.breath(); s.rise(4); s.sigh(); s.split(); s.echo(2); s.ride(); s.leave(); s.plip(3); s.whoosh(4); s.bang(2); s.lost(); s.boing(); s.crack(); s.hop(); s.finale();
        let mut synth = Synth::new(48000., from);
        let mut peak = 0f32;
        for _ in 0..48000 * 9 { let v = synth.next(); peak = peak.max(v[0].abs()); assert!(v[0].is_finite()); }
        assert!(peak > 0.1 && peak <= 1.);
        assert!((0..4800).all(|_| synth.next()[0].abs() < 1e-3), "it goes quiet again");
    }
}
