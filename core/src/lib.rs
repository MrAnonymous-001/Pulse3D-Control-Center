//! Platform-independent logic: nothing here touches Windows, USB or audio devices.
pub mod action;
pub mod buttons;
pub mod dsp;
pub mod mic;
pub mod mixer;
pub mod protocol;
pub mod resample;
pub mod settings;
pub mod spectrum;
