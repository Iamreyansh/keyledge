// Battery, charger and screen brightness. Windows calls us on change, so nothing is polled.
use serde_json::json;
use std::ffi::c_void;
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::*;
use windows::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_CALLBACK;

static APP: OnceLock<AppHandle> = OnceLock::new();

unsafe extern "system" fn changed(_: *const c_void, kind: u32, data: *const c_void) -> u32 {
    if kind != 0x8013 || data.is_null() { return 0; } // PBT_POWERSETTINGCHANGE
    let s = &*(data as *const POWERBROADCAST_SETTING);
    let Some(app) = APP.get() else { return 0 };
    if s.PowerSetting == GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS {
        if s.DataLength >= 4 { let _ = app.emit("brightness", std::ptr::read_unaligned(s.Data.as_ptr() as *const u32)); }
    } else { let _ = app.emit("battery", battery()); }
    0
}
#[tauri::command]
pub fn battery() -> serde_json::Value {
    let mut p = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut p) }.is_err() || p.BatteryFlag & 128 != 0 || p.BatteryLifePercent > 100 { return json!(null); }
    json!({ "pct": p.BatteryLifePercent, "ac": p.ACLineStatus == 1 })
}
pub fn start(app: AppHandle) {
    let _ = APP.set(app);
    for g in [&GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS, &GUID_BATTERY_PERCENTAGE_REMAINING, &GUID_ACDC_POWER_SOURCE] {
        // Kept for the life of the program.
        let p = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(changed), Context: std::ptr::null_mut() }));
        let mut h = std::ptr::null_mut();
        let r = unsafe { PowerSettingRegisterNotification(g, DEVICE_NOTIFY_CALLBACK, HANDLE(p as *mut _ as _), &mut h) };
        if r.0 != 0 { crate::log(&format!("power notification failed {}", r.0)); }
    }
}
