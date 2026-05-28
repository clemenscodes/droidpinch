use crate::{PinchPhase, TouchscreenError};
use io::CursorPos;

/// Implemented by the platform backend — knows how to create a virtual
/// touchscreen and how to read mouse + focus + cursor state.
pub trait PlatformTouchscreenOps {
  type VirtualDevice: VirtualTouchscreen;

  fn create_virtual_touchscreen() -> Result<Self::VirtualDevice, TouchscreenError>;
  fn cursor_position() -> Result<CursorPos, TouchscreenError>;
  fn waydroid_focused() -> Result<bool, TouchscreenError>;
}

/// Implemented by the uinput-backed virtual touchscreen.
pub trait VirtualTouchscreen: Send + 'static {
  fn emit_phase(&mut self, phase: PinchPhase) -> Result<(), TouchscreenError>;
  fn disconnect(&mut self) -> Result<(), TouchscreenError>;
}

/// Top-level entry point. The binary calls `Touchscreen::run()`.
pub trait TouchscreenManager {
  type Ops: PlatformTouchscreenOps;

  fn run() -> Result<(), Box<dyn std::error::Error>>;
}
