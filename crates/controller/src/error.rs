use thiserror::Error;

#[derive(Debug, Error)]
pub enum TouchscreenError {
  #[error("failed to open uinput device: {0}")]
  UinputOpen(String),

  #[error("failed to emit input event: {0}")]
  Emit(String),

  #[error("evdev error: {0}")]
  Evdev(String),

  #[error("focus query failed: {0}")]
  Focus(String),

  #[error("other: {0}")]
  Other(String),
}

impl From<std::io::Error> for TouchscreenError {
  fn from(value: std::io::Error) -> Self {
    Self::Emit(value.to_string())
  }
}
