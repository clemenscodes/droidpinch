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

/// Generates a sequence of multi-touch frames that simulate a pinch
/// gesture centered on `cursor`. Magnitude is in `[0.0, 1.0]` — full
/// magnitude moves fingers from `pinch_radius_start_px` to
/// `pinch_radius_max_px`.
///
/// `outward = true` produces a pinch-out (zoom in): fingers move apart.
/// `outward = false` produces a pinch-in (zoom out): fingers move together,
/// starting at max radius and shrinking to start radius.
pub fn build_pinch(cursor: CursorPos, magnitude: f32, outward: bool) -> Vec<PinchPhase> {
  let settings = &*SETTINGS;
  let steps = settings.pinch_steps.max(1) as usize;
  let mag = magnitude.clamp(0.0, 1.0);

  let r_start = settings.pinch_radius_start_px as f32;
  let r_max = settings.pinch_radius_max_px as f32;

  let (r_from, r_to) = if outward {
    (r_start, r_start + (r_max - r_start) * mag)
  } else {
    (r_start + (r_max - r_start) * mag, r_start)
  };

  let mut out: Vec<PinchPhase> = Vec::with_capacity(steps + 2);

  let initial = frame_at(cursor, r_from, settings);
  out.push(PinchPhase::Down(initial));

  for i in 1..=steps {
    let t = i as f32 / steps as f32;
    let r = r_from + (r_to - r_from) * t;
    out.push(PinchPhase::Move(frame_at(cursor, r, settings)));
  }

  out.push(PinchPhase::Up);
  out
}

fn frame_at(cursor: CursorPos, radius: f32, settings: &settings::TouchscreenSettings) -> PinchFrame {
  let max_x = settings.screen_width - 1;
  let max_y = settings.screen_height - 1;

  // Horizontal pinch — most natural for CoC's camera-pan axis.
  let dx = radius.round() as i32;

  let ax = (cursor.x - dx).clamp(0, max_x);
  let ay = cursor.y.clamp(0, max_y);
  let bx = (cursor.x + dx).clamp(0, max_x);
  let by = cursor.y.clamp(0, max_y);

  PinchFrame {
    finger_a: CursorPos { x: ax, y: ay },
    finger_b: CursorPos { x: bx, y: by },
  }
}
