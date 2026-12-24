// System volume and microphone mute. The keyboard's volume keys are noticed too.
use std::ffi::c_void;
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};

pub enum Msg { Volume(f32), Mic, Report, Changed }
pub struct Tx(pub Sender<Msg>);

#[repr(C)]
#[derive(Clone, Copy)]
struct Prop { sel: u32, scope: u32, el: u32 }
type Listener = extern "C" fn(u32, u32, *const Prop, *mut c_void) -> i32;
#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(id: u32, p: *const Prop, qs: u32, q: *const c_void, size: *mut u32, out: *mut c_void) -> i32;
    fn AudioObjectSetPropertyData(id: u32, p: *const Prop, qs: u32, q: *const c_void, size: u32, data: *const c_void) -> i32;
    fn AudioObjectIsPropertySettable(id: u32, p: *const Prop, out: *mut u8) -> i32;
    fn AudioObjectAddPropertyListener(id: u32, p: *const Prop, f: Listener, data: *mut c_void) -> i32;
    fn AudioObjectRemovePropertyListener(id: u32, p: *const Prop, f: Listener, data: *mut c_void) -> i32;
}
const fn p(sel: &[u8; 4], scope: &[u8; 4]) -> Prop { Prop { sel: u32::from_be_bytes(*sel), scope: u32::from_be_bytes(*scope), el: 0 } }
const VOL: Prop = p(b"vmvc", b"outp");
const MUTE: Prop = p(b"mute", b"outp");
const MIC_MUTE: Prop = p(b"mute", b"inpt");
const MIC_VOL: Prop = p(b"vmvc", b"inpt");
const DEFAULT: [Prop; 2] = [p(b"dOut", b"glob"), p(b"dIn ", b"glob")];

fn get<T: Copy + Default>(id: u32, p: Prop) -> Option<T> {
    let (mut v, mut n) = (T::default(), std::mem::size_of::<T>() as u32);
    (id != 0 && unsafe { AudioObjectGetPropertyData(id, &p, 0, std::ptr::null(), &mut n, &mut v as *mut T as _) } == 0).then_some(v)
}
fn set<T: Copy>(id: u32, p: Prop, v: T) -> bool { unsafe { AudioObjectSetPropertyData(id, &p, 0, std::ptr::null(), std::mem::size_of::<T>() as u32, &v as *const T as _) == 0 } }
fn can(id: u32, p: Prop) -> bool { let mut y = 0u8; id != 0 && unsafe { AudioObjectIsPropertySettable(id, &p, &mut y) } == 0 && y != 0 }

static TX: OnceLock<Sender<Msg>> = OnceLock::new();
extern "C" fn changed(_: u32, _: u32, _: *const Prop, _: *mut c_void) -> i32 { if let Some(t) = TX.get() { let _ = t.send(Msg::Changed); } 0 }
fn follow(id: u32, on: bool, list: &[Prop]) {
    if id != 0 { for p in list { unsafe { if on { AudioObjectAddPropertyListener(id, p, changed, std::ptr::null_mut()); } else { AudioObjectRemovePropertyListener(id, p, changed, std::ptr::null_mut()); } } } }
}
/// Some microphones cannot be muted, but their level can go to zero.
fn mic_on(id: u32) -> Option<bool> {
    if can(id, MIC_MUTE) { return get::<u32>(id, MIC_MUTE).map(|m| m == 0); }
    if can(id, MIC_VOL) { return get::<f32>(id, MIC_VOL).map(|v| v > 0.0); }
    None
}

pub fn start(app: AppHandle) -> Tx {
    let (tx, rx) = channel::<Msg>();
    let _ = TX.set(tx.clone());
    std::thread::spawn(move || {
        follow(1, true, &DEFAULT);
        // [speakers, microphone]
        let mut dev = [0u32; 2];
        let watched: [&[Prop]; 2] = [&[VOL, MUTE], &[MIC_MUTE, MIC_VOL]];
        let (mut last, mut level) = ((-1i32, None), 0.75f32);
        let mut first = true;
        loop {
            let msg = if first { Msg::Report } else { match rx.recv() { Ok(m) => m, Err(_) => return } };
            first = false;
            let mut switched = false;
            for i in 0..2 {
                let now = get::<u32>(1, DEFAULT[i]).unwrap_or(0);
                if now != dev[i] { follow(dev[i], false, watched[i]); follow(now, true, watched[i]); dev[i] = now; switched = true; }
            }
            let (mut show, mut force) = (!switched, false);
            match msg {
                Msg::Volume(v) => {
                    if !can(dev[0], VOL) { let _ = app.emit("no-vol", ()); force = true; show = false; }
                    else { set(dev[0], VOL, v.clamp(0.0, 1.0)); if v > 0.0 && can(dev[0], MUTE) { set(dev[0], MUTE, 0u32); } }
                }
                Msg::Mic => match mic_on(dev[1]) {
                    None => { let _ = app.emit("no-mic", ()); }
                    Some(on) if can(dev[1], MIC_MUTE) => { set(dev[1], MIC_MUTE, on as u32); }
                    Some(true) => { level = get(dev[1], MIC_VOL).unwrap_or(level); set(dev[1], MIC_VOL, 0f32); }
                    Some(false) => { set(dev[1], MIC_VOL, level.max(0.1)); }
                },
                Msg::Report => { show = false; force = true; }
                Msg::Changed => {}
            }
            let vol = if get::<u32>(dev[0], MUTE) == Some(1) { 0 } else { get::<f32>(dev[0], VOL).map_or(100, |v| (v * 100.0).round() as i32) };
            let mic = mic_on(dev[1]);
            if force || (vol, mic) != last {
                let _ = app.emit("audio", serde_json::json!({ "vol": vol, "mic": mic, "volChanged": show && vol != last.0, "micChanged": show && mic != last.1 }));
                last = (vol, mic);
            }
        }
    });
    Tx(tx)
}
