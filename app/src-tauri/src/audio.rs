// System volume and microphone mute. Hardware keys are noticed too.
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use windows::core::{implement, Result};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

pub enum Msg { Volume(f32), Mic, Report, Changed }
pub struct Tx(pub Sender<Msg>);

#[implement(IAudioEndpointVolumeCallback)]
struct Notify(Sender<Msg>);
impl IAudioEndpointVolumeCallback_Impl for Notify_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> { let _ = self.0.send(Msg::Changed); Ok(()) }
}

unsafe fn endpoint(e: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<(String, IAudioEndpointVolume)> {
    let d = e.GetDefaultAudioEndpoint(flow, eConsole)?;
    let p = d.GetId()?;
    let id = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as _));
    Ok((id, d.Activate(CLSCTX_ALL, None)?))
}

pub fn start(app: AppHandle) -> Tx {
    let (tx, rx) = channel::<Msg>();
    let me = tx.clone();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return };
        let cb: IAudioEndpointVolumeCallback = Notify(me).into();
        // [speakers, microphone]; re-checked every 3 s because the default device can change.
        let mut dev: [Option<(String, IAudioEndpointVolume)>; 2] = [None, None];
        let find = |dev: &mut [Option<(String, IAudioEndpointVolume)>; 2]| {
            let mut changed = false;
            for (i, flow) in [eRender, eCapture].into_iter().enumerate() {
                let new = endpoint(&en, flow).ok();
                if new.as_ref().map(|x| &x.0) != dev[i].as_ref().map(|x| &x.0) {
                    if let Some((_, o)) = &dev[i] { let _ = o.UnregisterControlChangeNotify(&cb); }
                    if let Some((_, n)) = &new { let _ = n.RegisterControlChangeNotify(&cb); }
                    dev[i] = new; changed = true;
                }
            }
            changed
        };
        find(&mut dev);
        let mut last = (-1i32, None);
        loop {
            let (mut show, mut force) = (true, false);
            match rx.recv_timeout(Duration::from_secs(3)) {
                Ok(Msg::Volume(v)) => if let Some((_, d)) = &dev[0] { let _ = d.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()); if v > 0.0 { let _ = d.SetMute(false, std::ptr::null()); } },
                Ok(Msg::Mic) => match &dev[1] { Some((_, d)) => { if let Ok(m) = d.GetMute() { let _ = d.SetMute(!m.as_bool(), std::ptr::null()); } } None => { let _ = app.emit("no-mic", ()); } },
                Ok(Msg::Report) => { show = false; force = true; }
                Ok(Msg::Changed) => {}
                Err(RecvTimeoutError::Timeout) => { if !find(&mut dev) { continue; } show = false; }
                Err(_) => return,
            }
            let vol = dev[0].as_ref().map_or(0, |(_, d)| if d.GetMute().map_or(false, |m| m.as_bool()) { 0 } else { (d.GetMasterVolumeLevelScalar().unwrap_or(0.0) * 100.0).round() as i32 });
            let mic = dev[1].as_ref().and_then(|(_, d)| d.GetMute().ok()).map(|m| !m.as_bool());
            if force || (vol, mic) != last {
                let _ = app.emit("audio", serde_json::json!({ "vol": vol, "mic": mic, "volChanged": show && vol != last.0, "micChanged": show && mic != last.1 }));
                last = (vol, mic);
            }
        }
    });
    Tx(tx)
}
