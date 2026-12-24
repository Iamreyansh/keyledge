// Notices maximised and fullscreen windows, global hotkeys, and drags coming near the notch.
use super::hwnd;
use crate::{log, refresh_notch, Hit, CATCH};
use std::cell::RefCell;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

struct Ctx { app: AppHandle, state: &'static str, down: Option<POINT>, tick: u32 }
thread_local!(static C: RefCell<Option<Ctx>> = const { RefCell::new(None) });

fn cover(app: &AppHandle) -> Option<&'static str> {
    unsafe {
        let f = GetForegroundWindow();
        if f.is_invalid() { return None; }
        let mine = app.get_webview_window("notch")?;
        let mut name = [0u16; 64];
        let n = GetClassNameW(f, &mut name) as usize;
        let cls = String::from_utf16_lossy(&name[..n]);
        if matches!(cls.as_str(), "Progman" | "WorkerW") { return Some("none"); }
        // Taskbar, Alt+Tab, Start and our own windows do not change anything.
        if matches!(cls.as_str(), "Shell_TrayWnd" | "XamlExplorerHostIslandWindow" | "Windows.UI.Core.CoreWindow") || f == hwnd(&mine) { return None; }
        let mon = MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST);
        if mon != MonitorFromWindow(hwnd(&mine), MONITOR_DEFAULTTONEAREST) { return Some("none"); }
        let (mut r, mut mi) = (RECT::default(), MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() });
        GetWindowRect(f, &mut r).ok()?;
        let _ = GetMonitorInfoW(mon, &mut mi);
        let m = mi.rcMonitor;
        let has_title = GetWindowLongPtrW(f, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        if r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom && !(IsZoomed(f).as_bool() && has_title) { return Some("full"); }
        Some(if IsZoomed(f).as_bool() { "max" } else { "none" })
    }
}

fn check() {
    C.with_borrow_mut(|c| if let Some(c) = c { if let Some(s) = cover(&c.app) { if s != c.state { c.state = s; let _ = c.app.emit("cover", s); } } });
}
unsafe extern "system" fn on_event(_: HWINEVENTHOOK, ev: u32, h: HWND, obj: i32, _: i32, _: u32, _: u32) {
    if ev == EVENT_OBJECT_LOCATIONCHANGE && (obj != OBJID_WINDOW.0 || h != GetForegroundWindow()) { return; }
    if ev == EVENT_SYSTEM_FOREGROUND { stay_on_top(); }
    check();
}
/// Another always-on-top window may have covered us, so step back in front without taking focus.
fn stay_on_top() {
    C.with_borrow(|c| if let Some(c) = c { for l in ["board", "deck", "notch"] { if let Some(w) = c.app.get_webview_window(l) {
        unsafe { let _ = SetWindowPos(hwnd(&w), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); }
    } } });
}

/// While the mouse button is held near the notch, accept drops in a larger area.
fn drag_near() {
    C.with_borrow_mut(|c| if let Some(c) = c { unsafe {
        let held = GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0;
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let near = if held {
            let s = *c.down.get_or_insert(p);
            let moved = (s.x - p.x).abs() + (s.y - p.y).abs() > 24;
            c.app.get_webview_window("notch").is_some_and(|w| {
                let (o, k) = (w.outer_position().unwrap_or_default(), w.scale_factor().unwrap_or(1.0));
                let (x, y) = ((p.x - o.x) as f64 / k, (p.y - o.y) as f64 / k);
                moved && x > CATCH.x - 60.0 && x < CATCH.x + CATCH.w + 60.0 && y > -20.0 && y < CATCH.h + 90.0
            })
        } else { c.down = None; false };
        // Twice a second: follow the cursor to another monitor, or notice one being unplugged.
        c.tick += 1;
        if c.tick % 10 == 0 && !held { crate::place(&c.app, false); crate::remember(&c.app); }
        let hit = c.app.state::<Hit>();
        let was = std::mem::replace(&mut *hit.catching.lock().unwrap(), near);
        if was != near { refresh_notch(&c.app); }
    } });
}
unsafe extern "system" fn on_timer(_: HWND, _: u32, _: usize, _: u32) { drag_near(); }

pub fn start(app: AppHandle) {
    std::thread::spawn(move || unsafe {
        C.with_borrow_mut(|c| *c = Some(Ctx { app: app.clone(), state: "", down: None, tick: 0 }));
        let fl = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        for (a, b) in [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND), (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE)] { SetWinEventHook(a, b, None, Some(on_event), 0, 0, fl); }
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        for (i, k) in [(1, 'D'), (2, 'N'), (3, 'B'), (4, 'V')] { if RegisterHotKey(None, i, mods, k as u32).is_err() { log(&format!("hotkey Ctrl+Alt+{k} is taken")); } }
        SetTimer(None, 0, 50, Some(on_timer));
        check();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_HOTKEY && m.wParam == WPARAM(1) { crate::summon(&app); }
            if m.message == WM_HOTKEY && m.wParam == WPARAM(2) { let _ = app.emit("toggle-notch", ()); }
            if m.message == WM_HOTKEY && m.wParam == WPARAM(3) { let _ = app.emit("board", "toggle"); }
            if m.message == WM_HOTKEY && m.wParam == WPARAM(4) { let _ = app.emit("board", "paste"); }
            DispatchMessageW(&m);
        }
    });
}
#[tauri::command]
pub fn cover_now(app: AppHandle) -> &'static str { cover(&app).unwrap_or("none") }
