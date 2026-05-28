//! Find and read the physical mouse via evdev. Emits a `Trigger` per
//! scroll-wheel tick over an unbounded channel.

use std::{
  sync::mpsc::Sender,
  thread,
  time::{Duration, Instant},
};

use controller::TouchscreenError;
use evdev::{Device, EventSummary, RelativeAxisCode};
use io::Trigger;
use settings::SETTINGS;

/// Walk `/dev/input/event*` and pick devices that report `REL_WHEEL`.
/// We listen to *all* such devices simultaneously, so plugging a
/// different mouse Just Works.
pub fn open_wheel_devices() -> Result<Vec<Device>, TouchscreenError> {
  let mut found = Vec::new();
  for (path, dev) in evdev::enumerate() {
    let has_wheel = dev
      .supported_relative_axes()
      .map(|axes| axes.contains(RelativeAxisCode::REL_WHEEL))
      .unwrap_or(false);

    if has_wheel {
      eprintln!(
        "droidpinch: listening on {} ({})",
        path.display(),
        dev.name().unwrap_or("?")
      );
      found.push(dev);
    }
  }

  if found.is_empty() {
    return Err(TouchscreenError::Evdev(
      "no input device with REL_WHEEL found — add user to `input` group?".into(),
    ));
  }

  Ok(found)
}

/// Spawn one thread per device, each fetching events and pushing
/// `Trigger`s through `tx`. Coalesces multiple wheel ticks that arrive
/// within the cooldown window into one logical tick.
pub fn spawn_listeners(devices: Vec<Device>, tx: Sender<Trigger>) {
  for mut dev in devices {
    let tx = tx.clone();
    thread::spawn(move || {
      let cooldown = SETTINGS.pinch_cooldown();
      let mut last_emit: Option<Instant> = None;

      loop {
        let events = match dev.fetch_events() {
          Ok(e) => e,
          Err(e) => {
            eprintln!("droidpinch: evdev read error: {e}");
            thread::sleep(Duration::from_millis(100));
            continue;
          }
        };

        for ev in events {
          if let EventSummary::RelativeAxis(_, code, value) = ev.destructure() {
            if code == RelativeAxisCode::REL_WHEEL && value != 0 {
              let trigger = if value > 0 {
                Trigger::WheelUp
              } else {
                Trigger::WheelDown
              };

              let now = Instant::now();
              if last_emit.map(|t| now.duration_since(t) < cooldown).unwrap_or(false) {
                continue;
              }
              last_emit = Some(now);

              if tx.send(trigger).is_err() {
                return;
              }
            }
          }
        }
      }
    });
  }
}
