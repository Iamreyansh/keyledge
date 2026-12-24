// Battery and charger, for MacBooks. A desktop Mac has none, so nothing runs there.
use serde_json::{json, Value};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[tauri::command(async)]
pub fn battery() -> Value {
    let Ok(o) = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output() else { return json!(null) };
    parse(&String::from_utf8_lossy(&o.stdout))
}
fn parse(s: &str) -> Value {
    let Some(l) = s.lines().find(|l| l.contains("InternalBattery")) else { return json!(null) };
    let Some(pct) = l.split('%').next().and_then(|x| x.rsplit(|c: char| !c.is_ascii_digit()).next()).and_then(|x| x.parse::<u32>().ok()) else { return json!(null) };
    json!({ "pct": pct, "ac": s.contains("'AC Power'") })
}
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last = battery();
        while !last.is_null() {
            std::thread::sleep(Duration::from_secs(15));
            let now = battery();
            if now != last && !now.is_null() { let _ = app.emit("battery", &now); last = now; }
        }
    });
}
#[cfg(test)]
mod tests {
    #[test]
    fn reads_pmset() {
        assert_eq!(super::parse("Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t87%; charging; 0:40 remaining"), serde_json::json!({ "pct": 87, "ac": true }));
        assert_eq!(super::parse("Now drawing from 'AC Power'\n"), serde_json::json!(null));
    }
}
