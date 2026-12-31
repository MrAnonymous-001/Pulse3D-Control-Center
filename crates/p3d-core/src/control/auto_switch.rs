//! Follows the program in front: apply its preset, then put the earlier sound back.
use crate::{dsp::Params, settings::Settings};

#[derive(Debug, PartialEq)]
pub enum Switch {
    Apply(String),
    Restore { params: Box<Params>, preset: String },
}

#[derive(Debug, Default)]
pub struct AutoSwitch {
    /// The sound in place before the first automatic switch, unsaved edits included.
    before: Option<(Params, String)>,
    applied: String,
    foreground: String,
}

impl AutoSwitch {
    /// `foreground` is `None` when it can't be told, or when our own window is in front,
    /// so editing a preset doesn't switch away from it.
    pub fn step(&mut self, enabled: bool, foreground: Option<&str>, s: &Settings) -> Option<Switch> {
        if !enabled {
            self.before = None;
            self.foreground.clear();
            return None;
        }
        let exe = foreground.filter(|exe| *exe != self.foreground)?;
        self.foreground = exe.to_string();
        match s.preset_for(exe) {
            Some(target) => {
                self.before.get_or_insert_with(|| (s.params.clone(), s.preset.clone()));
                self.applied.clone_from(&target.name);
                Some(Switch::Apply(target.name.clone()))
            }
            None => {
                // A preset picked by hand since the switch wins.
                let (params, preset) = self.before.take().filter(|_| s.preset == self.applied)?;
                Some(Switch::Restore {
                    params: Box::new(params),
                    preset,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply;

    fn settings() -> Settings {
        let mut s = Settings::default();
        apply::set_preset_apps(&mut s, "Gaming", &["game.exe".into()]);
        s
    }

    #[test]
    fn switches_in_and_restores_unsaved_edits() {
        let mut s = settings();
        let mut auto = AutoSwitch::default();
        s.params.bass = 5.0;
        assert_eq!(
            auto.step(true, Some("game.exe"), &s),
            Some(Switch::Apply("Gaming".into()))
        );
        apply::apply_preset(&mut s, "Gaming");
        match auto.step(true, Some("browser.exe"), &s) {
            Some(Switch::Restore { params, preset }) => assert_eq!((params.bass, preset.as_str()), (5.0, "Flat")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_hand_picked_preset_wins() {
        let mut s = settings();
        let mut auto = AutoSwitch::default();
        auto.step(true, Some("game.exe"), &s);
        apply::apply_preset(&mut s, "Gaming");
        apply::choose_preset(&mut s, "Music");
        assert_eq!(auto.step(true, Some("browser.exe"), &s), None);
    }

    #[test]
    fn same_program_and_unknown_foreground_do_nothing() {
        let s = settings();
        let mut auto = AutoSwitch::default();
        assert!(auto.step(true, Some("game.exe"), &s).is_some());
        assert_eq!(auto.step(true, Some("game.exe"), &s), None);
        assert_eq!(auto.step(true, None, &s), None);
    }

    #[test]
    fn disabled_forgets_everything() {
        let s = settings();
        let mut auto = AutoSwitch::default();
        auto.step(true, Some("game.exe"), &s);
        assert_eq!(auto.step(false, Some("x.exe"), &s), None);
        assert_eq!(auto.step(true, Some("x.exe"), &s), None, "nothing left to restore");
    }
}
