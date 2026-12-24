// Installed apps, exactly as the Start menu knows them, with how often each one is opened.
// The counts come from Windows' own record for this user and never leave the PC.
use std::collections::HashMap;
use windows::core::{w, PWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;

#[derive(serde::Serialize)]
pub struct App { name: String, path: String, uses: u32 }

fn usage() -> HashMap<String, u32> {
    let mut m = HashMap::new();
    unsafe {
        for k in [w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\UserAssist\\{CEBFF5CD-ACE2-4F4F-9178-9926F41749EA}\\Count"), w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\UserAssist\\{F4E57C4B-2036-45F0-A9AB-443BCFE33D9F}\\Count")] {
            let mut h = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, k, None, KEY_READ, &mut h).0 != 0 { continue; }
            for i in 0.. {
                let (mut name, mut n) = ([0u16; 2048], 2048u32);
                let (mut data, mut len) = ([0u8; 256], 256u32);
                let r = RegEnumValueW(h, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, Some(data.as_mut_ptr()), Some(&mut len));
                if r.0 == 234 { continue; } // longer than any app entry
                if r.0 != 0 { break; }
                if len < 8 { continue; }
                // Names are stored in ROT13.
                let s: String = String::from_utf16_lossy(&name[..n as usize]).chars().map(|c| match c { 'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char, 'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char, _ => c }).collect();
                *m.entry(s.to_lowercase()).or_insert(0) += u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
            }
            let _ = RegCloseKey(h);
        }
    }
    m
}

#[tauri::command(async)]
pub fn apps() -> Result<Vec<App>, String> {
    let e = |x: windows::core::Error| x.to_string();
    let uses = usage();
    // Start menu shortcuts are counted separately, under the shortcut's file name.
    let by_link: HashMap<String, u32> = uses.iter().filter_map(|(k, v)| Some((k.strip_suffix(".lnk")?.rsplit('\\').next()?.to_string(), *v))).collect();
    let mut out = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None).map_err(e)?;
        let list: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems).map_err(e)?;
        let text = |i: &IShellItem, k| i.GetDisplayName(k).ok().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); s });
        loop {
            let mut one = [None];
            if list.Next(&mut one, None).is_err() { break; }
            let Some(it) = one[0].take() else { break };
            let (Some(name), Some(id)) = (text(&it, SIGDN_NORMALDISPLAY), text(&it, SIGDN_PARENTRELATIVEPARSING)) else { continue };
            let (l, i) = (name.to_lowercase(), id.to_lowercase());
            if ["uninstall", "readme", "release notes", "documentation", "website", "manual", "license"].iter().any(|x| l.contains(x)) || i.starts_with("http") || [".txt", ".html", ".chm", ".url", ".pdf"].iter().any(|x| i.ends_with(x)) { continue; }
            let n = uses.get(&i).copied().unwrap_or(0) + by_link.get(&l).copied().unwrap_or(0);
            out.push(App { name, path: format!("shell:AppsFolder\\{id}"), uses: n });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out.dedup_by(|a, b| a.path == b.path);
    Ok(out)
}
