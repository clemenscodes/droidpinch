use std::{
  path::PathBuf,
  sync::{LazyLock, OnceLock},
  time::Duration,
};

use config::{Config, File};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};

fn config() -> &'static Config {
  static CONFIG: OnceLock<Config> = OnceLock::new();
  CONFIG.get_or_init(|| {
    let mut builder = Config::builder();

    if let Some(base_dirs) = BaseDirs::new() {
      let mut config_path = PathBuf::from(base_dirs.config_dir());
      config_path.push("droidpinch/droidpinch.toml");

      if !config_path.exists() {
        if let Some(parent) = config_path.parent() {
          std::fs::create_dir_all(parent).unwrap();
        }

        let default_settings = TouchscreenSettings::default();

        let toml_str = toml::to_string_pretty(&default_settings)
          .expect("failed to serialize default config");

        std::fs::write(&config_path, toml_str).expect("failed to write default config file");
      }

      builder = builder.add_source(File::with_name(config_path.to_str().unwrap()).required(true));
    }

    builder.build().unwrap()
  })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TouchscreenSettings {
  pub screen_width: i32,
  pub screen_height: i32,

  pub pinch_duration_ms: u64,
  pub pinch_steps: u32,

  pub pinch_radius_start_px: i32,
  pub pinch_radius_max_px: i32,

  pub ticks_per_full_pinch: u32,

  pub pinch_cooldown_ms: u64,

  pub focus_class_regex: String,
  pub focus_title_regex: String,
}

impl Default for TouchscreenSettings {
  fn default() -> Self {
    Self {
      screen_width: 3840,
      screen_height: 2160,
      pinch_duration_ms: 80,
      pinch_steps: 8,
      pinch_radius_start_px: 40,
      pinch_radius_max_px: 400,
      ticks_per_full_pinch: 4,
      pinch_cooldown_ms: 20,
      focus_class_regex: "^wlroots$".into(),
      focus_title_regex: "^Waydroid$".into(),
    }
  }
}

impl TouchscreenSettings {
  pub fn pinch_duration(&self) -> Duration {
    Duration::from_millis(self.pinch_duration_ms)
  }

  pub fn pinch_cooldown(&self) -> Duration {
    Duration::from_millis(self.pinch_cooldown_ms)
  }

  pub fn step_delay(&self) -> Duration {
    Duration::from_millis(self.pinch_duration_ms / self.pinch_steps.max(1) as u64)
  }
}

pub static SETTINGS: LazyLock<TouchscreenSettings> = LazyLock::new(|| {
  config()
    .clone()
    .try_deserialize()
    .expect("invalid config file")
});
