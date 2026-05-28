use std::{
  path::PathBuf,
  sync::{LazyLock, OnceLock},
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
#[serde(rename_all = "snake_case", default)]
pub struct TouchscreenSettings {
  pub screen_width: i32,
  pub screen_height: i32,

  /// Finger half-spread at the start of a pinch (pixels per side from cursor).
  pub pinch_radius_start_px: i32,
  /// Finger half-spread at the end of a full-magnitude pinch.
  pub pinch_radius_max_px: i32,

  /// Number of interpolated MOVE frames between DOWN and UP.
  pub pinch_steps: u32,
  /// Inter-frame delay (ms). Tunes finger velocity Android sees.
  pub pinch_step_ms: u64,

  /// How many scroll ticks compound into one full-magnitude pinch.
  /// Lower = zoom faster per tick. Higher = finer zoom granularity.
  pub ticks_per_full_pinch: u32,

  /// Max ticks to coalesce into one pinch gesture. Extra ticks queue
  /// for the next pinch. Bounds the per-gesture magnitude.
  pub max_coalesce_ticks: u32,

  pub focus_class_regex: String,
  pub focus_title_regex: String,
}

impl Default for TouchscreenSettings {
  fn default() -> Self {
    Self {
      screen_width: 3840,
      screen_height: 2160,
      pinch_radius_start_px: 120,
      pinch_radius_max_px: 800,
      pinch_steps: 10,
      pinch_step_ms: 8,
      ticks_per_full_pinch: 3,
      max_coalesce_ticks: 6,
      focus_class_regex: "^wlroots$".into(),
      focus_title_regex: "^Waydroid$".into(),
    }
  }
}

pub static SETTINGS: LazyLock<TouchscreenSettings> = LazyLock::new(|| {
  config()
    .clone()
    .try_deserialize()
    .expect("invalid config file")
});
