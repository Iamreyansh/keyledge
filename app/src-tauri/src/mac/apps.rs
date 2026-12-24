// Installed apps, with how often each one is opened. The counts come from Spotlight on this Mac and never leave it.
use std::path::{Path, PathBuf};

#[derive(serde::Serialize)]
pub struct App { name: String, path: String, uses: u32 }

fn scan(dir: &Path, deep: bool, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_symlink() { continue; }
        if p.extension().is_some_and(|x| x == "app") { out.push(p); } else if deep && p.is_dir() && !e.file_name().to_string_lossy().starts_with('.') { scan(&p, false, out); }
    }
}
#[tauri::command(async)]
pub fn apps() -> Result<Vec<App>, String> {
    let mut l = vec![];
    for d in [PathBuf::from("/Applications"), "/System/Applications".into(), super::home().join("Applications")] { scan(&d, true, &mut l); }
    l.push("/System/Library/CoreServices/Finder.app".into());
    // Safari lives on a sealed volume that the folder listing does not always show.
    let safari = PathBuf::from("/Applications/Safari.app");
    if safari.exists() && !l.contains(&safari) { l.push(safari); }
    let raw = std::process::Command::new("/usr/bin/mdls").args(["-raw", "-name", "kMDItemUseCount"]).args(&l).output().map(|o| o.stdout).unwrap_or_default();
    let uses: Vec<u32> = raw.split(|b| *b == 0).map(|b| String::from_utf8_lossy(b).trim().parse().unwrap_or(0)).collect();
    let mut out: Vec<App> = l.iter().enumerate().filter_map(|(i, p)| Some(App { name: p.file_stem()?.to_string_lossy().into(), path: p.to_string_lossy().into(), uses: uses.get(i).copied().unwrap_or(0) })).collect();
    out.retain(|a| !a.name.to_lowercase().contains("uninstall"));
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out.dedup_by(|a, b| a.path == b.path);
    Ok(out)
}
