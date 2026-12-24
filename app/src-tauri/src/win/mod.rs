// Everything that talks to Windows. The Mac folder has the same functions.
pub mod apps;
pub mod audio;
pub mod input;
pub mod media;
pub mod power;
pub mod shell;
pub mod watch;

use crate::Area;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The start of every global shortcut, for menus.
pub const KEYS: &str = "Ctrl+Alt+";

pub fn hwnd(w: &WebviewWindow) -> HWND { HWND(w.hwnd().map(|h| h.0).unwrap_or(std::ptr::null_mut())) }

/// Outside this region the window does not exist for the mouse, so clicks reach whatever is below.
pub fn set_region(w: &WebviewWindow, areas: &[Area]) {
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

/// Floating windows: never in the taskbar, never taking the keyboard.
pub fn float(w: &WebviewWindow) {
    unsafe { let x = GetWindowLongPtrW(hwnd(w), GWL_EXSTYLE); SetWindowLongPtrW(hwnd(w), GWL_EXSTYLE, x | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize); }
}
pub fn ready(_: &AppHandle) {}
pub fn front(_: &WebviewWindow) {}
pub fn lock() -> Result<(), String> { unsafe { windows::Win32::System::Shutdown::LockWorkStation().map_err(|e| e.to_string()) } }
pub fn typing(win: &WebviewWindow, on: bool) { let _ = win.set_focusable(on); if on { let _ = win.set_focus(); } }
/// Gives a normal window's title bar the same colour as the page under it.
pub fn tint(win: &WebviewWindow, dark: bool) {
    use windows::Win32::Graphics::Dwm::*;
    let (back, text) = if dark { (0x1a1817u32, 0xf5f4f4u32) } else { (0xebe8e6, 0x141312) };
    unsafe {
        let on = dark as i32;
        let _ = DwmSetWindowAttribute(hwnd(win), DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as _, 4);
        for (k, v) in [(DWMWA_CAPTION_COLOR, back), (DWMWA_TEXT_COLOR, text), (DWMWA_BORDER_COLOR, back)] { let _ = DwmSetWindowAttribute(hwnd(win), k, &v as *const _ as _, 4); }
    }
}
/// Two copies would fight over the notch, the hotkeys and the shared WebView2 process.
pub fn already_running() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    unsafe { windows::Win32::System::Threading::CreateMutexW(None, false, w!("Local\\keyledge-one-copy")).is_ok_and(|_| GetLastError() == ERROR_ALREADY_EXISTS) }
}


const RUN: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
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

pub fn settings_dir() -> std::path::PathBuf { std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir) }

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
                match crate::board::grab(&app) {
                    // Another app may still hold the clipboard.
                    Err(_) if i < 3 => std::thread::sleep(Duration::from_millis(80)),
                    Err(_) => {}
                    Ok(c) => { let _ = app.emit("clip", c); break; }
                }
            }
        }
    });
}
pub fn clip_ours() { OURS.store(unsafe { GetClipboardSequenceNumber() }, Relaxed); }
