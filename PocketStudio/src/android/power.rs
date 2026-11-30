//! Battery saver and heat awareness for the editor's frame limit.
//!
//! A phone that runs the editor at 60 FPS for a few minutes warms up, the
//! system's thermal governor then cuts the clocks on its own, and the
//! frame rate falls further and less evenly than if the app had stepped
//! down first. `PowerManager.getCurrentThermalStatus` (API 29) says how
//! close the phone is to that, and `PowerManager.isPowerSaveMode` says the
//! user asked Android to save battery. [`adjust`] lowers the frame limit
//! (Performance > Editor frame limit, app.rs `pace_frame`) accordingly:
//! the numbers are `rustudio_core::rustudio_settings::power_ceiling`, the
//! setting that turns it off is Performance > Battery and heat saver
//! (`RUSTUDIO_PERF_POWER=off`). The state is asked every few seconds, not
//! every frame; a device without the service, or a call that fails, leaves
//! the limit as it was.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

use jni::{jni_sig, jni_str};

use super::jni::{sdk_int, system_service, with_activity};

/// How often the phone is asked.
const POLL: Duration = Duration::from_secs(5);

static LAST_POLL: Mutex<Option<Instant>> = Mutex::new(None);
static SAVER: AtomicBool = AtomicBool::new(false);
static THERMAL: AtomicI32 = AtomicI32::new(0);

/// `(battery saver on, thermal status)` from the PowerManager.
fn query() -> Result<(bool, i32), String> {
    with_activity(|env, activity| {
        let power = system_service(env, activity, "power")?;
        if power.is_null() {
            return Ok((false, 0));
        }
        let saver = env.call_method(&power, jni_str!("isPowerSaveMode"), jni_sig!("()Z"), &[])?.z()?;
        let thermal = if sdk_int() >= 29 {
            env.call_method(&power, jni_str!("getCurrentThermalStatus"), jni_sig!("()I"), &[])?.i()?
        } else {
            0
        };
        Ok((saver, thermal))
    })
}

/// Asks the phone when the last answer is [`POLL`] old.
fn refresh() {
    {
        let mut last = LAST_POLL.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < POLL) {
            return;
        }
        *last = Some(Instant::now());
    }
    match query() {
        Ok((saver, thermal)) => {
            let was = (SAVER.swap(saver, Ordering::Relaxed), THERMAL.swap(thermal, Ordering::Relaxed));
            if was != (saver, thermal) {
                log::info!("power: battery saver {}, thermal status {thermal}", if saver { "on" } else { "off" });
            }
        }
        Err(e) => log::debug!("power: state unavailable ({e})"),
    }
}

/// The frame limit (None: unlimited) after the battery and heat saver: the
/// lower of `limit` and the ceiling for the phone's state, or `limit`
/// itself when the saver is off or the phone is cool.
pub fn adjust(limit: Option<f32>) -> Option<f32> {
    if !rustudio_core::rustudio_settings::power_adaptive() {
        return limit;
    }
    refresh();
    let ceiling = rustudio_core::rustudio_settings::power_ceiling(SAVER.load(Ordering::Relaxed), THERMAL.load(Ordering::Relaxed));
    match ceiling {
        Some(cap) => Some(limit.map_or(cap, |l| l.min(cap))),
        None => limit,
    }
}
