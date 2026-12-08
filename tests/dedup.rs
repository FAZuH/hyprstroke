use hyprstroke::config::Config;
use hyprstroke::key::Key;
use hyprstroke::proto::Event;
use hyprstroke::state::State;

fn dedup_state(combine_chords: bool) -> State {
    let mut config = Config::default();
    config.deduplicate_repeated_bubbles = true;
    config.combine_chords = combine_chords;
    config.dedupe_letters = true;
    State::new(config)
}

#[test]
fn dedupe_letters_defaults_off() {
    assert!(!Config::default().dedupe_letters);
    let config: Config = toml::from_str("deduplicate_repeated_bubbles = true").unwrap();
    assert!(!config.dedupe_letters);
}

fn press(state: &mut State, code: &str) {
    state.apply_event(Event::KeyPress { code: code.into() });
}

fn release(state: &mut State, code: &str) {
    state.apply_event(Event::KeyRelease { code: code.into() });
}

#[test]
fn dedup_counts_repeated_keys() {
    let mut state = dedup_state(false);
    state.set_elapsed(0.0);
    state.feed(Key::character("A"));
    let first_at = state.keys[0].at;
    state.set_elapsed(0.1);
    state.feed(Key::character("A"));
    state.set_elapsed(0.2);
    state.feed(Key::character("A"));
    state.set_elapsed(0.3);
    state.feed(Key::character("A"));

    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.labels(), "A x4");
    assert_eq!(state.keys[0].repeat_count, 4);
    assert_eq!(
        state.keys[0].at, first_at,
        "a repeat must not restart the timer"
    );
}

#[test]
fn dedup_off_keeps_repeats() {
    let mut state = State::new(Config::default());
    state.feed(Key::character("A"));
    state.feed(Key::character("A"));
    state.feed(Key::character("A"));
    state.feed(Key::character("A"));

    assert_eq!(state.keys.len(), 4);
    assert_eq!(state.labels(), "AAAA");
}

#[test]
fn dedup_does_not_extend_lifetime() {
    let mut state = dedup_state(false);
    state.set_elapsed(0.0);
    state.feed(Key::character("A"));
    let first_at = state.keys[0].at;
    state.set_elapsed(0.5);
    state.feed(Key::character("A"));
    state.set_elapsed(1.0);
    state.feed(Key::character("A"));

    assert_eq!(state.keys[0].at, first_at);
    assert!(
        state.expire(1.3),
        "the bubble must expire from its first press"
    );
    assert!(state.keys.is_empty());
}

#[test]
fn dedup_is_consecutive_only() {
    let mut state = dedup_state(false);
    state.feed(Key::character("A"));
    state.feed(Key::character("S"));
    state.feed(Key::character("A"));

    assert_eq!(state.keys.len(), 3);
    assert_eq!(state.labels(), "ASA");
}

#[test]
fn dedup_identical_chords() {
    let mut state = dedup_state(true);
    state.set_elapsed(0.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.2);
    press(&mut state, "KeyS");
    release(&mut state, "KeyS");
    release(&mut state, "ControlLeft");

    state.set_elapsed(1.4);
    press(&mut state, "ControlLeft");
    state.set_elapsed(1.6);
    press(&mut state, "KeyS");

    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.labels(), "Ctrl+S x2");
    assert_eq!(state.keys[0].repeat_count, 2);
}

#[test]
fn three_key_chord_repeat_dedup_uses_current_base_label() {
    let mut state = dedup_state(true);
    state.set_elapsed(0.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(0.2);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(0.4);
    press(&mut state, "KeyT");
    let first_at = state.keys[0].at;
    release(&mut state, "KeyT");
    release(&mut state, "ShiftLeft");
    release(&mut state, "ControlLeft");

    state.set_elapsed(1.0);
    press(&mut state, "ControlLeft");
    state.set_elapsed(1.2);
    press(&mut state, "ShiftLeft");
    state.set_elapsed(1.4);
    press(&mut state, "KeyT");

    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.labels(), "Ctrl+Shift+T x2");
    assert_eq!(state.keys[0].repeat_count, 2);
    assert_eq!(
        state.keys[0].at, first_at,
        "dedup must not refresh the survivor's lifetime"
    );
}
