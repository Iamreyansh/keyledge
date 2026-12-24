// Now playing in Spotify and Apple Music. macOS keeps what browsers play to itself.
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use objc2_foundation::NSString;
use std::io::Read;
use std::process::Command;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub enum Msg { Refresh, Switched(usize), Cmd(String, f64) }
pub struct Tx(pub Sender<Msg>);
const PLAYERS: [(&str, &str); 2] = [("Spotify", "com.spotify.client"), ("Music", "com.apple.Music")];

static TX: OnceLock<Sender<Msg>> = OnceLock::new();
extern "C-unwind" fn heard(_: &AnyObject, _: Sel, n: *mut AnyObject) {
    let name = unsafe { let s: *mut NSString = msg_send![n, name]; s.as_ref().map(|s| s.to_string()).unwrap_or_default() };
    if let Some(t) = TX.get() { let _ = t.send(Msg::Switched(!name.contains("spotify") as usize)); }
}
/// Both players announce every change, so nothing is polled while music plays.
fn subscribe() {
    unsafe {
        let mut b = ClassBuilder::new(c"KeyledgeMediaEar", class!(NSObject)).expect("one listener class");
        b.add_method(sel!(heard:), heard as extern "C-unwind" fn(_, _, _));
        let c: &AnyClass = b.register();
        let o: *mut AnyObject = msg_send![c, new];
        let center: *mut AnyObject = msg_send![class!(NSDistributedNotificationCenter), defaultCenter];
        for n in ["com.spotify.client.PlaybackStateChanged", "com.apple.Music.playerInfo"] {
            let n = NSString::from_str(n);
            let _: () = msg_send![center, addObserver: o, selector: sel!(heard:), name: &*n, object: std::ptr::null_mut::<AnyObject>(), suspensionBehavior: 4usize];
        }
    }
}
/// Asking a closed player would open it, so check first.
fn running(id: &str) -> bool {
    autoreleasepool(|_| unsafe { let id = NSString::from_str(id); let a: *mut AnyObject = msg_send![class!(NSRunningApplication), runningApplicationsWithBundleIdentifier: &*id]; let n: usize = msg_send![a, count]; n > 0 })
}
fn script(s: &str) -> Option<String> {
    let o = Command::new("/usr/bin/osascript").args(["-e", s]).output().ok()?;
    if !o.status.success() { crate::log(&format!("player: {}", String::from_utf8_lossy(&o.stderr).trim())); return None; }
    Some(String::from_utf8_lossy(&o.stdout).trim_end().to_string())
}
fn read(i: usize, art: &mut (String, String)) -> Option<serde_json::Value> {
    let (app, id) = PLAYERS[i];
    if !running(id) { return None; }
    let extra = if i == 0 { "artwork url of t" } else { "\"\"" };
    let r = script(&format!("tell application \"{app}\"\nif player state is stopped then return \"\"\nset t to current track\nset d to character id 31\nreturn (name of t) & d & (artist of t) & d & (player state as text) & d & (((player position) * 1000) as integer) & d & (((duration of t) * 1000) as integer) & d & ({extra})\nend tell"))?;
    let f: Vec<&str> = r.split('\u{1f}').collect();
    if f.len() < 6 || f[0].is_empty() { return None; }
    let n = |s: &str| s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0) / 1000.0;
    // Spotify gives milliseconds, Apple Music seconds.
    let (pos, dur) = (n(f[3]), if i == 0 { n(f[4]) / 1000.0 } else { n(f[4]) });
    let key = format!("{}|{}", f[0], f[1]);
    if art.0 != key { *art = (key, picture(i, f[5]).unwrap_or_default()); }
    Some(serde_json::json!({ "title": f[0], "artist": f[1], "playing": f[2] == "playing", "pos": pos, "dur": dur, "art": art.1 }))
}
fn picture(i: usize, url: &str) -> Option<String> {
    let mut b = Vec::new();
    if i == 0 {
        if !url.starts_with("https://") { return None; }
        crate::store::web().get(url).call().ok()?.body_mut().as_reader().take(8_000_000).read_to_end(&mut b).ok()?;
    } else {
        let p = std::env::temp_dir().join("keyledge-cover");
        script(&format!("tell application \"Music\" to set a to raw data of artwork 1 of current track\nset f to open for access POSIX file \"{}\" with write permission\nset eof f to 0\nwrite a to f\nclose access f", p.display()))?;
        b = std::fs::read(&p).ok()?;
        let _ = std::fs::remove_file(&p);
    }
    Some(crate::pix::data_url(if b.starts_with(&[0x89, b'P']) { "png" } else { "jpeg" }, &b))
}

pub fn start(app: AppHandle) -> Tx {
    let (tx, rx) = channel::<Msg>();
    let _ = TX.set(tx.clone());
    subscribe(); // called on the main thread, where the announcements arrive
    std::thread::spawn(move || {
        let mut cur = PLAYERS.iter().position(|p| running(p.1)).unwrap_or(0);
        let (mut art, mut next, mut on) = (Default::default(), Some(Msg::Refresh), false);
        loop {
            // While something plays, look now and then: a player that is closed says nothing.
            let msg = match next.take() { Some(m) => m, None => match rx.recv_timeout(Duration::from_secs(if on { 5 } else { 3600 })) { Ok(m) => m, Err(RecvTimeoutError::Timeout) => { if !on || running(PLAYERS[cur].1) { continue; } Msg::Refresh } Err(_) => return } };
            match msg {
                Msg::Cmd(c, pos) => {
                    let (name, id) = PLAYERS[cur];
                    if !running(id) { continue; }
                    let c = match c.as_str() { "play" => "playpause".into(), "next" => "next track".into(), "prev" => "previous track".into(), _ => format!("set player position to {}", pos as i64) };
                    script(&format!("tell application \"{name}\" to {c}"));
                    if !c.starts_with("set") { continue; }
                }
                Msg::Switched(i) => cur = i,
                Msg::Refresh => {}
            }
            std::thread::sleep(Duration::from_millis(60));
            while let Ok(m) = rx.try_recv() { if matches!(m, Msg::Cmd(..)) { next = Some(m); break; } else if let Msg::Switched(i) = m { cur = i; } }
            let v = read(cur, &mut art);
            on = v.as_ref().is_some_and(|v| v["playing"] == true);
            let _ = app.emit("media", v);
        }
    });
    Tx(tx)
}
