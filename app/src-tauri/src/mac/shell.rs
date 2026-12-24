// Opening things, and the same icons that Finder shows.
use crate::pix;
use objc2::rc::autoreleasepool;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::process::Command;

pub fn open(target: &str) -> Result<(), String> {
    // "--" keeps a file name from being read as an option.
    let o = Command::new("/usr/bin/open").arg("--").arg(target).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(format!("Could not open {target}")) }
}

pub fn thumb(path: &str) -> Result<String, String> {
    let p = std::path::Path::new(path);
    if !p.exists() { return Err("Not found".into()); }
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ["png", "jpg", "jpeg", "gif", "webp", "bmp"].contains(&ext.as_str()) {
        if let Ok(i) = image::open(p) { let i = i.thumbnail(224, 224).to_rgba8(); return pix::png(&i, i.width() as usize, i.height() as usize); }
    }
    const N: usize = 256;
    let mut px = vec![0u8; N * N * 4];
    let ok = autoreleasepool(|_| unsafe {
        let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let s = NSString::from_str(path);
        let img: *mut AnyObject = msg_send![ws, iconForFile: &*s];
        if img.is_null() { return false; }
        let space = NSString::from_str("NSDeviceRGBColorSpace");
        let mut plane = px.as_mut_ptr();
        let rep: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
        let rep: *mut AnyObject = msg_send![rep, initWithBitmapDataPlanes: &mut plane as *mut *mut u8, pixelsWide: N as isize, pixelsHigh: N as isize, bitsPerSample: 8isize, samplesPerPixel: 4isize, hasAlpha: true, isPlanar: false, colorSpaceName: &*space, bytesPerRow: (N * 4) as isize, bitsPerPixel: 32isize];
        if rep.is_null() { return false; }
        let g: *mut AnyObject = msg_send![class!(NSGraphicsContext), graphicsContextWithBitmapImageRep: rep];
        if !g.is_null() {
            let _: () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
            let _: () = msg_send![class!(NSGraphicsContext), setCurrentContext: g];
            let z = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(N as f64, N as f64));
            let _: () = msg_send![img, drawInRect: z];
            let _: () = msg_send![g, flushGraphics];
            let _: () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
        }
        let _: () = msg_send![rep, release];
        !g.is_null()
    });
    if !ok { return Err("No icon".into()); }
    for c in px.chunks_mut(4) { if c[3] > 0 && c[3] < 255 { for i in 0..3 { c[i] = (c[i] as u32 * 255 / c[3] as u32).min(255) as u8; } } }
    let (w, h, px) = if ext == "app" { pix::balance(px, N, N) } else { (N, N, px) };
    pix::png(&px, w, h)
}

/// The last files the user opened, as Spotlight remembers them.
#[tauri::command(async)]
pub fn recent(since: f64) -> Vec<serde_json::Value> {
    let from = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) - since.max(0.0) / 1000.0;
    let ago = from.min(14.0 * 86400.0) as i64;
    let q = format!("kMDItemLastUsedDate >= $time.now(-{ago}) && kMDItemContentTypeTree != 'com.apple.application' && kMDItemContentTypeTree != 'public.folder'");
    let Ok(o) = Command::new("/usr/bin/mdfind").args(["-attr", "kMDItemLastUsedDate", "-onlyin"]).arg(super::home()).arg(q).output() else { return vec![] };
    let s = String::from_utf8_lossy(&o.stdout);
    let mut l: Vec<(&str, &str)> = s.lines().filter_map(|l| l.split_once("   kMDItemLastUsedDate = ")).filter(|(p, _)| !p.contains("/Library/")).map(|(p, d)| (d, p)).collect();
    l.sort_by(|a, b| b.cmp(a));
    l.into_iter().take(3).map(|(_, p)| serde_json::json!({ "name": p.rsplit('/').next(), "path": p })).collect()
}
