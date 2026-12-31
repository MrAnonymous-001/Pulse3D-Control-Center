//! Public-API tests: the contract with the interface and behaviour across modules.
use p3d_core::{action::Action, buttons, mixer, protocol, settings::Settings};
use std::collections::BTreeMap;

#[test]
fn every_interface_message_deserialises() {
    for line in include_str!("data/actions.jsonl").lines() {
        if let Err(e) = serde_json::from_str::<Action>(line) {
            panic!("{e}: {line}");
        }
    }
}

#[test]
fn parser_never_panics_on_any_short_input() {
    for len in 0..12 {
        for fill in [0x00, 0x11, 0x80, 0xB0, 0xFF] {
            let _ = protocol::parse(&vec![fill; len]);
        }
    }
}

#[test]
fn balance_always_leaves_one_side_at_full_volume() {
    for balance in 0..=u8::MAX {
        let (game, chat) = mixer::gains(balance);
        assert!((0.0..=1.0).contains(&game) && (0.0..=1.0).contains(&chat));
        assert_eq!(game.max(chat), 1.0);
    }
}

#[test]
fn mixer_off_with_no_history_changes_nothing() {
    let live = [("game.exe".to_string(), 0.7)];
    let plan = mixer::plan(false, 0, &live, &BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new());
    assert!(plan.set.is_empty() && plan.remember.is_empty());
}

#[test]
fn stepping_stays_in_range() {
    let mut balance = 40;
    for _ in 0..20 {
        balance = buttons::step(balance, buttons::Button::Chat);
    }
    assert_eq!(balance, 80);
}

#[test]
fn builtin_presets_are_already_sanitised() {
    for preset in Settings::default().presets {
        assert_eq!(preset.params.clone().sanitised(), preset.params, "{}", preset.name);
    }
}
