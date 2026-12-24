// Presses keys and types text in the app that currently has focus. macOS asks the user to allow this once.
use objc2::{class, msg_send, runtime::AnyObject};
use objc2_foundation::NSString;
use std::ffi::c_void;
use std::time::Duration;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrustedWithOptions(o: *const AnyObject) -> u8;
    fn CGEventCreateKeyboardEvent(src: *const c_void, code: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(e: *mut c_void, f: u64);
    fn CGEventKeyboardSetUnicodeString(e: *mut c_void, n: usize, s: *const u16);
    fn CGEventPost(tap: u32, e: *mut c_void);
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" { fn CFRelease(p: *const c_void); }

fn allowed() -> Result<(), String> {
    let ok = objc2::rc::autoreleasepool(|_| unsafe {
        let k = NSString::from_str("AXTrustedCheckOptionPrompt");
        let yes: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: true];
        let d: *mut AnyObject = msg_send![class!(NSDictionary), dictionaryWithObject: yes, forKey: &*k];
        AXIsProcessTrustedWithOptions(d) != 0
    });
    if ok { Ok(()) } else { Err("Allow Keyledge under Accessibility in System Settings, then try again".into()) }
}
/// Key positions of the US layout, which shortcuts are written for.
fn code(n: &str) -> Option<u16> {
    Some(match n {
        "a" => 0, "s" => 1, "d" => 2, "f" => 3, "h" => 4, "g" => 5, "z" => 6, "x" => 7, "c" => 8, "v" => 9, "b" => 11, "q" => 12, "w" => 13, "e" => 14, "r" => 15, "y" => 16, "t" => 17,
        "1" => 18, "2" => 19, "3" => 20, "4" => 21, "6" => 22, "5" => 23, "=" => 24, "9" => 25, "7" => 26, "-" => 27, "8" => 28, "0" => 29, "]" => 30, "o" => 31, "u" => 32, "[" => 33, "i" => 34, "p" => 35,
        "enter" => 36, "l" => 37, "j" => 38, "'" => 39, "k" => 40, ";" => 41, "\\" => 42, "," => 43, "/" => 44, "n" => 45, "m" => 46, "." => 47, "tab" => 48, "space" => 49, "`" => 50, "backspace" => 51, "esc" | "escape" => 53,
        "f1" => 122, "f2" => 120, "f3" => 99, "f4" => 118, "f5" => 96, "f6" => 97, "f7" => 98, "f8" => 100, "f9" => 101, "f10" => 109, "f11" => 103, "f12" => 111, "f13" => 105, "f14" => 107, "f15" => 113,
        "home" => 115, "pageup" => 116, "delete" | "del" => 117, "end" => 119, "pagedown" => 121, "left" => 123, "right" => 124, "down" => 125, "up" => 126,
        _ => return None,
    })
}
fn modifier(n: &str) -> Option<(u16, u64)> {
    Some(match n { "cmd" | "win" => (55, 1 << 20), "shift" => (56, 1 << 17), "alt" | "option" => (58, 1 << 19), "ctrl" | "control" => (59, 1 << 18), _ => return None })
}
fn press(code: u16, down: bool, flags: u64) {
    // Function and arrow keys carry the fn flag on a real keyboard.
    let flags = if matches!(code, 96..=126) { flags | (1 << 23) } else { flags };
    unsafe { let e = CGEventCreateKeyboardEvent(std::ptr::null(), code, down); if !e.is_null() { CGEventSetFlags(e, flags); CGEventPost(0, e); CFRelease(e); } }
    std::thread::sleep(Duration::from_millis(4));
}
pub fn keys(combo: &str) -> Result<(), String> {
    let (mut mods, mut keys) = (vec![], vec![]);
    for p in combo.split('+') { let n = p.trim().to_lowercase(); if let Some(m) = modifier(&n) { mods.push(m) } else { keys.push(code(&n).ok_or(format!("Unknown key {p}"))?) } }
    allowed()?;
    let mut f = 0;
    for m in &mods { f |= m.1; press(m.0, true, f); }
    for k in &keys { press(*k, true, f); }
    for k in keys.iter().rev() { press(*k, false, f); }
    for m in mods.iter().rev() { f &= !m.1; press(m.0, false, f); }
    Ok(())
}
pub fn text(s: &str) -> Result<(), String> {
    allowed()?;
    // An event holds 20 units at most, and a character is never split.
    let mut part: Vec<u16> = vec![];
    let send = |u: &[u16]| for down in [true, false] { unsafe { let e = CGEventCreateKeyboardEvent(std::ptr::null(), 0, down); if !e.is_null() { CGEventSetFlags(e, 0); CGEventKeyboardSetUnicodeString(e, u.len(), u.as_ptr()); CGEventPost(0, e); CFRelease(e); } } std::thread::sleep(Duration::from_millis(4)); };
    for c in s.chars() {
        if c == '\n' { if !part.is_empty() { send(&part); part.clear(); } press(36, true, 0); press(36, false, 0); continue; }
        let mut b = [0; 2];
        let u = c.encode_utf16(&mut b);
        if part.len() + u.len() > 20 { send(&part); part.clear(); }
        part.extend_from_slice(u);
    }
    if !part.is_empty() { send(&part); }
    Ok(())
}
