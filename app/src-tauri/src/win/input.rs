// Presses keys and types text in the app that currently has focus.
use windows::Win32::UI::Input::KeyboardAndMouse::*;

fn vk(name: &str) -> Option<u16> {
    let n = name.trim().to_ascii_lowercase();
    Some(match n.as_str() {
        "ctrl" | "control" => 0x11, "shift" => 0x10, "alt" => 0x12, "win" => 0x5B, "enter" => 0x0D, "esc" | "escape" => 0x1B, "tab" => 0x09, "space" => 0x20,
        "backspace" => 0x08, "delete" | "del" => 0x2E, "insert" => 0x2D, "home" => 0x24, "end" => 0x23, "pageup" => 0x21, "pagedown" => 0x22,
        "left" => 0x25, "up" => 0x26, "right" => 0x27, "down" => 0x28, "printscreen" => 0x2C,
        _ => {
            let c: Vec<char> = n.chars().collect();
            if c.len() == 1 { let r = unsafe { VkKeyScanW(c[0] as u16) }; if r == -1 { return None; } (r & 0xFF) as u16 }
            else if c[0] == 'f' { let k: u16 = n[1..].parse().ok()?; if !(1..=24).contains(&k) { return None; } 0x6F + k }
            else { return None; }
        }
    })
}
fn key(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}
pub fn keys(combo: &str) -> Result<(), String> {
    let v: Vec<u16> = combo.split('+').map(|p| vk(p).ok_or(format!("Unknown key {p}"))).collect::<Result<_, _>>()?;
    let ext = |k: u16| if (0x21..=0x2E).contains(&k) || k == 0x5B { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
    let mut i: Vec<INPUT> = v.iter().map(|&k| key(k, 0, ext(k))).collect();
    i.extend(v.iter().rev().map(|&k| key(k, 0, ext(k) | KEYEVENTF_KEYUP)));
    let n = unsafe { SendInput(&i, std::mem::size_of::<INPUT>() as i32) };
    if n as usize == i.len() { Ok(()) } else { Err("Windows blocked the keys. The app in front may be running as administrator".into()) }
}
pub fn text(s: &str) -> Result<(), String> {
    let i: Vec<INPUT> = s.encode_utf16().flat_map(|c| [key(0, c, KEYEVENTF_UNICODE), key(0, c, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]).collect();
    unsafe { SendInput(&i, std::mem::size_of::<INPUT>() as i32); }
    Ok(())
}
