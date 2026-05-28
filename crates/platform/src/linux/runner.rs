//! Main event loop. One discrete pinch gesture per (coalesced) batch
//! of scroll ticks. Each gesture is a complete DOWN → MOVEs → UP
//! sequence with substantial motion, so Android's gesture detector
//! commits to "pinch" rather than dropping to tap/long-press.

use std::{
  sync::{mpsc, Arc, Mutex},
  thread,
  time::{Duration, Instant},
};

use bindings::{PinchDirection, TRIGGER_MAP};
use controller::{build_pinch, VirtualTouchscreen};
use io::Trigger;
use settings::SETTINGS;

use super::{
  focus::{cursor_position, waydroid_focused},
  reader::{open_wheel_devices, spawn_listeners},
  uinput::UinputTouch,
};

struct Emitter {
  device: Arc<Mutex<UinputTouch>>,
  step: Duration,
  last_emit: Instant,
}

impl Emitter {
  fn new(device: Arc<Mutex<UinputTouch>>) -> Self {
    Self {
      device,
      step: Duration::from_millis(SETTINGS.pinch_step_ms),
      last_emit: Instant::now() - Duration::from_secs(1),
    }
  }

  fn emit(&mut self, phase: controller::PinchPhase) {
    let since = Instant::now().duration_since(self.last_emit);
    if since < self.step {
      thread::sleep(self.step - since);
    }
    if let Err(e) = self.device.lock().unwrap().emit_phase(phase) {
      eprintln!("droidpinch: emit failed: {e}");
    }
    self.last_emit = Instant::now();
  }
}

pub struct Touchscreen;

impl Touchscreen {
  pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("droidpinch: starting");

    let touch = Arc::new(Mutex::new(UinputTouch::try_new()?));
    eprintln!("droidpinch: virtual touchscreen created");

    let devices = open_wheel_devices()?;

    let mut emitter = Emitter::new(Arc::clone(&touch));

    let (tx, rx) = mpsc::channel();
    spawn_listeners(devices, tx);

    let signal_touch = Arc::clone(&touch);
    ctrlc::set_handler(move || {
      eprintln!("droidpinch: stopping");
      let _ = signal_touch.lock().unwrap().disconnect();
      std::process::exit(0);
    })?;

    eprintln!("droidpinch: ready — scroll wheel inside Waydroid window to zoom");

    let max_coalesce = SETTINGS.max_coalesce_ticks.max(1);
    let ticks_per_full = SETTINGS.ticks_per_full_pinch.max(1) as f32;

    while let Ok(first_trigger) = rx.recv() {
      let mut net_ticks: i32 = signed_for(first_trigger);
      let mut batched: u32 = 1;
      while batched < max_coalesce {
        let Ok(extra) = rx.try_recv() else { break };
        net_ticks += signed_for(extra);
        batched += 1;
      }
      eprintln!("droidpinch[run]: net_ticks={} batched={}", net_ticks, batched);

      if net_ticks == 0 {
        continue;
      }

      match waydroid_focused() {
        Ok(true) => {}
        Ok(false) => {
          eprintln!("droidpinch[run]: waydroid not focused");
          continue;
        }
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

      let outward = net_ticks > 0;
      let magnitude = net_ticks.unsigned_abs() as f32 / ticks_per_full;
      eprintln!(
        "droidpinch[run]: pinch outward={} magnitude={:.2} at ({},{})",
        outward, magnitude, cursor.x, cursor.y
      );

      let phases = build_pinch(cursor, magnitude, outward);
      for phase in phases {
        emitter.emit(phase);
      }
    }

    Ok(())
  }
}

fn signed_for(trigger: Trigger) -> i32 {
  let Some(direction) = TRIGGER_MAP.get(&trigger).copied() else {
    return 0;
  };
  if direction == PinchDirection::Out {
    1
  } else {
    -1
  }
}
