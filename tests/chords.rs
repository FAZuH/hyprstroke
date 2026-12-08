use hyprstroke::config::Config;
use hyprstroke::key::KeyKind;
use hyprstroke::proto::Event;
use hyprstroke::state::State;

fn press(state: &mut State, code: &str) {
    state.apply_event(Event::KeyPress { code: code.into() });
}

fn release(state: &mut State, code: &str) {
    state.apply_event(Event::KeyRelease { code: code.into() });
}

fn chord_state() -> State {
    let config = Config {
        combine_chords: true,
        ..Default::default()
    };
    State::new(config)
}

#[test]
fn overlapping_shift_and_s_produce_one_chord_bubble() {
    let mut state = chord_state();
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");

    assert_eq!(state.separations_len(), 1, "a chord must be one bubble");
    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.labels(), "Shift+S");
}

#[test]
fn chord_hold_ms_controls_when_a_held_key_joins_the_next() {
    let labels_at = |hold_ms: u64| {
        let config = Config {
            combine_chords: true,
            chord_hold_ms: hold_ms,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.set_elapsed(0.0);
        press(&mut state, "ShiftLeft");
        state.set_elapsed(0.2);
        press(&mut state, "KeyS");
        state.labels()
    };
    assert_eq!(
        labels_at(150),
        "Shift+S",
        "a 150ms hold forms a chord at a 200ms gap"
    );
    assert_eq!(
        labels_at(400),
        "ShiftS",
        "a 400ms hold does not form a + chord at a 200ms gap"
    );
}

#[test]
fn released_chord_stays_one_bubble_and_expires_as_one() {
    let mut state = chord_state();
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");
    release(&mut state, "KeyS");
    release(&mut state, "ShiftLeft");

    assert_eq!(state.separations_len(), 1, "release must not emit a bubble");
    assert_eq!(
        state.labels(),
        "Shift+S",
        "release must not erase the chord label"
    );
    // The merge refreshed the anchor's activity time to 0.2s.
    assert!(state.expire(1.5), "the chord must expire as one");
    assert!(state.keys.is_empty());
}

#[test]
fn non_overlapping_keys_produce_separate_bubbles() {
    let mut state = chord_state();

    press(&mut state, "KeyJ");
    release(&mut state, "KeyJ");
    press(&mut state, "KeyK");

    assert_eq!(
        state.separations_len(),
        2,
        "each key must get its own bubble"
    );
    assert_eq!(state.labels(), "JK");
}

#[test]
fn three_overlapping_keys_join_in_press_order() {
    let mut state = chord_state();
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.4);
    press(&mut state, "KeyS");

    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.labels(), "Shift+Ctrl+S");
}

#[test]
fn combine_chords_off_keeps_legacy_per_press_behavior() {
    let mut state = State::new(Config::default());

    press(&mut state, "ShiftLeft");
    press(&mut state, "KeyS");
    release(&mut state, "ShiftLeft");
    release(&mut state, "KeyS");

    assert_eq!(
        state.separations_len(),
        2,
        "releases must be ignored when off"
    );
    assert_eq!(state.labels(), "ShiftS");
}

#[test]
fn auto_repeat_of_a_held_key_does_not_add_another_bubble() {
    let mut state = chord_state();

    press(&mut state, "KeyA");
    press(&mut state, "KeyA");

    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.labels(), "A");
}

#[test]
fn descriptive_names_use_word_labels_in_a_chord() {
    let config = Config {
        combine_chords: true,
        descriptive_key_names: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "Minus");

    assert_eq!(state.labels(), "Shift+Minus");
}

#[test]
fn growing_a_chord_reuses_the_anchor_shown_key() {
    let mut state = chord_state();
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    let first = state.keys[0].clone();
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");

    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.keys[0].id, first.id, "anchor id must not change");
    assert_eq!(state.keys[0].combo_id, first.combo_id);
    assert_eq!(state.keys[0].combo_at, first.combo_at);
    assert_eq!(
        state.keys[0].at, first.at,
        "growing a chord must not rebase its arrival time; lifetime ages from combo_at"
    );
    assert_eq!(state.keys[0].key.kind, KeyKind::Character);
}

#[test]
fn an_expired_anchor_is_replaced_by_a_fresh_chord_bubble() {
    let mut state = chord_state();
    state.set_elapsed(0.0);

    press(&mut state, "ShiftLeft");
    assert!(state.expire(1.3));
    assert!(state.keys.is_empty());

    state.set_elapsed(1.3);
    press(&mut state, "KeyS");

    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.labels(), "Shift+S");
}

fn fast_typing_state(combine_chords: bool) -> State {
    let config = Config {
        combine_chords,
        separate_by_space: true,
        key_lifetime_ms: 1200,
        ..Default::default()
    };
    State::new(config)
}

fn growing_combo_dies_one_lifetime_after_its_first_key(combine_chords: bool) {
    let mut state = fast_typing_state(combine_chords);
    let codes = [
        "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK",
    ];
    let mut t = 0.0;
    for _ in 0..3 {
        for code in codes {
            state.set_elapsed(t);
            press(&mut state, code);
            release(&mut state, code);
            t += 0.04;
            state.set_elapsed(t);
            state.expire_elapsed();
        }
    }

    assert!(
        t < 1.0,
        "every key must arrive inside the 1200ms lifetime, got {t}"
    );
    assert_eq!(
        state.separations_len(),
        1,
        "the 24 keys must stay in one combo"
    );
    assert_eq!(
        state.keys.len(),
        24,
        "the growing combo must keep every key"
    );

    let birth = state.keys[0].combo_at;
    state.set_elapsed(birth + 1.15);
    assert!(
        !state.expire_elapsed(),
        "a combo younger than one lifetime must not expire"
    );
    assert_eq!(state.keys.len(), 24);

    state.set_elapsed(birth + 1.25);
    assert!(
        state.expire_elapsed(),
        "the combo must expire one lifetime after its first key, not after its last"
    );
    assert!(
        state.keys.is_empty(),
        "the whole combo must disappear at once, got {:?}",
        state.labels()
    );
    assert_eq!(state.separations_len(), 0);
}

#[test]
fn growing_combo_expires_one_lifetime_after_its_first_key() {
    growing_combo_dies_one_lifetime_after_its_first_key(true);
}

#[test]
fn growing_combo_with_chords_off_expires_one_lifetime_after_its_first_key() {
    growing_combo_dies_one_lifetime_after_its_first_key(false);
}

#[test]
fn held_chord_does_not_expire_while_more_keys_join() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");

    let codes = [
        "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK",
    ];
    let mut t = 0.0;
    for _ in 0..5 {
        for code in codes {
            t += 0.2;
            state.set_elapsed(t);
            press(&mut state, code);
            let expected = format!("Shift+{}", &code[3..]);
            assert_eq!(
                state.keys.last().map(|k| k.key.label.as_str()),
                Some(expected.as_str()),
                "the arriving chord must be visible"
            );
            release(&mut state, code);
            state.expire_elapsed();
            assert!(
                state.keys.iter().any(|k| k.key.label == expected),
                "the newest chord must not expire while keys keep arriving"
            );
        }
    }
    assert!((t - 8.0).abs() < 1e-6);
    assert_eq!(
        state.keys.last().map(|k| k.key.label.as_str()),
        Some("Shift+K"),
        "the last completed chord should still be visible"
    );
    assert!(
        !state.expire_elapsed(),
        "a chord that just received a key must not expire"
    );

    release(&mut state, "ShiftLeft");
    state.set_elapsed(t + 1.3);
    assert!(
        state.expire_elapsed(),
        "the chords must expire once keys stop"
    );
    assert!(state.keys.is_empty());
}

#[test]
fn fast_taps_do_not_combine() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "KeyT");
    state.set_elapsed(0.05);
    press(&mut state, "KeyE");
    state.set_elapsed(0.10);
    press(&mut state, "KeyS");

    assert_eq!(
        state.keys.len(),
        3,
        "fast overlapping taps must stay separate"
    );
    assert_eq!(state.separations_len(), 3);
    assert_eq!(state.labels(), "TES");
    assert!(
        !state.labels().contains('+'),
        "fast taps must not form a chord"
    );
}

#[test]
fn deliberate_hold_then_press_combines() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");

    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.labels(), "Shift+S");
}

#[test]
fn held_chord_label_follows_current_press_order_on_repress() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "KeyT");
    state.set_elapsed(0.2);
    press(&mut state, "KeyE");
    state.set_elapsed(0.4);
    press(&mut state, "KeyS");
    assert_eq!(state.labels(), "T+E+S");

    release(&mut state, "KeyT");
    state.set_elapsed(0.6);
    press(&mut state, "KeyT");

    // Releasing T completed the first chord; a later deliberate press starts a
    // new bubble with the current press order instead of rewriting the old one.
    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["T+E+S", "E+S+T"]);
}

#[test]
fn chord_order_follows_current_press_sequence() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.2);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.4);
    press(&mut state, "KeyT");
    assert_eq!(state.labels(), "Ctrl+Shift+T");

    release(&mut state, "ShiftLeft");
    release(&mut state, "KeyT");
    state.set_elapsed(0.6);
    press(&mut state, "Alt");
    state.set_elapsed(0.8);
    press(&mut state, "KeyT");

    // Releasing Shift and T completed the first chord; Ctrl stayed held, so the
    // new chord accumulates in its own bubble and the first one stays visible.
    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Ctrl+Shift+T", "Ctrl+Alt+T"]);
}

#[test]
fn releasing_chord_keys_keeps_the_label_until_a_new_key_arrives() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.2);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.4);
    press(&mut state, "KeyV");
    assert_eq!(state.labels(), "Ctrl+Shift+V");

    release(&mut state, "ShiftLeft");
    release(&mut state, "KeyV");
    assert_eq!(
        state.labels(),
        "Ctrl+Shift+V",
        "release must not erase the chord label"
    );

    state.set_elapsed(0.6);
    press(&mut state, "Alt");
    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Ctrl+Shift+V", "Ctrl+Alt"]);
}

#[test]
fn fast_taps_then_deliberate_press_does_not_duplicate_keys() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "KeyT");
    state.set_elapsed(0.05);
    press(&mut state, "KeyE");
    state.set_elapsed(0.10);
    press(&mut state, "KeyS");
    state.set_elapsed(0.20);
    press(&mut state, "KeyD");

    assert_eq!(
        state.keys.len(),
        1,
        "held keys must consolidate into one chord bubble"
    );
    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.labels(), "T+E+S+D");
}

#[test]
fn held_base_not_duplicated_after_late_deliberate_press() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.10);
    press(&mut state, "KeyA");
    state.set_elapsed(0.20);
    press(&mut state, "KeyB");

    assert_eq!(
        state.keys.len(),
        1,
        "Shift must not remain in a separate bubble"
    );
    assert_eq!(state.labels(), "Shift+A+B");
}

#[test]
fn releasing_keys_changes_neither_label_nor_activity() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");
    let anchor_at = state.keys[0].at;

    release(&mut state, "ShiftLeft");
    assert_eq!(
        state.labels(),
        "Shift+S",
        "release must not rewrite the chord label"
    );
    assert_eq!(state.keys[0].at, anchor_at, "release is not key activity");

    state.set_elapsed(0.4);
    press(&mut state, "KeyA");
    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Shift+S", "S+A"]);
}

#[test]
fn releasing_then_pressing_accumulates_chords_instead_of_replacing() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "MetaLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");

    release(&mut state, "KeyA");
    state.set_elapsed(0.4);
    press(&mut state, "KeyQ");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Super+A", "Super+Q"]);
}

#[test]
fn held_modifier_accumulates_after_partial_release() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.2);
    press(&mut state, "Alt");
    state.set_elapsed(0.4);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "Ctrl+Alt+A");

    release(&mut state, "Alt");
    release(&mut state, "KeyA");
    state.set_elapsed(0.6);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.8);
    press(&mut state, "KeyV");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Ctrl+Alt+A", "Ctrl+Shift+V"]);
}

#[test]
fn completed_chords_expire_on_their_own_timers() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "MetaLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");

    release(&mut state, "KeyA");
    state.set_elapsed(0.4);
    press(&mut state, "KeyQ");

    assert!(!state.expire(1.1), "neither chord is a lifetime old yet");
    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["Super+A", "Super+Q"]);

    assert!(state.expire(1.25), "the older chord should expire first");
    assert_eq!(
        state.labels(),
        "Super+Q",
        "the newer chord keeps its own timer"
    );

    assert!(
        state.expire(1.65),
        "the newer chord expires on its own schedule"
    );
    assert!(state.keys.is_empty());
}

#[test]
fn dedup_still_counts_two_identical_consecutive_chords_as_x2() {
    let config = Config {
        combine_chords: true,
        deduplicate_repeated_bubbles: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");
    release(&mut state, "KeyA");
    release(&mut state, "ShiftLeft");

    state.set_elapsed(0.4);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.6);
    press(&mut state, "KeyA");

    assert_eq!(state.labels(), "Shift+A x2");
    assert_eq!(state.keys.len(), 1);
}

#[test]
fn translate_shifted_keys_shows_the_typed_symbol() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KEY_4");
    assert_eq!(state.labels(), "$");
}

#[test]
fn translate_shifted_keys_shows_uppercase_letter() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "A");
}

#[test]
fn translate_shifted_keys_off_keeps_the_legacy_chord_label() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: false,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KEY_4");
    assert_eq!(state.labels(), "Shift+4");
}

#[test]
fn lowercase_unshifted_letters_lowers_a_letter_without_shift() {
    let config = Config {
        combine_chords: true,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "a");
}

#[test]
fn lowercase_applies_when_chords_require_a_modifier() {
    let config = Config {
        combine_chords: true,
        combine_require_modifier: true,
        lowercase_unshifted_letters: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "a");
}

#[test]
fn lowercase_with_required_modifier_keeps_shifted_letter_uppercase() {
    let config = Config {
        combine_chords: true,
        combine_require_modifier: true,
        lowercase_unshifted_letters: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "A");
}

#[test]
fn lowercase_unshifted_letters_keeps_uppercase_when_shift_is_held() {
    let config = Config {
        combine_chords: true,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "Shift+A");
}

#[test]
fn lowercase_and_translate_together_still_show_shifted_symbol() {
    let config = Config {
        combine_chords: true,
        lowercase_unshifted_letters: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KEY_4");
    assert_eq!(state.labels(), "$");
}

#[test]
fn lowercase_and_translate_together_show_uppercase_letter_under_shift() {
    let config = Config {
        combine_chords: true,
        lowercase_unshifted_letters: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "A");
}

#[test]
fn lowercase_unshifted_letters_defaults_to_uppercase() {
    let mut state = chord_state();
    state.set_elapsed(0.0);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "A");
}

#[test]
fn lowercase_unshifted_letters_applies_to_non_chord_bubbles() {
    let config = Config {
        combine_chords: false,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    press(&mut state, "KeyA");
    assert_eq!(state.labels(), "a", "per-key bubbles honor lowercase too");
}

#[test]
fn translate_shifted_keys_fast_tap_shows_symbol() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "KEY_1");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["!"], "fast Shift+1 must be one translated bubble");
}

#[test]
fn translate_shifted_keys_fast_tap_shows_uppercase_letter() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "KeyA");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["A"], "fast Shift+A must be one translated bubble");
}

#[test]
fn translate_shifted_keys_off_fast_tap_keeps_shift_component() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: false,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "KeyA");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Shift", "A"],
        "legacy fast-tap labels must not change"
    );
}

#[test]
fn lowercase_fast_tap_plain_letter_still_lowercases() {
    let config = Config {
        combine_chords: true,
        lowercase_unshifted_letters: true,
        translate_shifted_keys: false,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "KeyA");

    assert_eq!(state.labels(), "a");
}

#[test]
fn translate_shifted_keys_fast_tap_keeps_each_translated_key() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "KeyA");
    state.set_elapsed(0.10);
    press(&mut state, "KeyS");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(
        labels,
        ["A", "S"],
        "each fast translated key needs its own bubble"
    );
}

#[test]
fn num_row_codes_translate_under_shift_on_fast_tap() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "Num1");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["!"], "fast Shift+Num1 must translate to !");
}

#[test]
fn num_row_codes_translate_under_shift_on_deliberate_hold() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: true,
        lowercase_unshifted_letters: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.2);
    press(&mut state, "Num1");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(labels, ["!"], "deliberate Shift+Num1 must translate to !");
}

#[test]
fn num_row_codes_keep_legacy_labels_without_translation() {
    let config = Config {
        combine_chords: true,
        translate_shifted_keys: false,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_elapsed(0.0);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.05);
    press(&mut state, "Num1");

    let labels: Vec<&str> = state.keys.iter().map(|k| k.key.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Shift", "1"],
        "legacy Shift+Num1 labels must not change"
    );
}
