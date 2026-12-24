// Notices full-screen apps, global shortcuts, and drags coming near the notch.
use super::{aim, buttons, mouse, mouse_in};
use crate::{log, refresh_notch, Hit, CATCH};
use block2::RcBlock;
use global_hotkey::{hotkey::{Code, HotKey, Modifiers}, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use objc2::rc::autoreleasepool;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSPoint, NSString};
use std::cell::Cell;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" { fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut AnyObject; }

type Info = NSDictionary<NSString, AnyObject>;
fn num(d: *mut AnyObject, k: &str) -> f64 {
    let k = NSString::from_str(k);
    unsafe { let v: *mut NSNumber = msg_send![d, objectForKey: &*k]; v.as_ref().map_or(0.0, |v| v.doubleValue()) }
}
/// "full" when the app in front fills the notch's screen, menu bar included.
fn cover(app: &AppHandle) -> Option<&'static str> {
    let w = app.get_webview_window("notch")?;
    let m = w.current_monitor().ok().flatten().or(w.primary_monitor().ok().flatten())?;
    let k = m.scale_factor();
    let (x, y, sw, sh) = (m.position().x as f64 / k, m.position().y as f64 / k, m.size().width as f64 / k, m.size().height as f64 / k);
    autoreleasepool(|_| unsafe {
        let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let front: *mut AnyObject = msg_send![ws, frontmostApplication];
        if front.is_null() { return None; }
        let pid: i32 = msg_send![front, processIdentifier];
        if pid as u32 == std::process::id() { return None; }
        let list = CGWindowListCopyWindowInfo(1 | 16, 0); // on screen, without the desktop
        if list.is_null() { return None; }
        let all = &*(list as *const NSArray<Info>);
        let full = all.iter().any(|d| {
            let d = &*d as *const Info as *mut AnyObject;
            if num(d, "kCGWindowOwnerPID") as i32 != pid || num(d, "kCGWindowLayer") != 0.0 { return false; }
            let key = NSString::from_str("kCGWindowBounds");
            let b: *mut AnyObject = msg_send![d, objectForKey: &*key];
            !b.is_null() && num(b, "X") <= x && num(b, "Y") <= y && num(b, "X") + num(b, "Width") >= x + sw && num(b, "Y") + num(b, "Height") >= y + sh
        });
        let _: () = msg_send![list, release];
        Some(if full { "full" } else { "none" })
    })
}

thread_local!(static DOWN: Cell<Option<NSPoint>> = const { Cell::new(None) });
fn moved(app: &AppHandle) {
    let held = buttons() & 1 == 1;
    let near = if held {
        let (p, s) = (mouse(), DOWN.get().unwrap_or_else(mouse));
        DOWN.set(Some(s));
        (s.x - p.x).abs() + (s.y - p.y).abs() > 24.0 && mouse_in("notch").is_some_and(|(x, y)| x > CATCH.x - 60.0 && x < CATCH.x + CATCH.w + 60.0 && y > -20.0 && y < CATCH.h + 90.0)
    } else { DOWN.set(None); false };
    let was = std::mem::replace(&mut *app.state::<Hit>().catching.lock().unwrap(), near);
    if was != near { refresh_notch(app); }
    aim();
}
/// Called on the main thread. Runs only while the mouse moves or a button changes.
pub fn mice(app: AppHandle) {
    let mask: u64 = (1 << 1) | (1 << 2) | (1 << 5) | (1 << 6); // left down, left up, moved, dragged
    let (a, b) = (app.clone(), app);
    let other = RcBlock::new(move |_: *mut AnyObject| moved(&a));
    let own = RcBlock::new(move |e: *mut AnyObject| -> *mut AnyObject { moved(&b); e });
    unsafe {
        let x: *mut AnyObject = msg_send![class!(NSEvent), addGlobalMonitorForEventsMatchingMask: mask, handler: &*other];
        let y: *mut AnyObject = msg_send![class!(NSEvent), addLocalMonitorForEventsMatchingMask: mask, handler: &*own];
        for m in [x, y] { if m.is_null() { log("mouse monitor failed"); } else { let _: *mut AnyObject = msg_send![m, retain]; } }
    }
}

pub fn start(app: AppHandle) {
    // Global shortcuts, registered on the main thread and kept for the life of the program.
    match GlobalHotKeyManager::new() {
        Ok(m) => {
            let keys = [(Code::KeyD, 0), (Code::KeyN, 1), (Code::KeyB, 2), (Code::KeyV, 3)].map(|(c, i)| (HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), c), i));
            for (k, _) in &keys { if let Err(e) = m.register(*k) { log(&format!("shortcut {k} is taken: {e}")); } }
            std::mem::forget(m);
            let app = app.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
                if e.state != HotKeyState::Pressed { return; }
                match keys.iter().find(|k| k.0.id() == e.id).map(|k| k.1) {
                    Some(0) => crate::summon(&app),
                    Some(1) => { let _ = app.emit("toggle-notch", ()); }
                    Some(2) => { let _ = app.emit("board", "toggle"); }
                    Some(3) => { let _ = app.emit("board", "paste"); }
                    _ => {}
                }
            }));
        }
        Err(e) => log(&format!("shortcuts unavailable: {e}")),
    }
    std::thread::spawn(move || {
        let mut state = "";
        loop {
            if let Some(s) = cover(&app) { if s != state { state = s; let _ = app.emit("cover", s); } }
            let a = app.clone();
            let _ = app.run_on_main_thread(move || if buttons() == 0 { crate::place(&a, false); crate::remember(&a); moved(&a); });
            std::thread::sleep(Duration::from_millis(700));
        }
    });
}
#[tauri::command]
pub fn cover_now(app: AppHandle) -> &'static str { cover(&app).unwrap_or("none") }
