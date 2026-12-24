// The sticky board: clipboard in and out, and its own copies of things dropped from other apps.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::core::w;
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::*;

fn dir(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("board");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}
fn fresh(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let clean: String = name.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c }).take(120).collect();
    let clean = clean.trim_matches([' ', '.']);
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_micros()).unwrap_or(0);
    // Its own folder keeps the original file name when it is dragged out again.
    let d = dir(app)?.join(n.to_string());
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join(if clean.is_empty() { "file" } else { clean }))
}
const IMAGES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
fn is_image(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| IMAGES.contains(&e.to_lowercase().as_str())) }
fn card(p: &Path) -> serde_json::Value {
    serde_json::json!({ "k": if is_image(p) { "img" } else { "file" }, "path": p, "name": p.file_name().map(|n| n.to_string_lossy()) })
}

#[tauri::command]
pub fn board_save(app: AppHandle, req: tauri::ipc::Request<'_>) -> Result<serde_json::Value, String> {
    let tauri::ipc::InvokeBody::Raw(b) = req.body() else { return Err("No data".into()) };
    let name = req.headers().get("name").and_then(|h| h.to_str().ok()).unwrap_or("file");
    // The page sends the name as hex, because headers only take plain letters.
    let bytes: Vec<u8> = (0..name.len() / 2).filter_map(|i| u8::from_str_radix(name.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
    let p = fresh(&app, &String::from_utf8_lossy(&bytes))?;
    std::fs::write(&p, b).map_err(|e| e.to_string())?;
    Ok(card(&p))
}
/// An image dragged from a web page that only gave us its address.
#[tauri::command(async)]
pub fn board_fetch(app: AppHandle, url: String) -> Result<serde_json::Value, String> {
    if !url.starts_with("https://") { return Err("Not a secure link".into()); }
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(20))).build().into();
    let mut r = agent.get(&url).call().map_err(|_| "Could not get the image")?;
    let mut b = Vec::new();
    r.body_mut().as_reader().take(40_000_000).read_to_end(&mut b).map_err(|e| e.to_string())?;
    let kind = image::guess_format(&b).map_err(|_| "That is not an image")?;
    let p = fresh(&app, &format!("image.{}", kind.extensions_str().first().unwrap_or(&"png")))?;
    std::fs::write(&p, b).map_err(|e| e.to_string())?;
    Ok(card(&p))
}
/// Whatever is on the clipboard, as cards.
#[tauri::command(async)]
pub fn board_paste(app: AppHandle) -> Result<Vec<serde_json::Value>, String> { grab(&app) }

fn grab(app: &AppHandle) -> Result<Vec<serde_json::Value>, String> {
    let mut c = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    if let Ok(f) = c.get().file_list() { if !f.is_empty() { return Ok(f.iter().map(|p| card(p)).collect()); } }
    if let Ok(t) = c.get_text() { if !t.trim().is_empty() { return Ok(vec![serde_json::json!({ "k": "text", "text": t })]); } }
    let i = c.get_image().map_err(|_| "The clipboard is empty")?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (i.width, i.height, &i.bytes[..]).hash(&mut h);
    let p = fresh(app, "Picture.png")?;
    image::save_buffer(&p, &i.bytes, i.width as u32, i.height as u32, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
    let mut c = card(&p);
    c["h"] = format!("{:x}", h.finish()).into();
    Ok(vec![c])
}

/// The clipboard change that we made ourselves, so clicking a card does not save it again.
static OURS: AtomicU32 = AtomicU32::new(0);

/// Apps such as password managers mark what must not be recorded. Windows' own history follows the same marks.
fn private() -> bool {
    unsafe {
        let has = |n| IsClipboardFormatAvailable(RegisterClipboardFormatW(n)).is_ok();
        if has(w!("ExcludeClipboardContentFromMonitorProcessing")) || has(w!("Clipboard Viewer Ignore")) { return true; }
        let f = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        if IsClipboardFormatAvailable(f).is_err() { return false; }
        // Marked, so only record it when the mark can be read and clearly allows it.
        if OpenClipboard(None).is_err() { return true; }
        let ok = GetClipboardData(f).ok().and_then(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u32; if p.is_null() || GlobalSize(g) < 4 { return None; } let v = p.read_unaligned(); let _ = GlobalUnlock(g); Some(v) });
        let _ = CloseClipboard();
        ok.unwrap_or(0) == 0
    }
}
/// Everything copied in any app becomes a card. Windows tells us, nothing is polled.
pub fn listen(app: AppHandle) {
    std::thread::spawn(move || unsafe {
        let Ok(win) = CreateWindowExW(Default::default(), w!("STATIC"), w!("KeyledgeClipboard"), Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None) else { return crate::log("clipboard window failed") };
        if AddClipboardFormatListener(win).is_err() { return crate::log("clipboard listener failed"); }
        let (mut m, mut seen) = (MSG::default(), 0);
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message != WM_CLIPBOARDUPDATE { DispatchMessageW(&m); continue; }
            // Many apps write in several steps, so wait until the clipboard is quiet.
            let mut now = GetClipboardSequenceNumber();
            loop { std::thread::sleep(Duration::from_millis(120)); let n = GetClipboardSequenceNumber(); if n == now { break; } now = n; }
            if now == seen { continue; }
            seen = now;
            if OURS.load(Relaxed) == now || app.state::<crate::store::Store>().pref("clips").is_some_and(|v| v == false) || private() { continue; }
            for i in 0..4 {
                match grab(&app) {
                    // Another app may still hold the clipboard.
                    Err(_) if i < 3 => std::thread::sleep(Duration::from_millis(80)),
                    Err(_) => {}
                    Ok(c) => { let _ = app.emit("clip", c); break; }
                }
            }
        }
    });
}
fn clips(app: &AppHandle) -> Result<PathBuf, String> { Ok(dir(app)?.join("copied.json")) }
#[tauri::command]
pub fn clips_load(app: AppHandle) -> serde_json::Value { clips(&app).ok().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(serde_json::json!([])) }
#[tauri::command(async)]
pub fn clips_save(app: AppHandle, items: serde_json::Value) -> Result<(), String> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock();
    let p = clips(&app)?;
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, items.to_string()).and_then(|_| std::fs::rename(&tmp, &p)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn board_copy(text: Option<String>, path: Option<PathBuf>) -> Result<(), String> {
    let r = put(text, path);
    OURS.store(unsafe { GetClipboardSequenceNumber() }, Relaxed);
    r
}
fn put(text: Option<String>, path: Option<PathBuf>) -> Result<(), String> {
    let mut c = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    if let Some(t) = text { return c.set_text(t).map_err(|e| e.to_string()); }
    let p = path.ok_or("Nothing to copy")?;
    if !p.exists() { return Err("The file was moved or deleted".into()); }
    if is_image(&p) {
        if let Ok(i) = image::open(&p) {
            let i = i.to_rgba8();
            return c.set_image(arboard::ImageData { width: i.width() as usize, height: i.height() as usize, bytes: i.into_raw().into() }).map_err(|e| e.to_string());
        }
    }
    c.set().file_list(&[p]).map_err(|e| e.to_string())
}
/// Deletes a board copy. Files that only live elsewhere are never touched.
#[tauri::command]
pub fn board_forget(app: AppHandle, path: PathBuf) -> Result<(), String> {
    let (root, p) = (dir(&app)?.canonicalize().map_err(|e| e.to_string())?, path.canonicalize().map_err(|e| e.to_string())?);
    let Some(own) = p.parent() else { return Ok(()) };
    if own.parent() == Some(root.as_path()) { std::fs::remove_file(&p).map_err(|e| e.to_string())?; let _ = std::fs::remove_dir(own); }
    Ok(())
}
/// The board only takes the keyboard while something is being typed in it.
#[tauri::command]
pub fn typing(win: WebviewWindow, on: bool) { let _ = win.set_focusable(on); if on { let _ = win.set_focus(); } }
