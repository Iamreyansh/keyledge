// Stage 2 technical test: a real notch and deck on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod apps;
mod audio;
mod board;
mod input;
mod media;
mod power;
mod shell;
mod store;
mod watch;

use std::io::Write;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Default, serde::Deserialize)]
pub struct Area { x: f64, y: f64, w: f64, h: f64, #[serde(default)] r: f64 }

/// Where the notch accepts the mouse. `catching` widens it while something is being dragged close by.
#[derive(Default)]
pub struct Hit { notch: Mutex<Area>, catching: Mutex<bool>, deck: Mutex<Area> }

pub const CATCH: Area = Area { x: 210.0, y: 0.0, w: 360.0, h: 120.0, r: 0.0 };

pub fn hwnd(w: &WebviewWindow) -> HWND { HWND(w.hwnd().map(|h| h.0).unwrap_or(std::ptr::null_mut())) }

/// Outside this region the window does not exist for the mouse, so clicks reach whatever is below.
fn set_region(w: &WebviewWindow, areas: &[Area]) {
    let s = w.scale_factor().unwrap_or(1.0);
    unsafe {
        let all = CreateRectRgn(0, 0, 0, 0);
        for a in areas.iter().filter(|a| a.w > 0.0 && a.h > 0.0) {
            let (x1, y1, x2, y2, d) = ((a.x * s).floor() as i32, (a.y * s).floor() as i32, ((a.x + a.w) * s).ceil() as i32, ((a.y + a.h) * s).ceil() as i32, (a.r * 2.0 * s) as i32);
            let r = if d > 0 { CreateRoundRectRgn(x1, y1, x2 + 1, y2 + 1, d, d) } else { CreateRectRgn(x1, y1, x2, y2) };
            CombineRgn(Some(all), Some(all), Some(r), RGN_OR);
            let _ = DeleteObject(r.into());
        }
        // Windows owns the region after a successful call.
        if SetWindowRgn(hwnd(w), Some(all), false) == 0 { let _ = DeleteObject(all.into()); }
    }
}

pub fn refresh_notch(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let hit = app2.state::<Hit>();
        let mut areas = vec![*hit.notch.lock().unwrap()];
        if *hit.catching.lock().unwrap() { areas.push(CATCH); }
        if let Some(w) = app2.get_webview_window("notch") { set_region(&w, &areas); }
    });
}

#[tauri::command]
fn hit_area(win: WebviewWindow, hit: State<Hit>, area: Area) {
    if win.label() == "notch" { *hit.notch.lock().unwrap() = area; refresh_notch(win.app_handle()); }
    else { if win.label() == "deck" && area.w > 0.0 { *hit.deck.lock().unwrap() = area; } let w = win.clone(); let _ = win.app_handle().run_on_main_thread(move || set_region(&w, &[area])); }
}
#[tauri::command]
fn media_cmd(tx: State<media::Tx>, cmd: String, pos: Option<f64>) { let _ = tx.0.send(media::Msg::Cmd(cmd, pos.unwrap_or(0.0))); }
#[tauri::command]
fn volume(tx: State<audio::Tx>, value: f32) { let _ = tx.0.send(audio::Msg::Volume(value)); }
#[tauri::command]
fn mic(tx: State<audio::Tx>) { let _ = tx.0.send(audio::Msg::Mic); }
/// A window that loads late asks for the current state again.
#[tauri::command]
fn hello(a: State<audio::Tx>, m: State<media::Tx>) { let _ = a.0.send(audio::Msg::Report); let _ = m.0.send(media::Msg::Refresh); }
#[tauri::command(async)]
fn act(kind: String, value: String) -> Result<(), String> {
    match kind.as_str() { "open" => shell::open(&value), "keys" => input::keys(&value), "text" => { input::text(&value); Ok(()) } "lock" => unsafe { windows::Win32::System::Shutdown::LockWorkStation().map_err(|e| e.to_string()) }, _ => Err(format!("Unknown action {kind}")) }
}
#[tauri::command(async)]
fn thumb(path: String) -> Result<String, String> { shell::thumb(&path) }
#[tauri::command]
fn drag_out(win: WebviewWindow, path: String, icon: String) -> Result<(), String> {
    use base64::Engine;
    let img = base64::engine::general_purpose::STANDARD.decode(icon.split(',').last().unwrap_or("")).map_err(|e| e.to_string())?;
    let (app, w) = (win.app_handle().clone(), win.clone());
    let p = path.clone();
    app.clone().run_on_main_thread(move || {
        let _ = drag::start_drag(&w, drag::DragItem::Files(vec![p.into()]), drag::Image::Raw(img), move |r, _| {
            let _ = app.emit("drag-out", serde_json::json!({ "path": path, "ok": matches!(r, drag::DragResult::Dropped) }));
        }, Default::default());
    }).map_err(|e| e.to_string())
}
#[tauri::command]
fn drag_window(win: WebviewWindow) { let _ = win.start_dragging(); }
#[tauri::command]
fn note(line: String) { if std::env::var_os("KEYLEDGE_LOG").is_some() { log(&line); } }

pub fn log(line: &str) {
    let p = std::env::temp_dir().join("keyledge.log");
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > 1_000_000) { let _ = std::fs::remove_file(&p); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{line}"); }
}

/// Opens the deck centred on the cursor, kept inside that monitor.
pub fn summon(app: &AppHandle) {
    let Some(w) = app.get_webview_window("deck") else { return };
    let Ok(c) = app.cursor_position() else { return };
    // Only the visible part of the window counts.
    let (a, k) = (*app.state::<Hit>().deck.lock().unwrap(), w.scale_factor().unwrap_or(1.0));
    let (sw, sh) = ((a.x * 2.0 + a.w.max(100.0)) * k, (a.y * 2.0 + a.h.max(100.0)) * k);
    let (mut x, mut y) = (c.x - sw / 2.0, c.y - sh / 2.0);
    if let Ok(Some(m)) = app.monitor_from_point(c.x, c.y) {
        let a = m.work_area();
        let (l, t) = (a.position.x as f64, a.position.y as f64);
        x = x.clamp(l, (l + a.size.width as f64 - sw).max(l));
        y = y.clamp(t, (t + a.size.height as f64 - sh).max(t));
    }
    let s = w.scale_factor().unwrap_or(1.0);
    // The page answers with "moved" so the window never jumps while the deck is visible.
    let _ = app.emit("summon", serde_json::json!({ "x": x, "y": y, "cx": (c.x - x) / s, "cy": (c.y - y) / s }));
}
#[tauri::command]
fn place_deck(app: AppHandle, x: f64, y: f64) { if let Some(w) = app.get_webview_window("deck") { let _ = w.set_position(PhysicalPosition::new(x as i32, y as i32)); } }

#[tauri::command(async)]
fn welcome(app: AppHandle) { open(&app, "welcome", "Welcome", "welcome.html", 720.0, 620.0); }
#[tauri::command]
fn close_me(win: WebviewWindow) { let _ = win.close(); }
/// Gives a normal window's title bar the same colour as the page under it.
#[tauri::command]
fn tint(win: WebviewWindow, dark: bool) {
    use windows::Win32::Graphics::Dwm::*;
    let (back, text) = if dark { (0x1a1817u32, 0xf5f4f4u32) } else { (0xebe8e6, 0x141312) };
    unsafe {
        let on = dark as i32;
        let _ = DwmSetWindowAttribute(hwnd(&win), DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as _, 4);
        for (k, v) in [(DWMWA_CAPTION_COLOR, back), (DWMWA_TEXT_COLOR, text), (DWMWA_BORDER_COLOR, back)] { let _ = DwmSetWindowAttribute(hwnd(&win), k, &v as *const _ as _, 4); }
    }
}
#[tauri::command(async)]
fn settings(app: AppHandle) { open(&app, "settings", "Settings", "settings.html", 620.0, 760.0); }
/// The deck changed shape: hold the edge nearest the side of the screen it sits on, and stay on screen.
#[tauri::command]
fn refit(win: WebviewWindow, w: f64, h: f64, ow: f64, oh: f64) {
    let (Ok(o), Ok(k)) = (win.outer_position(), win.scale_factor()) else { return };
    let (left, top) = (o.x as f64 + 28.0 * k, o.y as f64 + 27.0 * k);
    let Ok(Some(m)) = win.app_handle().monitor_from_point(left + ow * k / 2.0, top + oh * k / 2.0).map(|m| m.or(win.primary_monitor().ok().flatten())) else { return };
    let a = m.work_area();
    let go = |at: f64, old: f64, new: f64, start: f64, len: f64| {
        let at = if at + old / 2.0 > start + len / 2.0 { at + old - new } else { at };
        at.min(start + len - new - 8.0).max(start + 8.0)
    };
    let x = go(left, ow * k, w * k, a.position.x as f64, a.size.width as f64);
    let y = go(top, oh * k, h * k, a.position.y as f64, a.size.height as f64);
    let _ = win.set_position(PhysicalPosition::new((x - 28.0 * k).round() as i32, (y - 27.0 * k).round() as i32));
}
#[tauri::command(async)]
fn editor(app: AppHandle, sel: String) { let _ = app.emit("select", &sel); open(&app, "editor", "Edit deck", &format!("editor.html#{sel}"), 1120.0, 760.0); }

fn open(app: &AppHandle, label: &str, title: &str, url: &str, w: f64, h: f64) {
    if let Some(w) = app.get_webview_window(label) { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); return; }
    // Same browser arguments as the other windows, or WebView2 refuses to open it.
    let r = tauri::WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::App(url.into())).title(title).inner_size(w, h).min_inner_size(440.0, 420.0).center()
        .additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --renderer-process-limit=1").build();
    if let Err(e) = r { log(&format!("{label}: {e}")); }
}

/// The monitor the notch belongs on: the main one, or the one with the cursor.
fn home(app: &AppHandle) -> Option<tauri::Monitor> {
    if app.state::<store::Store>().pref("screen").is_some_and(|v| v == "cursor") {
        if let Ok(c) = app.cursor_position() { if let Ok(Some(m)) = app.monitor_from_point(c.x, c.y) { return Some(m); } }
    }
    app.primary_monitor().ok().flatten()
}
pub static MOVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Remembers where the user put the deck and the board.
pub fn remember(app: &AppHandle) {
    if !MOVED.swap(false, std::sync::atomic::Ordering::Relaxed) { return; }
    let at = |l| app.get_webview_window(l).and_then(|w| w.outer_position().ok()).map(|p| [p.x, p.y]);
    app.state::<store::Store>().quiet("pos", serde_json::json!({ "deck": at("deck"), "board": at("board") }));
}
static PLACED: Mutex<(i32, i32, u32, u32, u64)> = Mutex::new((i32::MIN, 0, 0, 0, 0));

/// Moves the notch when its monitor changed. The deck keeps the place the user gave it unless it fell off screen.
pub fn place(app: &AppHandle, force: bool) {
    let Some(m) = home(app) else { return };
    let now = (m.position().x, m.position().y, m.size().width, m.size().height, (m.scale_factor() * 1000.0) as u64);
    let first = { let mut p = PLACED.lock().unwrap(); if *p == now && !force { return; } let f = p.0 == i32::MIN; *p = now; f };
    let (p, z, s) = (m.position(), m.size(), m.scale_factor());
    if let Some(w) = app.get_webview_window("notch") { let _ = w.set_position(PhysicalPosition::new(p.x + (z.width as i32 - (780.0 * s) as i32) / 2, p.y)); }
    refresh_notch(app);
    let spots = app.state::<store::Store>().get("pos");
    let on_screen = |x: f64, y: f64| matches!(app.monitor_from_point(x + 80.0, y + 45.0), Ok(Some(_)));
    let spot = |l: &str| { let v = spots.as_ref()?.get(l)?; let (x, y) = (v.get(0)?.as_f64()?, v.get(1)?.as_f64()?); on_screen(x, y).then_some((x as i32, y as i32)) };
    let (left, top) = (p.x + (6.0 * s) as i32, p.y + (90.0 * s) as i32);
    let right = p.x + z.width as i32 - (276.0 * s) as i32;
    for (l, home) in [("deck", (right, p.y + ((z.height as f64 - 760.0 * s) / 2.0).max(40.0) as i32)), ("board", (left, top))] {
        let Some(w) = app.get_webview_window(l) else { continue };
        let lost = w.outer_position().is_ok_and(|o| !on_screen(o.x as f64, o.y as f64));
        if first || lost { let (x, y) = spot(l).unwrap_or(home); let _ = w.set_position(PhysicalPosition::new(x, y)); }
    }
}

/// Two copies would fight over the notch, the hotkeys and the shared WebView2 process.
fn already_running() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    unsafe { windows::Win32::System::Threading::CreateMutexW(None, false, w!("Local\\keyledge-one-copy")).is_ok_and(|_| GetLastError() == ERROR_ALREADY_EXISTS) }
}

fn main() {
    if already_running() { return; }
    std::panic::set_hook(Box::new(|i| log(&format!("PANIC {i}"))));
    let ctx = tauri::generate_context!();
    let saved = store::load(&ctx.config().identifier);
    tauri::Builder::default()
        .manage(saved)
        .manage(Hit::default())
        .invoke_handler(tauri::generate_handler![hit_area, media_cmd, volume, mic, hello, act, thumb, drag_out, drag_window, note, place_deck, watch::cover_now, power::battery, store::store_all, store::store_set, store::autostart, store::calendar, settings, editor, refit, welcome, tint, close_me, shell::recent, apps::apps, board::board_save, board::board_fetch, board::board_paste, board::board_copy, board::board_forget, board::typing, board::clips_load, board::clips_save])
        .setup(|app| {
            let h = app.handle().clone();
            for l in ["notch", "deck", "board"] {
                let w = app.get_webview_window(l).unwrap();
                set_region(&w, &[]);
                unsafe { let x = GetWindowLongPtrW(hwnd(&w), GWL_EXSTYLE); SetWindowLongPtrW(hwnd(&w), GWL_EXSTYLE, x | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize); }
            }
            place(&h, true);
            power::start(h.clone());
            app.manage(media::start(h.clone()));
            app.manage(audio::start(h.clone()));
            watch::start(h.clone());
            board::listen(h.clone());
            use tauri::menu::{Menu, MenuItem};
            let menu = Menu::with_items(app, &[&MenuItem::with_id(app, "deck", "Show or hide deck (Ctrl+Alt+D)", true, None::<&str>)?, &MenuItem::with_id(app, "board", "Show or hide board (Ctrl+Alt+B)", true, None::<&str>)?, &MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?, &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?])?;
            tauri::tray::TrayIconBuilder::new().icon(app.default_window_icon().unwrap().clone()).tooltip("Keyledge").menu(&menu)
                .on_menu_event(|a, e| match e.id().as_ref() { "quit" => a.exit(0), "board" => { let _ = a.emit("board", "toggle"); } "settings" => { let a = a.clone(); std::thread::spawn(move || settings(a)); } _ => summon(a) }).build(app)?;
            Ok(())
        })
        .on_window_event(|w, e| if let tauri::WindowEvent::ScaleFactorChanged { .. } = e { if w.label() == "notch" { place(w.app_handle(), true); } } else if let tauri::WindowEvent::Moved(_) = e { if w.label() == "deck" || w.label() == "board" { MOVED.store(true, std::sync::atomic::Ordering::Relaxed); } })
        .run(ctx)
        .expect("could not start");
}
