//! Find and read the physical mouse via evdev. Emits a `Trigger` per
//! scroll-wheel tick over an unbounded channel.
//!
//! Listens to `REL_WHEEL_HI_RES` when the device exposes it (most
//! modern mice do, especially ones with free-spin wheels), falling
//! back to `REL_WHEEL` otherwise. High-resolution values are
//! accumulated and quantized into "ticks" at the 120-unit threshold
//! (the kernel convention: 120 hi-res units = one notch click).

use std::{sync::mpsc::Sender, thread, time::Duration};

use controller::TouchscreenError;
use evdev::{Device, EventSummary, RelativeAxisCode};
use io::Trigger;

const HI_RES_THRESHOLD: i32 = 120;

fn has_axis(dev: &Device, axis: RelativeAxisCode) -> bool {
  dev
    .supported_relative_axes()
    .map(|a| a.contains(axis))
    .unwrap_or(false)
}

pub fn open_wheel_devices() -> Result<Vec<Device>, TouchscreenError> {
  let mut found = Vec::new();
  for (path, dev) in evdev::enumerate() {
    if has_axis(&dev, RelativeAxisCode::REL_WHEEL) {
      let hires = has_axis(&dev, RelativeAxisCode::REL_WHEEL_HI_RES);
      eprintln!(
        "droidpinch: listening on {} ({}) hi_res={}",
        path.display(),
        dev.name().unwrap_or("?"),
        hires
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

pub fn spawn_listeners(devices: Vec<Device>, tx: Sender<Trigger>) {
  for mut dev in devices {
    let use_hires = has_axis(&dev, RelativeAxisCode::REL_WHEEL_HI_RES);
    let tx = tx.clone();

    thread::spawn(move || {
      let mut hi_res_accum: i32 = 0;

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
          let EventSummary::RelativeAxis(_, code, value) = ev.destructure() else {
            continue;
          };
          if value == 0 {
            continue;
          }

          if use_hires && code == RelativeAxisCode::REL_WHEEL_HI_RES {
            hi_res_accum += value;
            eprintln!(
              "droidpinch[evdev]: REL_WHEEL_HI_RES {} accum={}",
              value, hi_res_accum
            );
            while hi_res_accum.abs() >= HI_RES_THRESHOLD {
              let dir = if hi_res_accum > 0 { 1 } else { -1 };
              hi_res_accum -= dir * HI_RES_THRESHOLD;
              let trigger = if dir > 0 {
                Trigger::WheelUp
              } else {
                Trigger::WheelDown
              };
              eprintln!("droidpinch[evdev]: emitting {:?}", trigger);
              if tx.send(trigger).is_err() {
                return;
              }
            }
          } else if !use_hires && code == RelativeAxisCode::REL_WHEEL {
            let trigger = if value > 0 {
              Trigger::WheelUp
            } else {
              Trigger::WheelDown
            };
            eprintln!("droidpinch[evdev]: REL_WHEEL {} → {:?}", value, trigger);
            if tx.send(trigger).is_err() {
              return;
            }
          }
        }
      }
    });
  }
}
