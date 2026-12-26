//! Which version this is, whether GitHub has a newer one, and fetching it. It all happens on threads of its own, so the game never waits.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where a person can download the game.
pub const PAGE: &str = "https://github.com/MoBeReal/mobe-bloomfall/releases";
/// The list of releases. Another one can be named while building, to try updates out with a server of one's own.
const LIST: &str = match option_env!("BLOOMFALL_RELEASES") { Some(s) => s, None => "https://api.github.com/repos/MoBeReal/mobe-bloomfall/releases?per_page=10" };
/// How the download for this kind of device ends.
const KIND: &str = if cfg!(target_os = "android") { "-android.apk" } else { "-windows-x64.exe" };
/// Whether releases have a download for this kind of device at all.
pub const HERE: bool = cfg!(any(windows, target_os = "android")) || option_env!("BLOOMFALL_RELEASES").is_some();
/// Nothing the game publishes comes near this many bytes.
const MOST: u64 = 300 << 20;
const AGAIN: Duration = Duration::from_secs(12 * 3600);

#[derive(Clone, Debug, PartialEq)]
pub struct Release { pub version: String, pub size: u64, url: String, sha: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub enum State {
    #[default] Unknown, Checking, /** GitHub could not be asked */ Silent, Newest, New(Release), /** and how much of it is here, from 0 to 1 */ Fetching(Release, f32),
    /** checked and ready to be put in place */ Fetched(Release, PathBuf), Failed(Release, String),
}
#[derive(Default)]
struct Inner { state: State, /** counts the fetches, so one that was called off can tell */ turn: u32 }
#[derive(Default)]
pub struct Update { inner: Arc<Mutex<Inner>>, asked: Option<Instant> }

impl Update {
    pub fn state(&self) -> State { self.inner.lock().unwrap().state.clone() }
    fn set(&self, s: State) { self.inner.lock().unwrap().state = s; }
    /// Asks GitHub for a newer version, but by itself only every twelve hours.
    pub fn look(&mut self, now: bool) {
        if !HERE || !now && self.asked.is_some_and(|t| t.elapsed() < AGAIN) || !matches!(self.state(), State::Unknown | State::Silent | State::Newest | State::New(_)) { return; }
        self.asked = Some(Instant::now());
        self.set(State::Checking);
        let inner = self.inner.clone();
        std::thread::spawn(move || {
            let s = match ask(LIST) { Ok(Some(r)) => State::New(r), Ok(None) => State::Newest, Err(_) => State::Silent };
            inner.lock().unwrap().state = s;
        });
    }
    /// Downloads the new version to a file at `to`.
    pub fn fetch(&mut self, to: PathBuf) {
        let mut i = self.inner.lock().unwrap();
        let (State::New(r) | State::Failed(r, _)) = i.state.clone() else { return };
        i.turn += 1;
        i.state = State::Fetching(r.clone(), 0.);
        let (turn, inner) = (i.turn, self.inner.clone());
        std::thread::spawn(move || {
            let done = download(&r, &to, |u| { let mut i = inner.lock().unwrap(); let on = i.turn == turn; if on { i.state = State::Fetching(r.clone(), u); } on });
            let mut i = inner.lock().unwrap();
            if i.turn != turn { return; }
            i.state = match done { Ok(()) => State::Fetched(r, to), Err(e) => { let _ = std::fs::remove_file(&to); State::Failed(r, e) } };
        });
    }
    /// Calls a download off, or forgets that one failed.
    pub fn stop(&mut self) {
        let mut i = self.inner.lock().unwrap();
        i.turn += 1;
        if let State::Fetching(r, _) | State::Failed(r, _) | State::Fetched(r, _) = i.state.clone() { i.state = State::New(r); }
    }
    /// The new version could not be put in place.
    pub fn failed(&mut self, why: &str) { if let State::New(r) | State::Fetched(r, _) = self.state() { self.set(State::Failed(r, why.into())); } }
}

/// 1.2.3 or v1.2.3, as numbers that can be compared.
fn number(s: &str) -> Option<[u32; 3]> {
    let mut p = s.strip_prefix('v').unwrap_or(s).split('.').map(|q| q.parse().ok());
    let n = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(n)
}

#[derive(Deserialize)]
struct Entry { tag_name: String, #[serde(default)] draft: bool, #[serde(default)] prerelease: bool, assets: Vec<Asset> }
#[derive(Deserialize)]
struct Asset { name: String, size: u64, #[serde(default)] digest: Option<String>, browser_download_url: String }

/// The newest release that is newer than `have` and has a download that ends in `kind`. The app and the .exe may be added at different times.
fn newest(list: &str, have: &str, kind: &str) -> Result<Option<Release>, String> {
    let all: Vec<Entry> = serde_json::from_str(list).map_err(|e| e.to_string())?;
    let have = number(have).ok_or("this version has no number")?;
    Ok(all.into_iter().filter(|e| !e.draft && !e.prerelease).filter_map(|e| {
        let n = number(&e.tag_name).filter(|n| *n > have)?;
        let a = e.assets.into_iter().find(|a| a.name.ends_with(kind) && a.size <= MOST)?;
        let sha = a.digest?.strip_prefix("sha256:")?.to_ascii_lowercase();
        Some((n, Release { version: n.map(|q| q.to_string()).join("."), size: a.size, url: a.browser_download_url, sha }))
    }).max_by_key(|q| q.0).map(|q| q.1))
}

fn agent() -> ureq::Agent {
    #[cfg(windows)] // Windows' own encryption and certificates
    let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    #[cfg(not(windows))]
    #[allow(deprecated)] // the smaller of the two, and all that GitHub needs
    let tls = ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider())).build();
    ureq::Agent::config_builder().tls_config(tls).https_only(option_env!("BLOOMFALL_RELEASES").is_none()).user_agent(concat!("Bloomfall/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(15))).timeout_recv_response(Some(Duration::from_secs(30))).timeout_recv_body(Some(Duration::from_secs(1800))).build().into()
}
fn ask(url: &str) -> Result<Option<Release>, String> {
    let mut r = agent().get(url).header("Accept", "application/vnd.github+json").call().map_err(|e| e.to_string())?;
    let text = r.body_mut().with_config().limit(4 << 20).read_to_string().map_err(|e| e.to_string())?;
    newest(&text, VERSION, KIND)
}

const LINE: &str = "The download broke off. Check your internet connection.";
/// `go` hears how far it is and says whether to go on.
fn download(r: &Release, to: &Path, go: impl Fn(f32) -> bool) -> Result<(), String> {
    let mut answer = agent().get(&r.url).call().map_err(|_| LINE)?;
    let mut from = answer.body_mut().with_config().limit(MOST).reader();
    let shut = |_| if cfg!(windows) { "Bloomfall can't write to the folder it is in." } else { "There is no room for the download." };
    let mut file = std::fs::File::create(to).map_err(shut)?;
    let (mut sum, mut have, mut buf) = (Sha256::new(), 0u64, vec![0; 1 << 16]);
    loop {
        let n = from.read(&mut buf).map_err(|_| LINE)?;
        if n == 0 { break; }
        sum.update(&buf[..n]); file.write_all(&buf[..n]).map_err(shut)?;
        have += n as u64;
        if !go((have as f64 / r.size.max(1) as f64).min(1.) as f32) { drop(file); let _ = std::fs::remove_file(to); return Err(String::new()); }
    }
    file.sync_all().map_err(shut)?;
    if have < r.size { return Err(LINE.into()); }
    // never put anything in place that isn't exactly what was published
    let sum: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if have != r.size || sum != r.sha { return Err("The download was damaged.".into()); }
    Ok(())
}

/// Where the download goes: next to the .exe it will replace, or in the app's own folder.
pub fn place() -> Option<PathBuf> {
    if cfg!(target_os = "android") { crate::save::Store::folder().map(|d| d.join("update.apk")) } else { std::env::current_exe().ok().map(|p| p.with_extension("new")) }
}

/// Puts the new .exe in place of the running one, which Windows allows to be renamed but not deleted, and starts it.
pub fn swap(new: &Path) -> Result<(), String> { let exe = std::env::current_exe().map_err(|e| e.to_string())?; trade(&exe, new, |p| std::process::Command::new(p).spawn().map(drop)) }
fn trade(exe: &Path, new: &Path, start: impl Fn(&Path) -> std::io::Result<()>) -> Result<(), String> {
    let old = exe.with_extension("old");
    let back = |e: std::io::Error| { let _ = std::fs::rename(&old, exe); format!("Windows didn't allow the change ({e}).") };
    std::fs::rename(exe, &old).map_err(|e| format!("Windows didn't allow the change ({e})."))?;
    std::fs::rename(new, exe).map_err(back)?;
    start(exe).map_err(back)
}
/// Removes what an update left behind, once the version before has closed.
pub fn tidy() {
    if cfg!(target_os = "android") { if let Some(p) = place() { let _ = std::fs::remove_file(p); } return; }
    let Ok(exe) = std::env::current_exe() else { return };
    let _ = std::fs::remove_file(exe.with_extension("new"));
    let old = exe.with_extension("old");
    if old.exists() { std::thread::spawn(move || for _ in 0..40 { if std::fs::remove_file(&old).is_ok() { break; } std::thread::sleep(Duration::from_millis(500)); }); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(tag: &str, more: &str, files: &[&str]) -> String {
        let a: Vec<String> = files.iter().map(|f| format!(r#"{{"name":"Bloomfall-{tag}{f}","size":5,"digest":"sha256:AB","browser_download_url":"https://x/{tag}{f}"}}"#)).collect();
        format!(r#"{{"tag_name":"{tag}"{more},"assets":[{}]}}"#, a.join(","))
    }
    #[test]
    fn versions_compare_as_numbers() {
        assert!(number("v0.1.10") > number("0.1.9") && number("1.0.0") > number("0.99.99"));
        for bad in ["", "v1", "1.2", "1.2.3.4", "1.2.x", "1.2.3-beta"] { assert_eq!(number(bad), None); }
    }
    #[test]
    fn the_newest_release_with_a_download_wins() {
        let list = format!("[{}]", [entry("v0.3.0", r#","draft":true"#, &["-android.apk"]), entry("v0.2.9", r#","prerelease":true"#, &["-android.apk"]), entry("v0.2.1", "", &["-windows-x64.exe"]), entry("v0.2.0", "", &["-windows-x64.exe", "-android.apk"]), entry("nightly", "", &["-android.apk"]), entry("v0.1.9", "", &["-android.apk"])].join(","));
        let find = |have, kind| newest(&list, have, kind).unwrap().map(|r| r.version);
        assert_eq!(find("0.1.2", "-windows-x64.exe").as_deref(), Some("0.2.1"));
        assert_eq!(find("0.1.2", "-android.apk").as_deref(), Some("0.2.0")); // 0.2.1 has no app yet
        assert_eq!(find("0.2.0", "-android.apk"), None);
        assert_eq!(find("0.2.1", "-windows-x64.exe"), None);
        assert_eq!(newest(&list, "0.1.2", "-android.apk").unwrap().unwrap().sha, "ab");
    }
    #[test]
    fn a_release_without_a_checksum_is_left_alone() {
        assert_eq!(newest(&format!("[{}]", entry("v9.0.0", "", &["-android.apk"]).replace("\"digest\":\"sha256:AB\",", "")), "0.1.2", "-android.apk"), Ok(None));
        assert!(newest("<html>", "0.1.2", "-android.apk").is_err());
    }
    #[test]
    #[ignore = "needs the internet"]
    fn github_answers() {
        let mut r = agent().get(LIST).call().unwrap();
        let text = r.body_mut().read_to_string().unwrap();
        let new = newest(&text, "0.0.9", "-windows-x64.exe").unwrap().unwrap();
        let to = std::env::temp_dir().join("bloomfall-download-test");
        download(&new, &to, |_| true).unwrap();
        assert_eq!(std::fs::metadata(&to).unwrap().len(), new.size);
        std::fs::remove_file(to).unwrap();
    }
    #[test]
    fn a_failed_swap_puts_the_old_game_back() {
        let d = std::env::temp_dir().join("bloomfall-update-test");
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        let (exe, new) = (d.join("game.exe"), d.join("game.new"));
        let read = || std::fs::read_to_string(&exe).unwrap();
        std::fs::write(&exe, "old").unwrap();
        assert!(trade(&exe, &new, |_| Ok(())).is_err()); assert_eq!(read(), "old"); // nothing was downloaded
        std::fs::write(&new, "new").unwrap();
        assert!(trade(&exe, &new, |_| Err(std::io::ErrorKind::PermissionDenied.into())).is_err()); assert_eq!(read(), "old"); // it won't start
        std::fs::write(&new, "new").unwrap();
        assert!(trade(&exe, &new, |_| Ok(())).is_ok()); assert_eq!(read(), "new");
    }
}
