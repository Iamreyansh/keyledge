// Opening things, and the same file thumbnails that Explorer shows.
use base64::Engine;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub fn open(target: &str) -> Result<(), String> {
    let r = unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
    if r.0 as isize > 32 { Ok(()) } else { Err(format!("Could not open {target}")) }
}

pub fn thumb(path: &str) -> Result<String, String> {
    let e = |x: windows::core::Error| x.to_string();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path), None).map_err(e)?;
        let bmp = f.GetImage(SIZE { cx: 224, cy: 224 }, SIIGBF_RESIZETOFIT).map_err(e)?;
        let mut b = BITMAP::default();
        GetObjectW(bmp.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _));
        let (w, h) = (b.bmWidth, b.bmHeight);
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let ok = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        if ok == 0 { return Err("No thumbnail".into()); }
        let opaque = px.chunks(4).all(|c| c[3] == 0);
        for c in px.chunks_mut(4) {
            c.swap(0, 2);
            if opaque { c[3] = 255 } else if c[3] > 0 && c[3] < 255 { for i in 0..3 { c[i] = (c[i] as u32 * 255 / c[3] as u32).min(255) as u8; } }
        }
        let p = path.to_lowercase();
        let (w, h, px) = if p.starts_with("shell:") || p.ends_with(".exe") || p.ends_with(".lnk") { balance(px, w as usize, h as usize) } else { (w as usize, h as usize, px) };
        let mut out = Vec::new();
        { let mut enc = png::Encoder::new(&mut out, w as u32, h as u32); enc.set_color(png::ColorType::Rgba); enc.set_depth(png::BitDepth::Eight);
          enc.write_header().and_then(|mut x| x.write_image_data(&px)).map_err(|x| x.to_string())?; }
        Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
    }
}

/// App icons come with very different empty borders. Cut those off, then give every icon the same visual weight:
/// a full square plate looks bigger than a circle or a loose shape, so it gets a little more room around it.
fn balance(px: Vec<u8>, w: usize, h: usize) -> (usize, usize, Vec<u8>) {
    let (mut l, mut t, mut r, mut b, mut solid) = (w, h, 0, 0, 0usize);
    for y in 0..h { for x in 0..w { if px[(y * w + x) * 4 + 3] > 40 { l = l.min(x); t = t.min(y); r = r.max(x + 1); b = b.max(y + 1); solid += 1; } } }
    if r <= l || b <= t { return (w, h, px); }
    let (bw, bh) = (r - l, b - t);
    let side = bw.max(bh);
    let fill = solid as f64 / (side * side) as f64;
    let size = (side as f64 / (0.66 / fill).sqrt().clamp(0.84, 1.0)).round() as usize;
    let (ox, oy) = ((size - bw) / 2, (size - bh) / 2);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..bh { let (a, z) = (((y + t) * w + l) * 4, ((y + oy) * size + ox) * 4); out[z..z + bw * 4].copy_from_slice(&px[a..a + bw * 4]); }
    (size, size, out)
}

/// The last files the user opened, from the list Windows itself keeps. Empty if they turned that off in Windows.
#[tauri::command(async)]
pub fn recent(since: f64) -> Vec<serde_json::Value> {
    use windows::core::Interface;
    use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
    let Some(dir) = std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("Microsoft\\Windows\\Recent")) else { return vec![] };
    let mut links: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "lnk")).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    // Cleared by the user: only what was opened after that.
    let from = std::time::UNIX_EPOCH + std::time::Duration::from_millis(since.max(0.0) as u64);
    links.retain(|l| l.0 > from);
    links.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<serde_json::Value> = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(link) = CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER) else { return out };
        let Ok(file) = link.cast::<IPersistFile>() else { return out };
        for (_, l) in links.into_iter().take(40) {
            let mut b = [0u16; 1024];
            if file.Load(&HSTRING::from(l.as_path()), STGM_READ).is_err() || link.GetPath(&mut b, std::ptr::null_mut(), 0).is_err() { continue; }
            let p = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
            // Network paths can take many seconds to answer.
            if p.is_empty() || p.starts_with("\\\\") || !std::path::Path::new(&p).is_file() { continue; }
            let v = serde_json::json!({ "name": p.rsplit('\\').next(), "path": p });
            if !out.contains(&v) { out.push(v); }
            if out.len() == 3 { break; }
        }
    }
    out
}
