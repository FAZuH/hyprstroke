//! Formal property harness for hyprstroke.
//!
//! Owned by `.agents/skills/verify-hyprstroke-state/SKILL.md` in the main checkout.
//! Two targets:
//!   - the chord state machine (`State::apply_event`), checked for invariants that
//!     must hold for every event sequence and every sampled config;
//!   - the wire codec (`proto::encode`/`decode`/`read_frame`), checked for
//!     roundtrip, legacy compatibility and absence of panics on arbitrary bytes.
//!
//! Run: `cargo test --test formal_state`.
//! Scope is bounded random testing (proptest), not exhaustive proof: a pass means
//! "no counterexample in the sampled cases", never "proved correct". On failure
//! keep `proptest-regressions/formal_state.txt`: it replays the case.
//! Not covered: expiry (`State::expire`) and its interaction with `held` /
//! `chord_anchor`; rendering, layout and geometry (`tests/ui.rs`); the daemon's
//! socket auth and peer-uid check (needs root); config parsing.

use std::io::Cursor;

use hyprstroke::config::Config;
use hyprstroke::key::from_code;
use hyprstroke::proto::Event;
use hyprstroke::proto::{self};
use hyprstroke::state::State;
use proptest::prelude::*;

const CODES: &[&str] = &[
    "KEY_A",
    "KEY_B",
    "KEY_C",
    "KEY_D",
    "Shift_L",
    "ControlLeft",
    "Space",
    "KEY_1",
];

fn event_strategy() -> impl Strategy<Value = Event> {
    let code = prop::sample::select(CODES.to_vec());
    prop_oneof![
        code.clone()
            .prop_map(|code| Event::KeyPress { code: code.into() }),
        code.prop_map(|code| Event::KeyRelease { code: code.into() }),
    ]
}

fn config_strategy() -> impl Strategy<Value = Config> {
    (
        any::<bool>(),                                 // combine_chords
        any::<bool>(),                                 // combine_require_modifier
        any::<bool>(),                                 // translate_shifted_keys
        any::<bool>(),                                 // lowercase_unshifted_letters
        any::<bool>(),                                 // descriptive_key_names
        any::<bool>(),                                 // deduplicate_repeated_bubbles
        prop::sample::select(vec![0u64, 1, 150, 400]), // chord_hold_ms
        prop::sample::select(vec![1usize, 2, 8, 64]),  // max_keys
    )
        .prop_map(
            |(combine, require_mod, translate, lowercase, descriptive, dedupe, hold, max)| Config {
                combine_chords: combine,
                combine_require_modifier: require_mod,
                translate_shifted_keys: translate,
                lowercase_unshifted_letters: lowercase,
                descriptive_key_names: descriptive,
                deduplicate_repeated_bubbles: dedupe,
                chord_hold_ms: hold,
                max_keys: max,
                ..Default::default()
            },
        )
}

/// Config for the label properties: every option that rewrites labels is off.
fn plain_chord_config() -> Config {
    Config {
        combine_chords: true,
        chord_hold_ms: 0,
        ..Default::default()
    }
}

fn press(code: &str) -> Event {
    Event::KeyPress { code: code.into() }
}

fn release(code: &str) -> Event {
    Event::KeyRelease { code: code.into() }
}

proptest! {
    /// P1 (ids unique) and P2 (labels non-empty) hold after every event, and a
    /// release never mutates the visible bubbles.
    #[test]
    fn state_invariants_hold_for_arbitrary_event_sequences(
        config in config_strategy(),
        events in prop::collection::vec((event_strategy(), 0.0f64..0.2), 0..30),
    ) {
        let mut state = State::new(config);
        let mut t = 0.0;
        for (event, dt) in &events {
            t += dt;
            state.set_elapsed(t);
            let before: Vec<(u64, String)> = state
                .keys
                .iter()
                .map(|shown| (shown.id, shown.key.label.clone()))
                .collect();
            let is_release = matches!(event, Event::KeyRelease { .. });
            state.apply_event(event.clone());

            let mut ids: Vec<u64> = state.keys.iter().map(|shown| shown.id).collect();
            ids.sort_unstable();
            ids.dedup();
            prop_assert_eq!(ids.len(), state.keys.len(), "duplicate ShownKey id after {:?}", event);
            for shown in &state.keys {
                prop_assert!(!shown.key.label.is_empty(), "empty label after {:?}", event);
            }
            if is_release {
                let after: Vec<(u64, String)> = state
                    .keys
                    .iter()
                    .map(|shown| (shown.id, shown.key.label.clone()))
                    .collect();
                prop_assert_eq!(after, before, "a release changed the visible bubbles");
            }
        }
    }

    /// P3: every held key has exactly one entry. After releasing every code, a
    /// fresh press starts a clean chord that names only the fresh key.
    #[test]
    fn releases_leave_no_stale_held_keys(require_modifier in any::<bool>(), keys in prop::collection::vec(prop::sample::select(CODES.to_vec()), 1..8)) {
        let mut config = plain_chord_config();
        config.combine_require_modifier = require_modifier;
        let mut state = State::new(config);
        let mut t = 0.0;
        for code in &keys {
            t += 0.01;
            state.set_elapsed(t);
            state.apply_event(press(code));
        }
        for code in CODES {
            t += 0.01;
            state.set_elapsed(t);
            state.apply_event(release(code));
        }
        state.apply_event(press("KEY_Z"));
        let last = state.keys.last().expect("a fresh press renders a bubble");
        prop_assert_eq!(last.key.label.as_str(), "Z", "stale held keys leaked into the fresh chord");
    }

    /// P4: a repeated press of a held modifier leaves the bubbles unchanged,
    /// in count, ids and labels.
    #[test]
    fn repeat_press_of_a_held_modifier_adds_no_bubble(repeats in 1usize..6) {
        let mut state = State::new(plain_chord_config());
        state.set_elapsed(0.0);
        state.apply_event(press("Shift_L"));
        let before: Vec<(u64, String)> = state
            .keys
            .iter()
            .map(|shown| (shown.id, shown.key.label.clone()))
            .collect();
        for _ in 0..repeats {
            state.apply_event(press("Shift_L"));
        }
        let after: Vec<(u64, String)> = state
            .keys
            .iter()
            .map(|shown| (shown.id, shown.key.label.clone()))
            .collect();
        prop_assert_eq!(after, before);
    }

    /// P5: a growing chord's label is exactly the held keys joined with `+`,
    /// in press order.
    #[test]
    fn chord_label_is_the_join_of_held_keys_in_press_order(keys in prop::collection::vec(prop::sample::select(vec!["KEY_A", "KEY_B", "KEY_C", "Shift_L", "ControlLeft"]), 1..6)) {
        let mut state = State::new(plain_chord_config());
        let mut expected: Vec<String> = Vec::new();
        let mut t = 0.0;
        for code in &keys {
            t += 0.01;
            state.set_elapsed(t);
            state.apply_event(press(code));
            let label = from_code(code).label;
            if !expected.contains(&label) {
                expected.push(label);
            }
            let last = state.keys.last().expect("every press renders");
            let joined = expected.join("+");
            prop_assert_eq!(last.key.label.as_str(), joined.as_str(), "after pressing {:?}", keys);
        }
    }

    /// C1: encode/decode roundtrips every event, including odd code strings.
    #[test]
    fn codec_roundtrips_arbitrary_events(code in ".*", press in any::<bool>()) {
        let event = if press { Event::KeyPress { code } } else { Event::KeyRelease { code } };
        let frame = proto::encode(&event).expect("encode");
        prop_assert_eq!(proto::decode(&frame).expect("decode"), event);
    }

    /// C2: arbitrary bytes never panic the frame decoder, and any decoded event
    /// re-encodes to a frame that decodes back to itself. Every short prefix is
    /// tried, and a length prefix is rewritten to claim one byte more than the
    /// frame holds, so the truncation paths are always exercised.
    #[test]
    fn codec_survives_arbitrary_bytes(mut bytes in prop::collection::vec(any::<u8>(), 0..256)) {
        for len in 0..=bytes.len().min(16) {
            let short = &bytes[..len];
            if let Ok(event) = proto::decode(short) {
                let frame = proto::encode(&event).expect("re-encode");
                prop_assert_eq!(proto::decode(&frame).expect("re-decode"), event);
            }
            let mut reader = Cursor::new(short.to_vec());
            if let Ok(Some(event)) = proto::read_frame(&mut reader) {
                let frame = proto::encode(&event).expect("re-encode");
                prop_assert_eq!(proto::decode(&frame).expect("re-decode"), event);
            }
        }
        if bytes.len() >= 4 {
            let declared = (bytes.len() - 4) as u32 + 1;
            bytes[..4].copy_from_slice(&declared.to_le_bytes());
            let _ = proto::decode(&bytes);
            let _ = proto::read_frame(&mut Cursor::new(bytes));
        }
    }
}
