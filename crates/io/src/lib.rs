use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
  WheelUp,
  WheelDown,
}

impl std::fmt::Display for Trigger {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::WheelUp => "wheel_up",
      Self::WheelDown => "wheel_down",
    })
  }
}

impl std::str::FromStr for Trigger {
  type Err = String;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "wheel_up" => Ok(Self::WheelUp),
      "wheel_down" => Ok(Self::WheelDown),
      other => Err(format!("unknown trigger: {other}")),
    }
  }
}

#[derive(Debug, Clone, Copy)]
pub struct CursorPos {
  pub x: i32,
  pub y: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollTick {
  pub trigger: Trigger,
  pub cursor: CursorPos,
}
