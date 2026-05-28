fn main() -> Result<(), Box<dyn std::error::Error>> {
  #[cfg(target_os = "linux")]
  {
    platform::linux::Touchscreen::run()
  }
  #[cfg(not(target_os = "linux"))]
  {
    Err("droidpinch only supports Linux".into())
  }
}
