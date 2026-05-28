use io::CursorPos;
use settings::SETTINGS;

/// A single multi-touch frame: two contact points at known positions.
#[derive(Debug, Clone, Copy)]
pub struct PinchFrame {
  pub finger_a: CursorPos,
  pub finger_b: CursorPos,
}

#[derive(Debug, Clone, Copy)]
pub enum PinchPhase {
  Down(PinchFrame),
  Move(PinchFrame),
  Up,
}

/// Build a complete discrete pinch gesture: DOWN → interpolated MOVEs → UP.
///
/// - `outward = true`  → fingers start close, end far apart (pinch out, Android zoom-in)
/// - `outward = false` → fingers start far apart, end close together (pinch in, Android zoom-out)
///
/// `magnitude` scales how far the fingers travel. 1.0 = full range
/// (`pinch_radius_start_px` ↔ `pinch_radius_max_px`). >1.0 over-extends
/// (clamped to a safety ceiling); <1.0 is partial range. Coalescing N
/// scroll ticks into one batch uses `magnitude = N / ticks_per_full_pinch`.
pub fn build_pinch(cursor: CursorPos, magnitude: f32, outward: bool) -> Vec<PinchPhase> {
  let r_start = SETTINGS.pinch_radius_start_px as f32;
  let r_max = SETTINGS.pinch_radius_max_px as f32;
  let steps = SETTINGS.pinch_steps.max(2) as usize;
  let mag = magnitude.clamp(0.1, 4.0);

  let travel = (r_max - r_start) * mag;

  let (r_from, r_to) = if outward {
    (r_start, r_start + travel)
  } else {
    (r_start + travel, r_start)
  };

  let mut phases = Vec::with_capacity(steps + 2);

  let initial = frame_at(cursor, r_from);
  phases.push(PinchPhase::Down(initial));

  for i in 1..=steps {
    let t = i as f32 / steps as f32;
    let r = r_from + (r_to - r_from) * t;
    phases.push(PinchPhase::Move(frame_at(cursor, r)));
  }

  phases.push(PinchPhase::Up);
  phases
}

fn frame_at(cursor: CursorPos, radius: f32) -> PinchFrame {
  let max_x = SETTINGS.screen_width - 1;
  let max_y = SETTINGS.screen_height - 1;
  let dx = radius.round().max(20.0) as i32;

  PinchFrame {
    finger_a: CursorPos {
      x: (cursor.x - dx).clamp(0, max_x),
      y: cursor.y.clamp(0, max_y),
    },
    finger_b: CursorPos {
      x: (cursor.x + dx).clamp(0, max_x),
      y: cursor.y.clamp(0, max_y),
    },
  }
}
