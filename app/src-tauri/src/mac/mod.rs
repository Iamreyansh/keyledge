// Everything that talks to macOS. The Windows folder has the same functions.
pub mod apps;
pub mod audio;
pub mod input;
pub mod media;
pub mod power;
pub mod shell;
pub mod watch;

use crate::Area;
use objc2::ffi::object_setClass;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSString};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

/// The start of every global shortcut, for menus.
pub const KEYS: &str = "Control+Option+";

static APP: OnceLock<AppHandle> = OnceLock::new();
pub struct Float { label: String, win: *mut AnyObject, web: *mut AnyObject, areas: Vec<Area>, inside: bool }
// Only ever touched on the main thread.
thread_local!(static FLOATS: RefCell<Vec<Float>> = const { RefCell::new(Vec::new()) });
static TYPING: AtomicBool = AtomicBool::new(false);

extern "C-unwind" fn yes(_: &AnyObject, _: Sel) -> Bool { Bool::YES }
extern "C-unwind" fn no(_: &AnyObject, _: Sel) -> Bool { Bool::NO }
extern "C-unwind" fn may_type(_: &AnyObject, _: Sel) -> Bool { Bool::new(TYPING.load(Relaxed)) }
extern "C-unwind" fn keep(_: &AnyObject, _: Sel, f: NSRect, _: *mut AnyObject) -> NSRect { f }

/// A panel that floats over every app and never takes the keyboard, except while typing on the board.
/// It says it is the key window so the page inside keeps reacting to the mouse.
fn panel() -> &'static AnyClass {
    static C: OnceLock<&'static AnyClass> = OnceLock::new();
    C.get_or_init(|| {
        let mut b = ClassBuilder::new(c"KeyledgePanel", class!(NSPanel)).expect("one panel class");
        unsafe {
            b.add_method(sel!(isKeyWindow), yes as extern "C-unwind" fn(_, _) -> _);
            b.add_method(sel!(canBecomeKeyWindow), may_type as extern "C-unwind" fn(_, _) -> _);
            b.add_method(sel!(canBecomeMainWindow), no as extern "C-unwind" fn(_, _) -> _);
            b.add_method(sel!(constrainFrameRect:toScreen:), keep as extern "C-unwind" fn(_, _, _, _) -> _);
        }
        b.register()
    })
}

pub fn float(w: &WebviewWindow) {
    let Ok(win) = w.ns_window() else { return };
    let win = win as *mut AnyObject;
    let label = w.label().to_string();
    unsafe {
        object_setClass(win, panel());
        let mask: usize = msg_send![win, styleMask];
        let _: () = msg_send![win, setStyleMask: mask | (1 << 7)]; // non-activating panel
        // Changing the mask after creation does not reach the window server by itself.
        let prevents = sel!(_setPreventsActivation:);
        let knows: bool = msg_send![win, respondsToSelector: prevents];
        if knows { let _: () = msg_send![win, _setPreventsActivation: true]; }
        let _: () = msg_send![win, setFloatingPanel: true];
        let _: () = msg_send![win, setHidesOnDeactivate: false];
        let _: () = msg_send![win, setLevel: 26isize]; // just above the menu bar
        // Every desktop, over full-screen apps, left alone by Mission Control and Cmd+`.
        let _: () = msg_send![win, setCollectionBehavior: (1usize << 0) | (1 << 4) | (1 << 6) | (1 << 8)];
        let _: () = msg_send![win, setIgnoresMouseEvents: true];
        let _: () = msg_send![win, setAcceptsMouseMovedEvents: true];
        let _: () = msg_send![win, orderFrontRegardless];
    }
    let win = win as usize;
    let _ = w.with_webview(move |v| {
        let (win, web) = (win as *mut AnyObject, v.inner() as *mut AnyObject);
        unsafe {
            // Without this the page only sees the mouse move while its app is in front.
            let a: *mut AnyObject = msg_send![class!(NSTrackingArea), alloc];
            let bounds: NSRect = msg_send![web, bounds];
            let a: *mut AnyObject = msg_send![a, initWithRect: bounds, options: 0x01usize | 0x02 | 0x80 | 0x200, owner: web, userInfo: std::ptr::null_mut::<AnyObject>()];
            let _: () = msg_send![web, addTrackingArea: a];
        }
        FLOATS.with_borrow_mut(|f| match f.iter_mut().find(|f| f.label == label) {
            Some(f) => { f.win = win; f.web = web; }
            None => f.push(Float { label, win, web, areas: vec![], inside: false }),
        });
        aim();
    });
}

/// Outside these areas the window lets every click through to whatever is below.
pub fn set_region(w: &WebviewWindow, areas: &[Area]) {
    let label = w.label();
    FLOATS.with_borrow_mut(|f| match f.iter_mut().find(|f| f.label == label) {
        Some(f) => f.areas = areas.to_vec(),
        None => f.push(Float { label: label.into(), win: std::ptr::null_mut(), web: std::ptr::null_mut(), areas: areas.to_vec(), inside: false }),
    });
    aim();
}

pub fn mouse() -> NSPoint { unsafe { msg_send![class!(NSEvent), mouseLocation] } }
pub fn buttons() -> usize { unsafe { msg_send![class!(NSEvent), pressedMouseButtons] } }
/// The mouse as seen from a window's top left corner.
fn within(win: *mut AnyObject, p: NSPoint) -> (f64, f64) {
    let f: NSRect = unsafe { msg_send![win, frame] };
    (p.x - f.origin.x, f.origin.y + f.size.height - p.y)
}
pub fn mouse_in(label: &str) -> Option<(f64, f64)> {
    FLOATS.with_borrow(|f| f.iter().find(|f| f.label == label && !f.win.is_null()).map(|f| within(f.win, mouse())))
}

/// macOS has no window regions, so each window is switched on only while the mouse is over its shape.
pub fn aim() {
    let (p, held) = (mouse(), buttons() & 1 == 1);
    let mut left = vec![];
    FLOATS.with_borrow_mut(|fs| for f in fs.iter_mut().filter(|f| !f.win.is_null()) {
        let (x, y) = within(f.win, p);
        let over = f.areas.iter().any(|a| a.w > 0.0 && x >= a.x && x < a.x + a.w && y >= a.y && y < a.y + a.h);
        if over == f.inside { continue; }
        // A drag that began inside keeps its window until the button is let go.
        if !over && held { continue; }
        f.inside = over;
        left.push((f.win, f.web, over, NSPoint { x, y: -10.0 }));
        if !over && f.label == "notch" { if let Some(a) = APP.get() { let _ = a.emit("mouse-left", ()); } }
    });
    for (win, web, over, at) in left { unsafe {
        let _: () = msg_send![win, setIgnoresMouseEvents: !over];
        if !over && !web.is_null() {
            // The page is told that the mouse left, or its hover would stay on.
            let n: isize = msg_send![win, windowNumber];
            let e: *mut AnyObject = msg_send![class!(NSEvent), enterExitEventWithType: 9usize, location: at, modifierFlags: 0usize, timestamp: 0f64, windowNumber: n, context: std::ptr::null_mut::<AnyObject>(), eventNumber: 0isize, trackingNumber: 0isize, userData: std::ptr::null_mut::<std::ffi::c_void>()];
            if !e.is_null() { let _: () = msg_send![web, mouseExited: e]; }
        }
    } }
}

/// The app lives in the menu bar, not in the Dock.
pub fn ready(app: &AppHandle) { let _ = APP.set(app.clone()); let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory); watch::mice(app.clone()); }

/// A menu bar app has to step forward itself, or its new window opens behind the others.
pub fn front(win: &WebviewWindow) {
    let w = win.clone();
    let _ = win.app_handle().run_on_main_thread(move || unsafe {
        let Ok(p) = w.ns_window() else { return };
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, activateIgnoringOtherApps: true];
        let _: () = msg_send![p as *mut AnyObject, makeKeyAndOrderFront: std::ptr::null_mut::<AnyObject>()];
        let _: () = msg_send![p as *mut AnyObject, orderFrontRegardless];
    });
}

pub fn typing(win: &WebviewWindow, on: bool) {
    TYPING.store(on, Relaxed);
    let w = win.clone();
    let _ = win.app_handle().run_on_main_thread(move || unsafe {
        let Ok(p) = w.ns_window() else { return };
        if on { let _: () = msg_send![p as *mut AnyObject, makeKeyWindow]; return; }
        // Hand the keyboard back to the app the user was in.
        let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let a: *mut AnyObject = msg_send![ws, frontmostApplication];
        if !a.is_null() { let _: bool = msg_send![a, activateWithOptions: 0usize]; }
    });
}
pub fn tint(win: &WebviewWindow, dark: bool) {
    // This style also keeps the page below the title bar.
    let _ = win.set_title_bar_style(tauri::TitleBarStyle::Transparent);
    let _ = win.set_theme(Some(if dark { tauri::Theme::Dark } else { tauri::Theme::Light }));
    let c = if dark { (0x17, 0x18, 0x1a) } else { (0xe6, 0xe8, 0xeb) };
    let w = win.clone();
    let _ = win.app_handle().run_on_main_thread(move || unsafe {
        let Ok(p) = w.ns_window() else { return };
        let f = |v: i32| v as f64 / 255.0;
        let col: *mut AnyObject = msg_send![class!(NSColor), colorWithSRGBRed: f(c.0), green: f(c.1), blue: f(c.2), alpha: 1f64];
        let _: () = msg_send![p as *mut AnyObject, setBackgroundColor: col];
    });
}

extern "C" { fn dlopen(path: *const i8, mode: i32) -> *mut std::ffi::c_void; fn dlsym(h: *mut std::ffi::c_void, name: *const i8) -> *mut std::ffi::c_void; }
pub fn lock() -> Result<(), String> {
    unsafe {
        let h = dlopen(c"/System/Library/PrivateFrameworks/login.framework/Versions/Current/login".as_ptr() as _, 1);
        let f = if h.is_null() { h } else { dlsym(h, c"SACLockScreenImmediate".as_ptr() as _) };
        if !f.is_null() { let f: extern "C" fn() -> i32 = std::mem::transmute(f); if f() == 0 { return Ok(()); } }
    }
    std::process::Command::new("/usr/bin/pmset").arg("displaysleepnow").status().map(|_| ()).map_err(|e| e.to_string())
}

/// Two copies would fight over the notch, the shortcuts and the settings file.
pub fn already_running() -> bool {
    let _ = std::fs::create_dir_all(settings_dir());
    let Ok(f) = std::fs::File::create(settings_dir().join(".keyledge-one-copy")) else { return false };
    let taken = matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock));
    std::mem::forget(f); // held until the program ends
    taken
}
fn home() -> PathBuf { std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir) }
pub fn settings_dir() -> PathBuf { home().join("Library/Application Support") }

pub fn autostart(on: bool) -> Result<(), String> {
    let p = home().join("Library/LaunchAgents/io.github.iamreyansh.keyledge.plist");
    if !on { return match std::fs::remove_file(&p) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }; }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.display().to_string().replace('&', "&amp;").replace('<', "&lt;");
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    std::fs::write(&p, format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>io.github.iamreyansh.keyledge</string>
<key>ProgramArguments</key><array><string>{exe}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#)).map_err(|e| e.to_string())
}

/// The clipboard change that we made ourselves, so clicking a card does not save it again.
static OURS: AtomicIsize = AtomicIsize::new(-1);
fn board() -> *mut AnyObject { unsafe { msg_send![class!(NSPasteboard), generalPasteboard] } }
fn changes() -> isize { unsafe { msg_send![board(), changeCount] } }
pub fn clip_ours() { OURS.store(changes(), Relaxed); }
/// Password managers mark what must not be recorded (nspasteboard.org).
fn private() -> bool {
    objc2::rc::autoreleasepool(|_| unsafe {
        let t: *mut NSArray<NSString> = msg_send![board(), types];
        let Some(t) = t.as_ref() else { return false };
        t.iter().any(|t| ["org.nspasteboard.ConcealedType", "org.nspasteboard.TransientType", "org.nspasteboard.AutoGeneratedType", "com.agilebits.onepassword"].contains(&t.to_string().as_str()))
    })
}
/// macOS does not announce clipboard changes. Reading its change counter is the usual way and costs almost nothing.
pub fn listen(app: AppHandle) {
    std::thread::spawn(move || {
        let mut seen = changes();
        loop {
            std::thread::sleep(Duration::from_millis(350));
            let now = changes();
            if now == seen { continue; }
            std::thread::sleep(Duration::from_millis(100));
            if changes() != now { continue; } // still being written
            seen = now;
            if OURS.load(Relaxed) == now || app.state::<crate::store::Store>().pref("clips").is_some_and(|v| v == false) || private() { continue; }
            if let Ok(c) = objc2::rc::autoreleasepool(|_| crate::board::grab(&app)) { let _ = app.emit("clip", c); }
        }
    });
}
