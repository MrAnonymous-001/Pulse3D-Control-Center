//! Low-battery reminder: each discharge warns once.
use crate::protocol::Status;

#[derive(Debug, Default)]
pub struct BatteryAlert {
    /// The threshold already announced.
    warned: Option<u8>,
}

impl BatteryAlert {
    /// The level to announce, if a reminder is due. A `threshold` of 0 is off.
    pub fn check(&mut self, status: Status, threshold: u8) -> Option<u8> {
        match status.battery {
            Some(b) if status.headset_on && threshold > 0 && b <= threshold => {
                (self.warned.replace(threshold) != Some(threshold)).then_some(b)
            }
            Some(b) if b > threshold => {
                self.warned = None;
                None
            }
            None if status.charging => {
                self.warned = None;
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Event;

    fn status(battery: Option<u8>) -> Status {
        Status {
            headset_on: true,
            mic_muted: false,
            battery,
            charging: battery.is_none(),
            balance: 40,
            volume: 50,
            event: Event::BatteryUpdate,
        }
    }

    #[test]
    fn warns_once_per_discharge() {
        let mut alert = BatteryAlert::default();
        assert_eq!(alert.check(status(Some(30)), 20), None);
        assert_eq!(alert.check(status(Some(20)), 20), Some(20));
        assert_eq!(alert.check(status(Some(10)), 20), None);
        assert_eq!(alert.check(status(None), 20), None);
        assert_eq!(alert.check(status(Some(20)), 20), Some(20), "charging re-arms");
    }

    #[test]
    fn off_and_powered_down_are_silent() {
        let mut alert = BatteryAlert::default();
        assert_eq!(alert.check(status(Some(0)), 0), None);
        let off = Status {
            headset_on: false,
            ..status(Some(10))
        };
        assert_eq!(alert.check(off, 20), None);
    }

    #[test]
    fn a_new_threshold_warns_again() {
        let mut alert = BatteryAlert::default();
        assert!(alert.check(status(Some(10)), 20).is_some());
        assert!(alert.check(status(Some(10)), 30).is_some());
    }
}
