//! Platform-independent logic: nothing here touches Windows, USB or audio devices.
mod audio { pub mod dsp; pub mod mic; pub mod resample; pub mod spectrum; }
pub use audio::{dsp, mic, resample, spectrum};
mod device { pub mod protocol; pub mod buttons; }
pub use device::{protocol, buttons};
mod control { pub mod action; pub mod mixer; }
pub use control::{action, mixer};
mod config { pub mod settings; }
pub use config::{settings};
