//! Process-wide COM lifetime.
use windows::Win32::System::Com::CoIncrementMTAUsage;

/// Keep COM loaded until the process ends. Call before the first use of the audio library.
///
/// `cpal` caches one device enumerator for the whole process, but shuts COM down when the thread
/// that first used it exits. If nothing else holds COM open, the next use of that enumerator is an
/// access violation. This leaves the caller's apartment alone, so Qt can still set up its own.
pub fn keep_com_alive() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: takes no pointers. The cookie is deliberately never handed back.
        if let Err(e) = unsafe { CoIncrementMTAUsage() } {
            log::warn!("Could not keep COM loaded: {e}");
        }
    });
}
