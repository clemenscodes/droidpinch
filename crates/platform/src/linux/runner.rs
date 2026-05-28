//! Main event loop. Wires evdev reader → focus check → pinch state
//! machine → uinput touchscreen.

use std::{
  sync::{mpsc, Arc, Mutex},
  thread,
};

use bindings::{PinchDirection, TRIGGER_MAP};
use controller::{build_pinch, VirtualTouchscreen};
use settings::SETTINGS;

use super::{
  focus::{cursor_position, waydroid_focused},
  reader::{open_wheel_devices, spawn_listeners},
  uinput::UinputTouch,
};

pub struct Touchscreen;

impl Touchscreen {
  pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("droidpinch: starting");

    let touch = Arc::new(Mutex::new(UinputTouch::try_new()?));
    eprintln!("droidpinch: virtual touchscreen created");

    let devices = open_wheel_devices()?;

    let (tx, rx) = mpsc::channel();
    spawn_listeners(devices, tx);

    let signal_touch = Arc::clone(&touch);
    ctrlc::set_handler(move || {
      eprintln!("droidpinch: stopping");
      let _ = signal_touch.lock().unwrap().disconnect();
      std::process::exit(0);
    })?;

    eprintln!("droidpinch: ready — scroll wheel inside Waydroid window to zoom");

    while let Ok(trigger) = rx.recv() {
      let Some(direction) = TRIGGER_MAP.get(&trigger).copied() else {
        continue;
      };

      match waydroid_focused() {
        Ok(true) => {}
        Ok(false) => continue,
        Err(e) => {
          eprintln!("droidpinch: focus query failed: {e}");
          continue;
        }
      }

      let cursor = match cursor_position() {
        Ok(p) => p,
        Err(e) => {
          eprintln!("droidpinch: cursor query failed: {e}");
          continue;
        }
      };

      let outward = direction == PinchDirection::Out;
      let magnitude = 1.0 / SETTINGS.ticks_per_full_pinch.max(1) as f32;

      let frames = build_pinch(cursor, magnitude, outward);

      run_gesture(&touch, frames);
    }

    Ok(())
  }
}

fn run_gesture(touch: &Arc<Mutex<UinputTouch>>, frames: Vec<controller::PinchPhase>) {
  let step_delay = SETTINGS.step_delay();
  for phase in frames {
    let is_up = matches!(phase, controller::PinchPhase::Up);
    {
      let mut guard = touch.lock().unwrap();
      if let Err(e) = guard.emit_phase(phase) {
        eprintln!("droidpinch: emit failed: {e}");
        return;
      }
    }
    if !is_up {
      thread::sleep(step_delay);
    }
  }
}
