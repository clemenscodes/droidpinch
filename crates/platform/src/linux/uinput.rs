//! Virtual multi-touch touchscreen via uinput.
//!
//! Uses Multi-Touch Protocol Type B (slot-based). Sets
//! `INPUT_PROP_DIRECT` so libinput classifies the device as a
//! touchscreen rather than touchpad — required for Hyprland to
//! forward `wl_touch` events to the focused client (cage → waydroid).

use controller::{PinchFrame, PinchPhase, TouchscreenError, VirtualTouchscreen};
use evdev::{
  uinput::VirtualDevice, AbsInfo, AbsoluteAxisCode, AttributeSet, EventType, InputEvent, KeyCode,
  PropType, SynchronizationCode, UinputAbsSetup,
};
use settings::SETTINGS;

const SLOT_A: i32 = 0;
const SLOT_B: i32 = 1;

pub struct UinputTouch {
  device: VirtualDevice,
  next_tracking_id: i32,
  active_ids: Option<(i32, i32)>,
}

impl UinputTouch {
  pub fn try_new() -> Result<Self, TouchscreenError> {
    let max_x = SETTINGS.screen_width - 1;
    let max_y = SETTINGS.screen_height - 1;

    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_TOUCH);

    let mut props = AttributeSet::<PropType>::new();
    props.insert(PropType::DIRECT);

    let device = VirtualDevice::builder()
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .name("droidpinch")
      .with_keys(&keys)
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_properties(&props)
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_absolute_axis(&UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_MT_SLOT,
        AbsInfo::new(0, 0, 1, 0, 0, 0),
      ))
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_absolute_axis(&UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_MT_TRACKING_ID,
        AbsInfo::new(0, 0, 65535, 0, 0, 0),
      ))
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_absolute_axis(&UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_MT_POSITION_X,
        AbsInfo::new(0, 0, max_x, 0, 0, 0),
      ))
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_absolute_axis(&UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_MT_POSITION_Y,
        AbsInfo::new(0, 0, max_y, 0, 0, 0),
      ))
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .with_absolute_axis(&UinputAbsSetup::new(
        AbsoluteAxisCode::ABS_MT_PRESSURE,
        AbsInfo::new(0, 0, 255, 0, 0, 0),
      ))
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?
      .build()
      .map_err(|e| TouchscreenError::UinputOpen(e.to_string()))?;

    Ok(Self {
      device,
      next_tracking_id: 1,
      active_ids: None,
    })
  }

  fn alloc_tracking_id(&mut self) -> i32 {
    let id = self.next_tracking_id;
    self.next_tracking_id = self.next_tracking_id.wrapping_add(1);
    if self.next_tracking_id < 0 || self.next_tracking_id > 65534 {
      self.next_tracking_id = 1;
    }
    id
  }

  fn emit_down(&mut self, frame: PinchFrame) -> Result<(), TouchscreenError> {
    let id_a = self.alloc_tracking_id();
    let id_b = self.alloc_tracking_id();
    self.active_ids = Some((id_a, id_b));

    let events = [
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_A),
      abs(AbsoluteAxisCode::ABS_MT_TRACKING_ID, id_a),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_X, frame.finger_a.x),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_Y, frame.finger_a.y),
      abs(AbsoluteAxisCode::ABS_MT_PRESSURE, 60),
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_B),
      abs(AbsoluteAxisCode::ABS_MT_TRACKING_ID, id_b),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_X, frame.finger_b.x),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_Y, frame.finger_b.y),
      abs(AbsoluteAxisCode::ABS_MT_PRESSURE, 60),
      key(KeyCode::BTN_TOUCH, 1),
      syn(),
    ];

    self
      .device
      .emit(&events)
      .map_err(|e| TouchscreenError::Emit(e.to_string()))
  }

  fn emit_move(&mut self, frame: PinchFrame) -> Result<(), TouchscreenError> {
    let events = [
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_A),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_X, frame.finger_a.x),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_Y, frame.finger_a.y),
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_B),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_X, frame.finger_b.x),
      abs(AbsoluteAxisCode::ABS_MT_POSITION_Y, frame.finger_b.y),
      syn(),
    ];

    self
      .device
      .emit(&events)
      .map_err(|e| TouchscreenError::Emit(e.to_string()))
  }

  fn emit_up(&mut self) -> Result<(), TouchscreenError> {
    if self.active_ids.is_none() {
      return Ok(());
    }
    self.active_ids = None;

    let events = [
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_A),
      abs(AbsoluteAxisCode::ABS_MT_TRACKING_ID, -1),
      abs(AbsoluteAxisCode::ABS_MT_SLOT, SLOT_B),
      abs(AbsoluteAxisCode::ABS_MT_TRACKING_ID, -1),
      key(KeyCode::BTN_TOUCH, 0),
      syn(),
    ];

    self
      .device
      .emit(&events)
      .map_err(|e| TouchscreenError::Emit(e.to_string()))
  }
}

impl VirtualTouchscreen for UinputTouch {
  fn emit_phase(&mut self, phase: PinchPhase) -> Result<(), TouchscreenError> {
    match phase {
      PinchPhase::Down(f) => self.emit_down(f),
      PinchPhase::Move(f) => self.emit_move(f),
      PinchPhase::Up => self.emit_up(),
    }
  }

  fn disconnect(&mut self) -> Result<(), TouchscreenError> {
    let _ = self.emit_up();
    Ok(())
  }
}

fn abs(code: AbsoluteAxisCode, value: i32) -> InputEvent {
  InputEvent::new(EventType::ABSOLUTE.0, code.0, value)
}

fn key(code: KeyCode, value: i32) -> InputEvent {
  InputEvent::new(EventType::KEY.0, code.0, value)
}

fn syn() -> InputEvent {
  InputEvent::new(
    EventType::SYNCHRONIZATION.0,
    SynchronizationCode::SYN_REPORT.0,
    0,
  )
}
