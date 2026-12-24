// Small settings file in the user's profile, start with Windows, and the calendar download.
use serde_json::{Map, Value};
use std::io::Read;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};
use windows::core::{w, HSTRING};
use windows::Win32::System::Registry::*;

pub struct Store { path: PathBuf, data: Mutex<Map<String, Value>> }

/// Loaded before any window opens, because pages ask for it straight away.
pub fn load(id: &str) -> Store {
    let path = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join(id).join("store.json");
    let data = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    Store { path, data: Mutex::new(data) }
}
impl Store {
    pub fn get(&self, k: &str) -> Option<Value> { self.data.lock().unwrap().get(k).cloned() }
    pub fn quiet(&self, k: &str, v: Value) { let mut d = self.data.lock().unwrap(); d.insert(k.into(), v); let _ = self.write(&d); }
    // Write beside, then swap, so a crash never leaves half a file.
    fn write(&self, d: &Map<String, Value>) -> std::io::Result<()> {
        let tmp = self.path.with_extension("tmp");
        if let Some(p) = self.path.parent() { std::fs::create_dir_all(p)?; }
        std::fs::write(&tmp, serde_json::to_vec_pretty(d)?)?;
        std::fs::rename(&tmp, &self.path)
    }
    pub fn pref(&self, k: &str) -> Option<Value> { self.data.lock().unwrap().get("prefs")?.get(k).cloned() } }

#[tauri::command]
pub fn store_all(s: State<Store>) -> Map<String, Value> { s.data.lock().unwrap().clone() }
#[tauri::command]
pub fn store_set(app: AppHandle, s: State<Store>, key: String, value: Value) -> Result<(), String> {
    let mut d = s.data.lock().unwrap();
    d.insert(key.clone(), value.clone());
    s.write(&d).map_err(|e| e.to_string())?;
    drop(d);
    if key == "prefs" { crate::place(&app, true); }
    app.emit("store", serde_json::json!({ "key": key, "value": value })).map_err(|e| e.to_string())
}

const RUN: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
#[tauri::command]
pub fn autostart(on: bool) -> Result<(), String> {
    let r = unsafe {
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let v = HSTRING::from(format!("\"{}\"", exe.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Keyledge"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2)
        } else { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Keyledge")) }
    };
    if r.0 == 0 || (!on && r.0 == 2) { Ok(()) } else { Err(format!("Windows error {}", r.0)) }
}

/// Downloads with the encryption and certificates built into Windows.
pub fn web() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(20))).tls_config(tls).build().into()
}
#[tauri::command(async)]
pub fn calendar(url: String) -> Result<String, String> {
    let u = url.trim().replacen("webcal://", "https://", 1);
    if !u.starts_with("https://") { return Err("The link must start with https:// or webcal://".into()); }
    let agent = web();
    // The link itself is private, so errors never repeat it.
    let mut r = agent.get(&u).call().map_err(|e| match e { ureq::Error::StatusCode(c) => format!("The calendar answered with error {c}"), _ => "Could not reach the calendar".to_string() })?;
    let mut s = String::new();
    r.body_mut().as_reader().take(20_000_000).read_to_string(&mut s).map_err(|_| "Could not read the calendar".to_string())?;
    if s.contains("BEGIN:VCALENDAR") { Ok(s) } else { Err("That link is not a calendar feed".into()) }
}
