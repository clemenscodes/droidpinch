//! Hyprland IPC helpers — shells `hyprctl -j` and parses JSON.
//!
//! Polling at scroll-event frequency is fine: scroll events are rare
//! enough that the ~2ms shell-out cost is invisible to the user.

use std::process::Command;

use controller::TouchscreenError;
use io::CursorPos;
use regex::Regex;
use serde::Deserialize;
use settings::SETTINGS;

#[derive(Debug, Deserialize)]
struct ActiveWindow {
  #[serde(default)]
  class: String,
  #[serde(default)]
  title: String,
}

#[derive(Debug, Deserialize)]
struct CursorPosRaw {
  x: i32,
  y: i32,
}

pub fn waydroid_focused() -> Result<bool, TouchscreenError> {
  let output = Command::new("hyprctl")
    .args(["-j", "activewindow"])
    .output()
    .map_err(|e| TouchscreenError::Focus(format!("spawn hyprctl: {e}")))?;

  if !output.status.success() {
    return Err(TouchscreenError::Focus(format!(
      "hyprctl exited {}",
      output.status
    )));
  }

  let win: ActiveWindow = serde_json::from_slice(&output.stdout)
    .map_err(|e| TouchscreenError::Focus(format!("parse activewindow: {e}")))?;

  let class_re = Regex::new(&SETTINGS.focus_class_regex)
    .map_err(|e| TouchscreenError::Focus(format!("class regex: {e}")))?;
  let title_re = Regex::new(&SETTINGS.focus_title_regex)
    .map_err(|e| TouchscreenError::Focus(format!("title regex: {e}")))?;

  Ok(class_re.is_match(&win.class) && title_re.is_match(&win.title))
}

pub fn cursor_position() -> Result<CursorPos, TouchscreenError> {
  let output = Command::new("hyprctl")
    .args(["cursorpos", "-j"])
    .output()
    .map_err(|e| TouchscreenError::Focus(format!("spawn hyprctl cursorpos: {e}")))?;

  if !output.status.success() {
    return Err(TouchscreenError::Focus(format!(
      "hyprctl cursorpos exited {}",
      output.status
    )));
  }

  let raw: CursorPosRaw = serde_json::from_slice(&output.stdout)
    .map_err(|e| TouchscreenError::Focus(format!("parse cursorpos: {e}")))?;

  Ok(CursorPos { x: raw.x, y: raw.y })
}
