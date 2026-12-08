use hyprstroke::config::Config;
use hyprstroke::key::Key;
use hyprstroke::key::from_code;
use hyprstroke::state::State;
use hyprstroke::view::combo_label;

fn feed_all(state: &mut State, labels: &[&str]) {
    for label in labels {
        state.feed(Key::character(*label));
    }
}

fn separated_state(separation_size: usize, max_keys: usize) -> State {
    let config = Config {
        separate_by_max_keys: true,
        separation_size,
        max_keys,
        key_lifetime_ms: 1200,
        ..Default::default()
    };
    State::new(config)
}

#[test]
fn each_fed_key_gets_a_distinct_monotonic_id() {
    let mut state = State::new(Config::default());
    feed_all(&mut state, &["a", "b", "c"]);
    let ids: Vec<u64> = state.keys.iter().map(|shown| shown.id).collect();
    assert!(ids[0] < ids[1], "ids must increase in feed order: {ids:?}");
    assert!(ids[1] < ids[2], "ids must increase in feed order: {ids:?}");
}

#[test]
fn expiring_oldest_key_leaves_survivor_id_and_combo_id_unchanged() {
    let mut state = State::new(Config::default());
    state.set_elapsed(0.0);
    state.feed(Key::character("a"));
    state.set_elapsed(0.5);
    state.feed(Key::character("b"));
    state.set_elapsed(1.0);
    state.feed(Key::character("c"));

    let survivor_id = state.keys[1].id;
    let survivor_combo = state.keys[1].combo_id;

    assert!(state.expire(1.3), "oldest key should expire");
    assert_eq!(state.labels(), "bc");
    assert_eq!(state.keys[0].id, survivor_id);
    assert_eq!(state.keys[0].combo_id, survivor_combo);
}

#[test]
fn keys_in_one_combo_share_a_combo_id_and_next_combo_gets_a_fresh_id() {
    let mut state = separated_state(3, 8);
    feed_all(&mut state, &["a", "b", "c", "d", "e", "f"]);
    let combos: Vec<u64> = state.keys.iter().map(|shown| shown.combo_id).collect();
    assert_eq!(combos[0], combos[1]);
    assert_eq!(combos[0], combos[2]);
    assert_eq!(combos[3], combos[4]);
    assert_eq!(combos[3], combos[5]);
    assert_ne!(
        combos[0], combos[3],
        "a new combo must get a fresh combo_id"
    );
}

#[test]
fn expire_drops_the_whole_oldest_combo_and_keeps_the_second() {
    let mut state = separated_state(3, 8);
    state.set_elapsed(0.0);
    state.feed(Key::character("a"));
    state.set_elapsed(0.3);
    state.feed(Key::character("b"));
    state.set_elapsed(0.6);
    state.feed(Key::character("c"));
    state.set_elapsed(1.5);
    state.feed(Key::character("d"));
    state.set_elapsed(1.8);
    state.feed(Key::character("e"));
    state.set_elapsed(2.1);
    state.feed(Key::character("f"));

    let second_combo = state.combo_id_for_separation(1);
    assert!(
        state.expire(1.81),
        "the oldest combo's last key aged past the lifetime"
    );
    assert_eq!(
        state.labels(),
        "def",
        "late keys must leave with their combo"
    );
    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.combo_id_for_separation(0), second_combo);
}

#[test]
fn combo_id_for_separation_follows_the_surviving_combo_after_expiry() {
    let mut state = separated_state(3, 8);
    state.set_elapsed(0.0);
    state.feed(Key::character("a"));
    state.set_elapsed(0.3);
    state.feed(Key::character("b"));
    state.set_elapsed(0.6);
    state.feed(Key::character("c"));
    state.set_elapsed(1.5);
    state.feed(Key::character("d"));
    state.set_elapsed(1.8);
    state.feed(Key::character("e"));
    state.set_elapsed(2.1);
    state.feed(Key::character("f"));

    let first_combo = state.combo_id_for_separation(0);
    let second_combo = state.combo_id_for_separation(1);
    assert_eq!(first_combo, state.keys[0].combo_id);
    assert_ne!(first_combo, second_combo);

    assert!(
        state.expire(1.81),
        "the oldest combo's last key aged past the lifetime"
    );
    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.combo_id_for_separation(0), second_combo);
}

#[test]
fn expire_keeps_separated_bubble_intact_until_its_timer_lapses() {
    let mut state = separated_state(3, 8);
    state.set_elapsed(0.0);
    state.feed(Key::character("a"));
    state.set_elapsed(0.1);
    state.feed(Key::character("b"));
    state.set_elapsed(0.2);
    state.feed(Key::character("c"));

    assert_eq!(state.separations_len(), 1);
    assert!(!state.expire(1.0), "no separation member is 1.2s old yet");
    assert_eq!(state.labels(), "abc");
    assert!(state.expire(1.5), "the last key is 1.3s old");
    assert!(state.keys.is_empty());
}

#[test]
fn late_key_in_a_combo_vanishes_with_it() {
    let mut state = separated_state(3, 8);
    state.set_elapsed(0.0);
    state.feed(Key::character("a"));
    state.set_elapsed(0.8);
    state.feed(Key::character("b"));

    assert_eq!(state.separations_len(), 1);
    assert!(
        !state.expire(1.0),
        "the last key is still within the lifetime"
    );
    assert_eq!(state.labels(), "ab");
    assert!(state.expire(2.1), "the last key has passed the lifetime");
    assert!(state.keys.is_empty(), "late key outlived its combo");
}

#[test]
fn bubble_cap_keeps_separated_keys_and_drops_oldest_whole_combo() {
    let mut state = separated_state(2, 3);
    feed_all(&mut state, &["a", "b", "c", "d", "e", "f"]);
    assert_eq!(state.separations_len(), 3);
    assert_eq!(state.labels(), "abcdef");

    state.feed(Key::character("g"));
    assert_eq!(state.separations_len(), 3);
    assert_eq!(state.keys.len(), 5);
    assert_eq!(state.labels(), "cdefg");
}

#[test]
fn bubble_cap_without_separation_keeps_only_newest_keys() {
    let config = Config {
        max_keys: 3,
        ..Default::default()
    };
    let mut state = State::new(config);
    feed_all(&mut state, &["a", "b", "c", "d", "e"]);
    assert_eq!(state.separations_len(), 3);
    assert_eq!(state.labels(), "cde");
}

#[test]
fn enter_closed_separation_is_reported_and_ends_the_combo() {
    let config = Config {
        separate_by_enter: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.feed(Key::character("a"));
    state.feed(from_code("KEY_ENTER"));
    state.feed(Key::character("b"));

    assert_eq!(state.separation_members(0), vec![0, 1]);
    assert_eq!(state.separation_members(1), vec![2]);
    assert!(state.separation_closed_by_enter(0));
    assert!(!state.separation_closed_by_enter(1));
}

fn feed_count_separated_with_times(state: &mut State) {
    for (label, at) in [
        ("a", 0.0),
        ("b", 0.3),
        ("c", 0.6),
        ("d", 1.5),
        ("e", 1.8),
        ("f", 2.1),
    ] {
        state.set_elapsed(at);
        state.feed(Key::character(label));
    }
}

#[test]
fn count_separation_membership_after_whole_combo_expiry() {
    let mut state = separated_state(3, 8);
    feed_count_separated_with_times(&mut state);
    let first_combo = state.combo_id_for_separation(0);
    let second_combo = state.combo_id_for_separation(1);
    assert_eq!(state.separation_members(0), vec![0, 1, 2]);
    assert_eq!(state.separation_members(1), vec![3, 4, 5]);
    assert_eq!(combo_label(&state, 0), "a b c");
    assert_eq!(combo_label(&state, 1), "d e f");

    assert!(
        state.expire(1.81),
        "the oldest combo's last key aged past the lifetime"
    );

    assert_eq!(state.labels(), "def");
    assert_eq!(state.separations_len(), 1);
    assert_eq!(state.separation_members(0), vec![0, 1, 2]);
    assert_ne!(state.combo_id_for_separation(0), first_combo);
    assert_eq!(state.combo_id_for_separation(0), second_combo);
    assert_eq!(combo_label(&state, 0), "d e f");
}
