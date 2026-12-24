// Now playing, through the media sessions Windows already keeps for Spotify, browsers and others.
use base64::Engine;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::DataReader;

pub enum Msg { Refresh, Switched, Cmd(String, f64) }
pub struct Tx(pub Sender<Msg>);

fn watch(s: &Session, tx: &Sender<Msg>) {
    let (a, b, c) = (tx.clone(), tx.clone(), tx.clone());
    let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = a.send(Msg::Refresh); Ok(()) }));
    let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| { let _ = b.send(Msg::Refresh); Ok(()) }));
    let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = c.send(Msg::Refresh); Ok(()) }));
}

fn read(s: &Session, art: &mut (String, String)) -> windows::core::Result<serde_json::Value> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let (title, artist) = (p.Title()?.to_string(), p.Artist()?.to_string());
    let key = format!("{title}|{artist}");
    if art.0 != key || art.1.is_empty() {
        let img = (|| -> windows::core::Result<String> {
            let st = p.Thumbnail()?.OpenReadAsync()?.join()?;
            let n = st.Size()? as u32;
            let r = DataReader::CreateDataReader(&st)?;
            r.LoadAsync(n)?.join()?;
            let mut b = vec![0u8; n as usize];
            r.ReadBytes(&mut b)?;
            let kind = if b.starts_with(&[0x89, b'P']) { "png" } else { "jpeg" };
            Ok(format!("data:image/{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
        })().unwrap_or_default();
        *art = (key, img);
    }
    let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
    let (mut pos, mut dur) = (0.0, 0.0);
    if let Ok(t) = s.GetTimelineProperties() {
        pos = t.Position()?.Duration as f64 / 1e7;
        dur = t.EndTime()?.Duration as f64 / 1e7;
        // Position is only as fresh as its last update (100 ns ticks since 1601).
        let upd = t.LastUpdatedTime()?.UniversalTime as f64 / 1e7 - 11_644_473_600.0;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
        if playing && dur > 0.0 && upd > 0.0 { pos = (pos + (now - upd).max(0.0)).min(dur); }
    }
    Ok(serde_json::json!({ "title": title, "artist": artist, "playing": playing, "pos": pos, "dur": dur, "art": art.1 }))
}

pub fn start(app: AppHandle) -> Tx {
    let (tx, rx) = channel::<Msg>();
    let me = tx.clone();
    std::thread::spawn(move || {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let Ok(m) = Manager::RequestAsync().and_then(|a| a.join()) else { crate::log("media sessions unavailable"); return };
        let t = me.clone();
        let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| { let _ = t.send(Msg::Switched); Ok(()) }));
        let mut cur = m.GetCurrentSession().ok();
        if let Some(s) = &cur { watch(s, &me); }
        let mut art = Default::default();
        let mut next = Some(Msg::Refresh);
        loop {
            let Some(msg) = next.take().or_else(|| rx.recv().ok()) else { return };
            match msg {
                Msg::Cmd(c, pos) => { if let Some(s) = &cur {
                    let r = match c.as_str() { "play" => s.TryTogglePlayPauseAsync(), "next" => s.TrySkipNextAsync(), "prev" => s.TrySkipPreviousAsync(), _ => s.TryChangePlaybackPositionAsync((pos * 1e7) as i64) };
                    let _ = r.and_then(|a| a.join());
                } continue; }
                Msg::Switched => { cur = m.GetCurrentSession().ok(); if let Some(s) = &cur { watch(s, &me); } }
                Msg::Refresh => {}
            }
            // Several events arrive together; read once for all of them.
            std::thread::sleep(Duration::from_millis(40));
            while let Ok(m2) = rx.try_recv() { if !matches!(m2, Msg::Refresh) { next = Some(m2); break; } }
            let v = cur.as_ref().and_then(|s| read(s, &mut art).ok()).filter(|v| v["title"] != "");
            let _ = app.emit("media", v);
        }
    });
    Tx(tx)
}
