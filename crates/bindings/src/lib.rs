use std::{collections::HashMap, sync::LazyLock};

use directories::BaseDirs;
use io::Trigger;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinchDirection {
  /// Two-finger pinch outward — Android interprets as zoom in.
  Out,
  /// Two-finger pinch inward — Android interprets as zoom out.
  In,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bindings {
  #[serde(default = "default_pinch_out")]
  pub pinch_out: Vec<Trigger>,
  #[serde(default = "default_pinch_in")]
  pub pinch_in: Vec<Trigger>,
}

fn default_pinch_out() -> Vec<Trigger> {
  vec![Trigger::WheelUp]
}

fn default_pinch_in() -> Vec<Trigger> {
  vec![Trigger::WheelDown]
}

impl Default for Bindings {
  fn default() -> Self {
    Self {
      pinch_out: default_pinch_out(),
      pinch_in: default_pinch_in(),
    }
  }
}

pub static TRIGGER_MAP: LazyLock<HashMap<Trigger, PinchDirection>> = LazyLock::new(|| {
  let path = BaseDirs::new()
    .expect("no base dirs")
    .config_dir()
    .join("droidpinch/bindings.toml");

  let bindings: Bindings = if !path.exists() {
    let bindings = Bindings::default();
    let toml = toml::to_string(&bindings).expect("failed to serialize default bindings");
    std::fs::create_dir_all(path.parent().unwrap()).expect("failed to create config directory");
    std::fs::write(&path, toml).expect("failed to write default bindings file");
    bindings
  } else {
    match std::fs::read_to_string(&path)
      .ok()
      .and_then(|s| toml::from_str::<Bindings>(&s).ok())
    {
      Some(b) => b,
      None => {
        eprintln!("Failed to load bindings from {:?}, falling back to defaults", path);
        Bindings::default()
      }
    }
  };

  let mut map = HashMap::new();
  for t in &bindings.pinch_out {
    map.insert(*t, PinchDirection::Out);
  }
  for t in &bindings.pinch_in {
    map.insert(*t, PinchDirection::In);
  }
  map
});
