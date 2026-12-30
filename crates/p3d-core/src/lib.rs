//! Platform-independent logic: nothing here touches Windows, USB or audio devices.
mod audio;
pub use audio::{dsp, mic, resample, spectrum};
mod device;
pub use device::{buttons, protocol, summary};
mod control;
pub use control::{action, apply, auto_switch, battery, mixer};
mod config;
pub use config::settings;
