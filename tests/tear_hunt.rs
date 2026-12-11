//! Tear Pass 1 hunt: proto frame boundary, config set/get boundary, key alias
//! consistency, and state sequence invariants. Complements (does not repeat)
//! the proptest coverage in `tests/formal_state.rs` (C1/C2 codec, P1-P5).
//! Pass 2 adds: sizing/alpha numerics on hostile TOML-reachable config values,
//! preset name safety and round-trip, legacy `separation` alias precedence,
//! and deeper state sequences (advance-only steps, release-heavy runs).
//!
//! Run: `cargo test --test tear_hunt`. The former known-bug counterexamples
//! (proto boundary and partial header, config float rendering, shift aliases,
//! stale repeat_count, negative overlay size, NaN alpha) stay in their
//! generator domains under fixed seeds as regression cases.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use hyprstroke::config::AnchorSource;
use hyprstroke::config::Config;
use hyprstroke::config::KeyKind as ConfigKind;
use hyprstroke::config::KeyOrientation;
use hyprstroke::config::Motion;
use hyprstroke::config::OpacityMode;
use hyprstroke::key::KeyKind;
use hyprstroke::key::from_code;
use hyprstroke::key::from_code_named;
use hyprstroke::key::is_shift_code;
use hyprstroke::presets::delete_user_preset_in;
use hyprstroke::presets::load_user_preset_in;
use hyprstroke::presets::save_user_preset_in;
use hyprstroke::proto::CodecError;
use hyprstroke::proto::Event;
use hyprstroke::proto::decode;
use hyprstroke::proto::encode;
use hyprstroke::proto::read_frame;
use hyprstroke::sizing::effective_capacity;
use hyprstroke::sizing::overlay_size_for;
use hyprstroke::state::State;
use hyprstroke::view::bubble_alpha;
use tear_pbt::prelude::*;

// ----- A. Proto frame boundary -----

#[derive(Clone, Debug, Arbitrary)]
struct BoundaryCodeCase {
    #[arbitrary(with = boundary_code_gen())]
    code: String,
}

fn boundary_code_gen() -> Gen<String> {
    // Ordered by byte length; payload = code bytes + 4 at these sizes, so
    // ('a', 65532) and ('é', 32766) sit exactly at the 64KiB payload cap.
    let entries: Vec<(char, usize)> = vec![
        ('a', 0),
        ('a', 1),
        ('é', 1),
        ('a', 8),
        ('é', 8),
        ('a', 65528),
        ('é', 32764),
        ('a', 65529),
        ('a', 65530),
        ('é', 32765),
        ('a', 65531),
        ('a', 65532),
        ('é', 32766),
        ('a', 65533),
        ('é', 32767),
        ('a', 65534),
        ('a', 65535),
        ('a', 65536),
        ('é', 32768),
        ('a', 65540),
        ('é', 33000),
        ('a', 70000),
        ('é', 65536),
    ];
    r#gen::constant_from(entries).map(|(ch, n)| std::iter::repeat_n(ch, n).collect())
}

#[tear_pbt::test(runs = 80, seed = 101, failure_dir = "none")]
fn encode_ok_implies_decode_roundtrips_at_frame_boundary(case: BoundaryCodeCase) {
    let event = Event::KeyPress {
        code: case.code.clone(),
    };
    match encode(&event) {
        Ok(frame) => {
            prop_assert!(
                frame.len() - 4 <= 64 * 1024,
                "encode_ok_payload_within_frame_cap code_bytes={} payload_bytes={}",
                case.code.len(),
                frame.len() - 4
            );
            let decoded = decode(&frame);
            prop_assert!(
                decoded.is_ok(),
                "encode_ok_implies_decode_ok code_chars={} code_bytes={} payload_bytes={}",
                case.code.chars().count(),
                case.code.len(),
                frame.len() - 4
            );
            prop_assert_eq!(
                decoded.unwrap(),
                event,
                "decode_of_encoded_equals_original code_bytes={}",
                case.code.len()
            );
        }
        Err(err) => {
            prop_assert!(
                matches!(err, CodecError::TooLong(_)),
                "encode_err_is_too_long err={err} code_bytes={}",
                case.code.len()
            );
            prop_assert!(
                case.code.len() > 65532,
                "oversized_payload_is_encode_error code_bytes={}",
                case.code.len()
            );
        }
    }
}

fn small_event_gen() -> Gen<Event> {
    r#gen::tuple((
        r#gen::constant_from(vec!["", "a", "KeyA", "éé", "abcdefgh"]),
        r#gen::bool(),
    ))
    .map(|(code, press)| {
        if press {
            Event::KeyPress {
                code: code.to_owned(),
            }
        } else {
            Event::KeyRelease {
                code: code.to_owned(),
            }
        }
    })
}

#[derive(Clone, Debug, Arbitrary)]
struct FrameSeqCase {
    #[arbitrary(with = r#gen::vec(small_event_gen(), 0..=8))]
    events: Vec<Event>,
}

#[tear_pbt::test(runs = 80, seed = 102)]
fn concatenated_frames_replay_exactly_then_clean_eof(case: FrameSeqCase) {
    let mut bytes = Vec::new();
    for event in &case.events {
        bytes.extend_from_slice(&encode(event).expect("encode small event"));
    }
    let mut reader = Cursor::new(bytes);
    let mut got = Vec::new();
    loop {
        match read_frame(&mut reader) {
            Ok(Some(event)) => got.push(event),
            Ok(None) => break,
            Err(err) => prop_assert!(
                false,
                "read_frame_over_concatenated_frames_is_ok err={err} after={} events",
                got.len()
            ),
        }
    }
    prop_assert_eq!(
        got,
        case.events,
        "concatenated_frames_replay_exactly_then_clean_eof"
    );
    prop_assert!(
        read_frame(&mut reader).expect("clean eof is ok").is_none(),
        "clean_eof_after_concatenated_frames_returns_none"
    );
}

#[derive(Clone, Debug, Arbitrary)]
struct PartialHeaderCase {
    #[arbitrary(with = r#gen::vec(r#gen::u8_range(0..=255), 1..=3))]
    bytes: Vec<u8>,
}

#[tear_pbt::test(runs = 60, seed = 103, failure_dir = "none")]
fn partial_frame_header_is_an_error_not_clean_eof(case: PartialHeaderCase) {
    let mut reader = Cursor::new(case.bytes.clone());
    let result = read_frame(&mut reader);
    prop_assert!(
        result.is_err(),
        "partial_header_1_to_3_bytes_plus_eof_is_error_not_none bytes={:?} got_none={}",
        case.bytes,
        matches!(result, Ok(None))
    );
}

#[derive(Clone, Debug, Arbitrary)]
struct TruncatedCase {
    #[arbitrary(with = r#gen::constant_from(vec![
        "".to_owned(),
        "a".to_owned(),
        "KeyA".to_owned(),
        "éé".to_owned(),
        "abcdefgh".to_owned()
    ]))]
    code: String,
    #[arbitrary(with = r#gen::usize_range(1..=2))]
    chop: usize,
}

#[tear_pbt::test(runs = 60, seed = 104)]
fn truncated_frame_payload_is_an_error(case: TruncatedCase) {
    let event = Event::KeyPress {
        code: case.code.clone(),
    };
    let mut frame = encode(&event).expect("encode small event");
    for _ in 0..case.chop {
        frame.pop();
    }
    let mut reader = Cursor::new(frame.clone());
    prop_assert!(
        read_frame(&mut reader).is_err(),
        "read_frame_truncated_payload_is_error code={:?} chop={}",
        case.code,
        case.chop
    );
    prop_assert!(
        decode(&frame).is_err(),
        "decode_truncated_payload_is_error code={:?} chop={}",
        case.code,
        case.chop
    );
}

// ----- B. Config set/get boundary -----

#[derive(Clone, Debug)]
struct ConfigCase {
    spec: String,
    raw: String,
}

impl Arbitrary for ConfigCase {
    fn arbitrary() -> Gen<Self> {
        config_case_gen()
    }
}

fn boundary_raws_for(kind: ConfigKind) -> Vec<&'static str> {
    match kind {
        ConfigKind::Bool => vec!["true", "false", "1", "yes", ""],
        ConfigKind::Int => vec!["-2", "-1", "0", "1", "12"],
        ConfigKind::Float => vec![
            "-1", "0", "1.5", "1e30", "1e300", "inf", "-inf", "NaN", "abc",
        ],
        ConfigKind::Text => vec!["", "x", "a b", "\"", "\\", "a\\b", "é·", "\"·\"", "#hash"],
        ConfigKind::Choice(choices) => {
            let mut v = vec![choices[0], choices[choices.len() - 1], "middle", ""];
            v.dedup();
            v
        }
        ConfigKind::MaybeFloat => {
            vec![
                "-1", "0", "1.5", "unset", "none", "null", "1e300", "inf", "NaN",
            ]
        }
        ConfigKind::MaybeInt => vec!["-1", "0", "12", "unset", "none", "null", "3.5"],
    }
}

fn config_case_gen() -> Gen<ConfigCase> {
    let mut combos: Vec<(String, String)> = Vec::new();
    for spec in Config::keys() {
        for raw in boundary_raws_for(spec.kind) {
            combos.push((spec.name.to_owned(), raw.to_owned()));
        }
    }
    r#gen::constant_from(combos).map(|(spec, raw)| ConfigCase { spec, raw })
}

fn kind_of(spec: &str) -> Option<ConfigKind> {
    Config::keys()
        .iter()
        .find(|s| s.name == spec)
        .map(|s| s.kind)
}

fn lookup_value<'a>(table: &'a toml::Value, key: &str) -> Option<&'a toml::Value> {
    let mut current = table;
    for part in key.split('.') {
        current = current.as_table()?.get(part)?;
    }
    Some(current)
}

#[tear_pbt::test(runs = 200, seed = 201, failure_dir = "none")]
fn accepted_set_key_get_key_reparses_and_survives_toml_roundtrip(
    cx: &mut PropCx<'_>,
    case: ConfigCase,
) {
    let mut config = Config::default();
    if config.set_key(&case.spec, &case.raw).is_err() {
        cx.collect("rejected");
        return;
    }
    cx.collect("accepted");
    let got = match config.get_key(&case.spec) {
        Ok(v) => v,
        Err(err) => {
            prop_assert!(
                false,
                "get_key_after_accepted_set_key_is_ok spec={} raw={:?} err={err}",
                case.spec,
                case.raw
            );
            return;
        }
    };
    match &got {
        Some(rendered) => {
            let mut fresh = Config::default();
            match fresh.set_key(&case.spec, rendered) {
                Ok(()) => {
                    let regot = match fresh.get_key(&case.spec) {
                        Ok(v) => v,
                        Err(err) => {
                            prop_assert!(
                                false,
                                "reparse_get_key_is_ok spec={} raw={:?} rendered={:?} err={err}",
                                case.spec,
                                case.raw,
                                rendered
                            );
                            return;
                        }
                    };
                    prop_assert_eq!(
                        regot,
                        got.clone(),
                        "accepted_set_key_get_key_reparses_to_same_value spec={} raw={:?} rendered={:?}",
                        case.spec,
                        case.raw,
                        rendered
                    );
                }
                Err(err) => prop_assert!(
                    false,
                    "accepted_set_key_get_key_reparses_to_same_value spec={} raw={:?} rendered={:?} err={err}",
                    case.spec,
                    case.raw,
                    rendered
                ),
            }
        }
        None => prop_assert!(
            matches!(
                kind_of(&case.spec),
                Some(ConfigKind::MaybeFloat | ConfigKind::MaybeInt)
            ),
            "unset_get_key_only_for_optional_specs spec={} raw={:?} kind={:?}",
            case.spec,
            case.raw,
            kind_of(&case.spec)
        ),
    }
    let text = match toml::to_string_pretty(&config) {
        Ok(t) => t,
        Err(err) => {
            prop_assert!(
                false,
                "toml_serialize_after_accepted_set_key_is_ok spec={} raw={:?} err={err}",
                case.spec,
                case.raw
            );
            return;
        }
    };
    let loaded: Config = match toml::from_str(&text) {
        Ok(c) => c,
        Err(err) => {
            prop_assert!(
                false,
                "toml_parse_after_accepted_set_key_is_ok spec={} raw={:?} err={err}",
                case.spec,
                case.raw
            );
            return;
        }
    };
    let loaded_got = match loaded.get_key(&case.spec) {
        Ok(v) => v,
        Err(err) => {
            prop_assert!(
                false,
                "toml_roundtrip_get_key_is_ok spec={} raw={:?} err={err}",
                case.spec,
                case.raw
            );
            return;
        }
    };
    prop_assert_eq!(
        loaded_got,
        got,
        "toml_serialize_parse_preserves_get_key_value spec={} raw={:?}",
        case.spec,
        case.raw
    );
    let before_value = toml::Value::try_from(&config).expect("serialize config to value");
    let after_value = toml::Value::try_from(&loaded).expect("serialize loaded to value");
    prop_assert_eq!(
        format!("{:?}", lookup_value(&after_value, &case.spec)),
        format!("{:?}", lookup_value(&before_value, &case.spec)),
        "toml_value_preserves_key_value spec={} raw={:?}",
        case.spec,
        case.raw
    );
}

#[tear_pbt::test(runs = 160, seed = 202)]
fn rejected_set_key_leaves_serialized_config_unchanged(cx: &mut PropCx<'_>, case: ConfigCase) {
    let mut config = Config::default();
    let before = toml::Value::try_from(&config).expect("serialize default config");
    if config.set_key(&case.spec, &case.raw).is_ok() {
        cx.collect("accepted");
        return;
    }
    cx.collect("rejected");
    let after = toml::Value::try_from(&config).expect("serialize config");
    prop_assert_eq!(
        after,
        before,
        "rejected_set_key_leaves_serialized_config_unchanged spec={} raw={:?}",
        case.spec,
        case.raw
    );
}

// ----- C. Key alias consistency -----

const KEY_CORPUS: &[&str] = &[
    "KeyA",
    "KEY_A",
    "A",
    "KeyB",
    "KEY_B",
    "B",
    "Digit1",
    "KEY_1",
    "1",
    "Digit0",
    "KEY_0",
    "0",
    "ShiftLeft",
    "ShiftRight",
    "Shift_L",
    "Shift_R",
    "KEY_LEFTSHIFT",
    "KEY_RIGHTSHIFT",
    "Shift",
    "ControlLeft",
    "ControlRight",
    "Control_L",
    "Control_R",
    "KEY_LEFTCTRL",
    "KEY_RIGHTCTRL",
    "Alt",
    "Alt_L",
    "Alt_R",
    "AltGr",
    "MetaLeft",
    "MetaRight",
    "Super_L",
    "Return",
    "KEY_ENTER",
    "Enter",
    "Space",
    "KEY_SPACE",
    "Backspace",
    "BackSpace",
    "KEY_BACKSPACE",
    "Escape",
    "KEY_ESC",
    "Tab",
    "KEY_TAB",
    "Delete",
    "CapsLock",
    "Caps_Lock",
    "Unknown(100)",
    "F1",
    "Kp1",
    "KEY_KP1",
    "Num1",
    "Minus",
    "KEY_MINUS",
    "",
    "KEY_",
];

#[derive(Clone, Debug, Arbitrary)]
struct KeyCase {
    #[arbitrary(with = key_code_gen())]
    code: String,
}

fn key_code_gen() -> Gen<String> {
    r#gen::one_of(vec![
        r#gen::constant_from(
            KEY_CORPUS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<String>>(),
        ),
        r#gen::string_of(r#gen::char_range(' '..='~'), 0..=8),
    ])
}

#[tear_pbt::test(runs = 80, seed = 301, failure_dir = "none")]
fn shift_codes_map_to_shift_label_and_modifier_kind(case: KeyCase) {
    for descriptive in [false, true] {
        let key = from_code_named(&case.code, descriptive);
        if is_shift_code(&case.code) {
            prop_assert_eq!(
                key.label.as_str(),
                "Shift",
                "shift_code_label_is_shift code={:?} descriptive={descriptive}",
                case.code
            );
            prop_assert_eq!(
                key.kind,
                KeyKind::Modifier,
                "shift_code_kind_is_modifier code={:?} descriptive={descriptive}",
                case.code
            );
        }
    }
}

#[tear_pbt::test(runs = 80, seed = 302)]
fn nonempty_codes_yield_nonempty_labels_in_both_modes(case: KeyCase) {
    for descriptive in [false, true] {
        let key = from_code_named(&case.code, descriptive);
        prop_assert!(
            !key.label.is_empty() || case.code.is_empty() || case.code == "KEY_",
            "nonempty_code_yields_nonempty_label code={:?} descriptive={descriptive} label={:?}",
            case.code,
            key.label
        );
    }
    let _ = from_code(&case.code);
}

// ----- D. State sequence model -----

#[derive(Clone, Debug, PartialEq, Eq, Arbitrary)]
enum Action {
    PressKeyA,
    PressKeyB,
    PressShiftLeft,
    PressControlLeft,
    PressSpace,
    PressReturn,
    ReleaseKeyA,
    ReleaseKeyB,
    ReleaseShiftLeft,
    ReleaseControlLeft,
    ReleaseSpace,
    ReleaseReturn,
    FeedKeyA,
    FeedKeyB,
    FeedKeyC,
    AdvanceMs(#[arbitrary(with = advance_ms_gen())] u64),
    AdvanceOnly(#[arbitrary(with = advance_ms_gen())] u64),
    Expire,
}

fn advance_ms_gen() -> Gen<u64> {
    r#gen::constant_from(vec![0u64, 50, 100, 150, 200, 300, 600, 1200])
}

fn lifetime_ms_gen() -> Gen<u64> {
    r#gen::constant_from(vec![0u64, 200, 1200])
}

fn chord_hold_gen() -> Gen<u64> {
    r#gen::constant_from(vec![0u64, 150])
}

fn separation_gap_gen() -> Gen<u64> {
    r#gen::constant_from(vec![0u64, 100, 250])
}

#[derive(Clone, Debug, Arbitrary)]
struct StateCase {
    combine_chords: bool,
    combine_require_modifier: bool,
    translate_shifted_keys: bool,
    lowercase_unshifted_letters: bool,
    descriptive_key_names: bool,
    deduplicate_repeated_bubbles: bool,
    dedupe_between_bubbles: bool,
    dedupe_letters: bool,
    separate_by_max_keys: bool,
    separate_by_space: bool,
    separate_by_time: bool,
    separate_by_enter: bool,
    #[arbitrary(with = r#gen::usize_range(0..=3))]
    separation_size: usize,
    #[arbitrary(with = r#gen::usize_range(0..=4))]
    max_keys: usize,
    #[arbitrary(with = lifetime_ms_gen())]
    key_lifetime_ms: u64,
    #[arbitrary(with = chord_hold_gen())]
    chord_hold_ms: u64,
    #[arbitrary(with = separation_gap_gen())]
    separation_gap_ms: u64,
    #[arbitrary(with = r#gen::vec(<Action as Arbitrary>::arbitrary(), 0..=30))]
    actions: Vec<Action>,
}

fn press(code: &str) -> Event {
    Event::KeyPress { code: code.into() }
}

fn release(code: &str) -> Event {
    Event::KeyRelease { code: code.into() }
}

fn press_code(action: &Action) -> Option<&'static str> {
    Some(match action {
        Action::PressKeyA => "KeyA",
        Action::PressKeyB => "KeyB",
        Action::PressShiftLeft => "ShiftLeft",
        Action::PressControlLeft => "ControlLeft",
        Action::PressSpace => "Space",
        Action::PressReturn => "Return",
        _ => return None,
    })
}

fn release_code(action: &Action) -> Option<&'static str> {
    Some(match action {
        Action::ReleaseKeyA => "KeyA",
        Action::ReleaseKeyB => "KeyB",
        Action::ReleaseShiftLeft => "ShiftLeft",
        Action::ReleaseControlLeft => "ControlLeft",
        Action::ReleaseSpace => "Space",
        Action::ReleaseReturn => "Return",
        _ => return None,
    })
}

fn feed_code(action: &Action) -> Option<&'static str> {
    Some(match action {
        Action::FeedKeyA => "KeyA",
        Action::FeedKeyB => "KeyB",
        Action::FeedKeyC => "KeyC",
        _ => return None,
    })
}

fn apply_action(state: &mut State, action: &Action, offset_ms: &mut u64) {
    if let Some(code) = press_code(action) {
        state.apply_event(press(code));
    } else if let Some(code) = release_code(action) {
        state.apply_event(release(code));
    } else if let Some(code) = feed_code(action) {
        state.feed(from_code(code));
    } else {
        match action {
            Action::AdvanceMs(ms) | Action::AdvanceOnly(ms) => {
                *offset_ms += *ms;
                state.set_fixed_elapsed(*offset_ms as f64 / 1000.0);
            }
            Action::Expire => {
                state.expire(*offset_ms as f64 / 1000.0);
            }
            _ => {}
        }
    }
}

fn config_of(case: &StateCase) -> Config {
    Config {
        combine_chords: case.combine_chords,
        combine_require_modifier: case.combine_require_modifier,
        translate_shifted_keys: case.translate_shifted_keys,
        lowercase_unshifted_letters: case.lowercase_unshifted_letters,
        descriptive_key_names: case.descriptive_key_names,
        deduplicate_repeated_bubbles: case.deduplicate_repeated_bubbles,
        dedupe_between_bubbles: case.dedupe_between_bubbles,
        dedupe_letters: case.dedupe_letters,
        separate_by_max_keys: case.separate_by_max_keys,
        separate_by_space: case.separate_by_space,
        separate_by_time: case.separate_by_time,
        separate_by_enter: case.separate_by_enter,
        separation_size: case.separation_size,
        max_keys: case.max_keys,
        key_lifetime_ms: case.key_lifetime_ms,
        chord_hold_ms: case.chord_hold_ms,
        separation_gap_ms: case.separation_gap_ms,
        ..Default::default()
    }
}

fn assert_structural_invariants(state: &State, step: usize, action: &Action) {
    prop_assert!(
        state.keys.windows(2).all(|w| w[0].id < w[1].id),
        "shown_key_ids_strictly_increasing step={step} action={action:?} ids={:?}",
        state.keys.iter().map(|k| k.id).collect::<Vec<_>>()
    );
    prop_assert!(
        state.keys.is_empty() || !state.labels().is_empty(),
        "labels_nonempty_when_keys_present step={step} action={action:?}"
    );
    let capacity = effective_capacity(state.surface, &state.config).max(1);
    prop_assert!(
        state.separations_len() <= capacity,
        "separations_count_within_effective_capacity step={step} action={action:?} len={} capacity={capacity}",
        state.separations_len()
    );
    let mut flat: Vec<usize> = Vec::new();
    for sep in 0..state.separation_count() {
        let members = state.separation_members(sep);
        prop_assert!(
            !members.is_empty(),
            "separation_members_nonempty step={step} action={action:?} sep={sep}"
        );
        prop_assert!(
            members.windows(2).all(|w| w[1] == w[0] + 1),
            "separation_members_are_contiguous_runs step={step} action={action:?} sep={sep} members={members:?}"
        );
        prop_assert!(
            members
                .iter()
                .all(|&i| state.keys[i].combo_id == state.keys[members[0]].combo_id),
            "separation_members_share_combo_id step={step} action={action:?} sep={sep} members={members:?}"
        );
        prop_assert!(
            members.iter().all(|&i| state.separation_of(i) == sep),
            "separation_of_matches_separation_members step={step} action={action:?} sep={sep} members={members:?}"
        );
        if state.config.separate_by_max_keys {
            prop_assert!(
                members.len() <= state.config.separation_size.max(1),
                "combination_run_length_within_separation_size step={step} action={action:?} sep={sep} len={} size={}",
                members.len(),
                state.config.separation_size
            );
        }
        flat.extend(members);
    }
    prop_assert_eq!(
        flat,
        (0..state.keys.len()).collect::<Vec<_>>(),
        "separation_members_partition_all_keys step={step} action={action:?}"
    );
}

#[tear_pbt::test(runs = 1000, seed = 401)]
fn state_sequence_keeps_ids_combos_and_capacity_invariants(case: StateCase) {
    let mut state = State::new(config_of(&case));
    let mut offset_ms: u64 = 0;
    for (step, action) in case.actions.iter().enumerate() {
        state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
        apply_action(&mut state, action, &mut offset_ms);
        assert_structural_invariants(&state, step, action);
    }
}

#[tear_pbt::test(runs = 1000, seed = 402, failure_dir = "none")]
fn state_sequence_counted_labels_match_base_and_repeat_count(case: StateCase) {
    let mut state = State::new(config_of(&case));
    let mut offset_ms: u64 = 0;
    for (step, action) in case.actions.iter().enumerate() {
        state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
        apply_action(&mut state, action, &mut offset_ms);
        for shown in &state.keys {
            prop_assert!(
                shown.repeat_count >= 1,
                "repeat_count_at_least_one step={step} action={action:?} id={} count={}",
                shown.id,
                shown.repeat_count
            );
            let expected = if shown.repeat_count == 1 {
                shown.base_label.clone()
            } else {
                format!("{} x{}", shown.base_label, shown.repeat_count)
            };
            prop_assert_eq!(
                shown.key.label.as_str(),
                expected.as_str(),
                "label_is_base_or_base_x_count step={step} action={action:?} id={} combo={} base={:?} count={}",
                shown.id,
                shown.combo_id,
                shown.base_label,
                shown.repeat_count
            );
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct KeySnapshot {
    id: u64,
    combo_id: u64,
    combo_at: f64,
    at: f64,
    base_label: String,
    repeat_count: u32,
    label: String,
    kind: KeyKind,
}

fn snapshot(state: &State) -> Vec<KeySnapshot> {
    state
        .keys
        .iter()
        .map(|k| KeySnapshot {
            id: k.id,
            combo_id: k.combo_id,
            combo_at: k.combo_at,
            at: k.at,
            base_label: k.base_label.clone(),
            repeat_count: k.repeat_count,
            label: k.key.label.clone(),
            kind: k.key.kind,
        })
        .collect()
}

#[tear_pbt::test(runs = 1000, seed = 403)]
fn state_sequence_expire_drops_exactly_lapsed_combos(case: StateCase) {
    let mut state = State::new(config_of(&case));
    let mut offset_ms: u64 = 0;
    for (step, action) in case.actions.iter().enumerate() {
        state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
        if matches!(action, Action::Expire) {
            let t = offset_ms as f64 / 1000.0;
            let lifetime_s = state.config.key_lifetime_ms as f64 / 1000.0;
            let pre = snapshot(&state);
            let expected: Vec<KeySnapshot> = pre
                .iter()
                .filter(|k| t - k.combo_at < lifetime_s)
                .cloned()
                .collect();
            let dropped = state.expire(t);
            prop_assert_eq!(
                snapshot(&state),
                expected,
                "expire_drops_exactly_combos_past_lifetime step={step} t={t} lifetime_ms={} pre_ids={:?}",
                state.config.key_lifetime_ms,
                pre.iter().map(|k| k.id).collect::<Vec<_>>()
            );
            prop_assert_eq!(
                dropped,
                pre.len() != expected.len(),
                "expire_returns_true_iff_it_dropped_a_key step={step} t={t}"
            );
            let before_second = snapshot(&state);
            let dropped_again = state.expire(t);
            prop_assert!(
                !dropped_again,
                "second_expire_at_same_time_returns_false step={step} t={t}"
            );
            prop_assert_eq!(
                snapshot(&state),
                before_second,
                "second_expire_at_same_time_leaves_keys_unchanged step={step} t={t}"
            );
        } else {
            apply_action(&mut state, action, &mut offset_ms);
        }
    }
}

// ----- E. Sizing / alpha numerics -----
//
// Reachability: `Config::load` is `toml::from_str` into `Config` via
// `ConfigWire`, and TOML float literals include `inf`/`nan`. Load
// sanitizes numeric fields per the policy in `docs/configuration.md`
// (`From<ConfigWire>`). The sizing/alpha properties below build `Config`
// programmatically, bypassing load, so their hostile values still reach
// `effective_capacity`, `overlay_size_for` and `bubble_alpha` directly.

fn screen_val_gen() -> Gen<f32> {
    r#gen::constant_from(vec![0.0f32, 1.0, 100.0, 1536.0])
}

fn font_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-5.0f32, 0.0, 1.0, 20.0, 40.0, 1000.0])
}

fn font_hostile_gen() -> Gen<f32> {
    r#gen::constant_from(vec![
        -5.0f32,
        0.0,
        1.0,
        20.0,
        40.0,
        1000.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ])
}

fn pad_gap_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-10.0f32, -1.0, 0.0, 6.0, 32.0])
}

fn min_bubble_gen() -> Gen<Option<f32>> {
    r#gen::constant_from(vec![
        None,
        Some(-5.0f32),
        Some(0.0),
        Some(200.0),
        Some(400.0),
    ])
}

fn sizing_config_of(
    font_size: f32,
    padding: f32,
    gap: f32,
    min_bubble_width: Option<f32>,
    max_keys: usize,
    vertical: bool,
) -> Config {
    Config {
        font_size,
        padding,
        gap,
        spacing: None,
        min_bubble_width,
        max_keys,
        key_orientation: if vertical {
            KeyOrientation::Vertical
        } else {
            KeyOrientation::Horizontal
        },
        ..Default::default()
    }
}

#[derive(Clone, Debug, Arbitrary)]
struct SizingCase {
    #[arbitrary(with = screen_val_gen())]
    screen_w: f32,
    #[arbitrary(with = screen_val_gen())]
    screen_h: f32,
    #[arbitrary(with = font_gen())]
    font_size: f32,
    #[arbitrary(with = pad_gap_gen())]
    padding: f32,
    #[arbitrary(with = pad_gap_gen())]
    gap: f32,
    #[arbitrary(with = min_bubble_gen())]
    min_bubble_width: Option<f32>,
    #[arbitrary(with = r#gen::usize_range(0..=10))]
    max_keys: usize,
    vertical: bool,
}

#[derive(Clone, Debug, Arbitrary)]
struct HostileSizingCase {
    #[arbitrary(with = screen_val_gen())]
    screen_w: f32,
    #[arbitrary(with = screen_val_gen())]
    screen_h: f32,
    #[arbitrary(with = font_hostile_gen())]
    font_size: f32,
    #[arbitrary(with = pad_gap_gen())]
    padding: f32,
    #[arbitrary(with = pad_gap_gen())]
    gap: f32,
    #[arbitrary(with = min_bubble_gen())]
    min_bubble_width: Option<f32>,
    #[arbitrary(with = r#gen::usize_range(0..=10))]
    max_keys: usize,
    vertical: bool,
}

#[tear_pbt::test(runs = 80, seed = 501)]
fn toml_config_load_accepts_hostile_numeric_literals(case: HostileTomlCase) {
    let parsed = toml::from_str::<Config>(&case.text);
    prop_assert!(
        parsed.is_ok(),
        "toml_load_with_nonfinite_or_negative_numeric_literals_is_ok text={:?} err={:?}",
        case.text,
        parsed.err()
    );
    let cfg = parsed.unwrap();
    prop_assert!(
        cfg.opacity.is_finite() && (0.0..=1.0).contains(&cfg.opacity),
        "loaded_opacity_finite_and_clamped opacity={} text={:?}",
        cfg.opacity,
        case.text
    );
    prop_assert!(
        cfg.opacity_min.is_finite() && (0.0..=1.0).contains(&cfg.opacity_min),
        "loaded_opacity_min_finite_and_clamped opacity_min={} text={:?}",
        cfg.opacity_min,
        case.text
    );
    prop_assert!(
        cfg.opacity_falloff.is_finite() && cfg.opacity_falloff >= 0.0,
        "loaded_opacity_falloff_finite_and_non_negative falloff={} text={:?}",
        cfg.opacity_falloff,
        case.text
    );
    prop_assert!(
        cfg.font_size.is_finite() && cfg.font_size > 0.0,
        "loaded_font_size_positive_finite font_size={} text={:?}",
        cfg.font_size,
        case.text
    );
    prop_assert!(
        cfg.font_weight.is_finite() && cfg.font_weight > 0.0,
        "loaded_font_weight_positive_finite font_weight={} text={:?}",
        cfg.font_weight,
        case.text
    );
    prop_assert!(
        cfg.padding.is_finite() && cfg.padding >= 0.0,
        "loaded_padding_finite_and_non_negative padding={} text={:?}",
        cfg.padding,
        case.text
    );
    prop_assert!(
        cfg.gap.is_finite() && cfg.gap >= 0.0,
        "loaded_gap_finite_and_non_negative gap={} text={:?}",
        cfg.gap,
        case.text
    );
    prop_assert!(
        cfg.radius.is_finite() && cfg.radius >= 0.0,
        "loaded_radius_finite_and_non_negative radius={} text={:?}",
        cfg.radius,
        case.text
    );
    prop_assert!(
        cfg.free_float_velocity.is_finite() && cfg.free_float_velocity >= 0.0,
        "loaded_free_float_velocity_finite_and_non_negative velocity={} text={:?}",
        cfg.free_float_velocity,
        case.text
    );
    prop_assert!(
        cfg.width.is_none_or(|v| v.is_finite() && v > 0.0),
        "loaded_width_unset_or_positive_finite width={:?} text={:?}",
        cfg.width,
        case.text
    );
    prop_assert!(
        cfg.height.is_none_or(|v| v.is_finite() && v > 0.0),
        "loaded_height_unset_or_positive_finite height={:?} text={:?}",
        cfg.height,
        case.text
    );
    prop_assert!(
        cfg.min_bubble_width
            .is_none_or(|v| v.is_finite() && v > 0.0),
        "loaded_min_bubble_width_unset_or_positive_finite width={:?} text={:?}",
        cfg.min_bubble_width,
        case.text
    );
    prop_assert!(
        cfg.spacing.is_none_or(|v| v.is_finite() && v >= 0.0),
        "loaded_spacing_unset_or_non_negative_finite spacing={:?} text={:?}",
        cfg.spacing,
        case.text
    );
}

#[derive(Clone, Debug, Arbitrary)]
struct HostileTomlCase {
    #[arbitrary(with = hostile_toml_gen())]
    text: String,
}

fn hostile_toml_gen() -> Gen<String> {
    r#gen::constant_from(vec![
        "font_size = inf\n".to_owned(),
        "font_size = -inf\n".to_owned(),
        "font_size = nan\n".to_owned(),
        "font_size = -5.0\npadding = -10.0\ngap = -10.0\nmin_bubble_width = -5.0\n".to_owned(),
        "opacity = nan\nopacity_min = nan\nopacity_falloff = nan\n".to_owned(),
        "width = inf\nheight = nan\n".to_owned(),
        "padding = inf\n".to_owned(),
        "opacity = 2.0\nopacity_min = -1.0\nopacity_falloff = -3.0\n".to_owned(),
        "font_weight = nan\nradius = -inf\ngap = inf\nfree_float_velocity = nan\n".to_owned(),
        "spacing = -2.0\ngap = 9.0\nwidth = 0.0\nmin_bubble_width = inf\n".to_owned(),
    ])
}

fn config_from_toml(text: &str) -> Config {
    toml::from_str(text).unwrap_or_else(|err| panic!("load {text:?}: {err}"))
}

#[test]
fn toml_load_nonfinite_required_floats_fall_back_to_defaults() {
    let cfg = config_from_toml(
        "opacity = nan\nopacity_min = inf\nopacity_falloff = -inf\nfont_size = inf\n\
         font_weight = nan\npadding = inf\ngap = nan\nradius = -inf\nfree_float_velocity = inf\n",
    );
    assert_eq!(cfg.opacity, 1.0);
    assert_eq!(cfg.opacity_min, 0.25);
    assert_eq!(cfg.opacity_falloff, 1.0);
    assert_eq!(cfg.font_size, 20.0);
    assert_eq!(cfg.font_weight, 600.0);
    assert_eq!(cfg.padding, 10.0);
    assert_eq!(cfg.gap, 6.0);
    assert_eq!(cfg.radius, 8.0);
    assert_eq!(cfg.free_float_velocity, 280.0);
}

#[test]
fn toml_load_finite_out_of_range_required_floats_clamp_or_default() {
    let cfg = config_from_toml(
        "opacity = 2.0\nopacity_min = -0.5\nopacity_falloff = -2.0\nfont_size = -5.0\n\
         font_weight = 0.0\npadding = -10.0\ngap = -10.0\nradius = -1.0\nfree_float_velocity = -280.0\n",
    );
    assert_eq!(cfg.opacity, 1.0, "opacity above 1 clamps to 1");
    assert_eq!(cfg.opacity_min, 0.0, "opacity_min below 0 clamps to 0");
    assert_eq!(
        cfg.opacity_falloff, 0.0,
        "opacity_falloff negative becomes 0"
    );
    assert_eq!(cfg.font_size, 20.0, "font_size negative becomes default");
    assert_eq!(cfg.font_weight, 600.0, "font_weight zero becomes default");
    assert_eq!(cfg.padding, 0.0, "padding negative becomes 0");
    assert_eq!(cfg.gap, 0.0, "gap negative becomes 0");
    assert_eq!(cfg.radius, 0.0, "radius negative becomes 0");
    assert_eq!(
        cfg.free_float_velocity, 0.0,
        "free_float_velocity negative becomes 0"
    );

    let cfg = config_from_toml(
        "opacity = -1.0\nopacity_min = 2.0\nfont_size = 0.0\nfont_weight = -5.0\n",
    );
    assert_eq!(cfg.opacity, 0.0, "opacity below 0 clamps to 0");
    assert_eq!(cfg.opacity_min, 1.0, "opacity_min above 1 clamps to 1");
    assert_eq!(cfg.font_size, 20.0, "font_size zero becomes default");
    assert_eq!(
        cfg.font_weight, 600.0,
        "font_weight negative becomes default"
    );
}

#[test]
fn toml_load_nonpositive_or_nonfinite_optional_floats_become_unset() {
    let cfg = config_from_toml(
        "width = inf\nheight = nan\nmin_bubble_width = -5.0\ngap = 7.0\nspacing = -1.0\n",
    );
    assert_eq!(cfg.width, None, "width non-finite becomes unset");
    assert_eq!(cfg.height, None, "height non-finite becomes unset");
    assert_eq!(
        cfg.min_bubble_width, None,
        "min_bubble_width negative becomes unset"
    );
    assert_eq!(cfg.spacing, None, "spacing negative becomes unset");
    assert_eq!(cfg.gap(), 7.0, "unset spacing falls back to gap");

    let cfg =
        config_from_toml("width = 0.0\nheight = -5.0\nmin_bubble_width = 0.0\nspacing = inf\n");
    assert_eq!(cfg.width, None, "width zero becomes unset");
    assert_eq!(cfg.height, None, "height negative becomes unset");
    assert_eq!(
        cfg.min_bubble_width, None,
        "min_bubble_width zero becomes unset"
    );
    assert_eq!(cfg.spacing, None, "spacing non-finite becomes unset");
}

#[test]
fn toml_load_valid_finite_floats_outside_gui_ranges_load_unchanged() {
    let cfg = config_from_toml(
        "opacity = 0.5\nopacity_min = 0.4\nopacity_falloff = 99.0\nfont_size = 100.0\n\
         font_weight = 900.0\npadding = 100.0\ngap = 7.0\nradius = 0.0\nfree_float_velocity = 0.0\n\
         width = 5000.0\nheight = 3000.0\nmin_bubble_width = 400.0\nspacing = 0.0\n",
    );
    assert_eq!(cfg.opacity, 0.5);
    assert_eq!(cfg.opacity_min, 0.4);
    assert_eq!(cfg.opacity_falloff, 99.0);
    assert_eq!(cfg.font_size, 100.0);
    assert_eq!(cfg.font_weight, 900.0);
    assert_eq!(cfg.padding, 100.0);
    assert_eq!(cfg.gap, 7.0);
    assert_eq!(cfg.radius, 0.0);
    assert_eq!(cfg.free_float_velocity, 0.0);
    assert_eq!(cfg.width, Some(5000.0));
    assert_eq!(cfg.height, Some(3000.0));
    assert_eq!(cfg.min_bubble_width, Some(400.0));
    assert_eq!(cfg.spacing, Some(0.0), "spacing zero stays set");
    assert_eq!(cfg.gap(), 0.0, "set spacing of zero wins over gap");
}

#[tear_pbt::test(runs = 200, seed = 502)]
fn capacity_within_one_to_max_keys_for_hostile_font_values(case: HostileSizingCase) {
    let cfg = sizing_config_of(
        case.font_size,
        case.padding,
        case.gap,
        case.min_bubble_width,
        case.max_keys,
        case.vertical,
    );
    let capacity = effective_capacity((case.screen_w, case.screen_h), &cfg);
    let upper = case.max_keys.max(1);
    prop_assert!(
        (1..=upper).contains(&capacity),
        "capacity_within_1_to_max_1_max_keys capacity={capacity} upper={upper} case={case:?}"
    );
}

#[tear_pbt::test(runs = 120, seed = 503)]
fn capacity_non_decreasing_in_screen_dimensions(case: SizingCase) {
    let cfg = sizing_config_of(
        case.font_size,
        case.padding,
        case.gap,
        case.min_bubble_width,
        case.max_keys,
        case.vertical,
    );
    let widths: Vec<usize> = [0.0f32, 1.0, 100.0, 1536.0]
        .iter()
        .map(|&w| effective_capacity((w, case.screen_h), &cfg))
        .collect();
    prop_assert!(
        widths.windows(2).all(|pair| pair[0] <= pair[1]),
        "capacity_non_decreasing_in_screen_width widths={widths:?} case={case:?}"
    );
    let heights: Vec<usize> = [0.0f32, 1.0, 100.0, 1536.0]
        .iter()
        .map(|&h| effective_capacity((case.screen_w, h), &cfg))
        .collect();
    prop_assert!(
        heights.windows(2).all(|pair| pair[0] <= pair[1]),
        "capacity_non_decreasing_in_screen_height heights={heights:?} case={case:?}"
    );
}

#[tear_pbt::test(runs = 120, seed = 504)]
fn capacity_non_increasing_in_font_padding_and_gap(case: SizingCase) {
    let capacity_with = |font_size: f32, padding: f32, gap: f32| {
        let cfg = sizing_config_of(
            font_size,
            padding,
            gap,
            case.min_bubble_width,
            case.max_keys,
            case.vertical,
        );
        effective_capacity((case.screen_w, case.screen_h), &cfg)
    };
    let by_font: Vec<usize> = [-5.0f32, 0.0, 1.0, 20.0, 40.0, 1000.0]
        .iter()
        .map(|&f| capacity_with(f, case.padding, case.gap))
        .collect();
    prop_assert!(
        by_font.windows(2).all(|pair| pair[0] >= pair[1]),
        "capacity_non_increasing_in_font_size by_font={by_font:?} case={case:?}"
    );
    let by_padding: Vec<usize> = [-10.0f32, -1.0, 0.0, 6.0, 32.0]
        .iter()
        .map(|&p| capacity_with(case.font_size, p, case.gap))
        .collect();
    prop_assert!(
        by_padding.windows(2).all(|pair| pair[0] >= pair[1]),
        "capacity_non_increasing_in_padding by_padding={by_padding:?} case={case:?}"
    );
    let by_gap: Vec<usize> = [-10.0f32, -1.0, 0.0, 6.0, 32.0]
        .iter()
        .map(|&g| capacity_with(case.font_size, case.padding, g))
        .collect();
    prop_assert!(
        by_gap.windows(2).all(|pair| pair[0] >= pair[1]),
        "capacity_non_increasing_in_gap by_gap={by_gap:?} case={case:?}"
    );
}

#[tear_pbt::test(runs = 200, seed = 505, failure_dir = "none")]
fn overlay_derived_size_finite_and_positive_without_override(case: SizingCase) {
    let cfg = sizing_config_of(
        case.font_size,
        case.padding,
        case.gap,
        case.min_bubble_width,
        case.max_keys,
        case.vertical,
    );
    let mut state = State::new(cfg.clone());
    state.set_surface((case.screen_w, case.screen_h));
    let size = overlay_size_for(&state, &cfg);
    prop_assert!(
        size.0.is_finite() && size.0 > 0.0,
        "overlay_width_finite_and_positive_without_override size={size:?} case={case:?}"
    );
    prop_assert!(
        size.1.is_finite() && size.1 > 0.0,
        "overlay_height_finite_and_positive_without_override size={size:?} case={case:?}"
    );
}

#[tear_pbt::test(runs = 120, seed = 506)]
fn overlay_derived_size_finite_and_positive_for_sane_configs(
    cx: &mut PropCx<'_>,
    case: SizingCase,
) {
    if !(case.font_size > 0.0 && case.padding >= 0.0 && case.gap >= 0.0) {
        cx.collect("hostile");
        return;
    }
    cx.collect("sane");
    let cfg = sizing_config_of(
        case.font_size,
        case.padding,
        case.gap,
        case.min_bubble_width,
        case.max_keys,
        case.vertical,
    );
    let mut state = State::new(cfg.clone());
    state.set_surface((case.screen_w, case.screen_h));
    let size = overlay_size_for(&state, &cfg);
    prop_assert!(
        size.0.is_finite() && size.0 > 0.0,
        "sane_overlay_width_finite_and_positive size={size:?} case={case:?}"
    );
    prop_assert!(
        size.1.is_finite() && size.1 > 0.0,
        "sane_overlay_height_finite_and_positive size={size:?} case={case:?}"
    );
}

#[derive(Clone, Debug, Arbitrary)]
struct OverrideCase {
    base: SizingCase,
    #[arbitrary(with = override_dim_gen())]
    width: Option<f32>,
    #[arbitrary(with = override_dim_gen())]
    height: Option<f32>,
}

fn override_dim_gen() -> Gen<Option<f32>> {
    r#gen::constant_from(vec![
        None,
        Some(-5.0f32),
        Some(0.0),
        Some(200.0),
        Some(400.0),
    ])
}

#[tear_pbt::test(runs = 120, seed = 507)]
fn overlay_explicit_width_and_height_overrides_are_used_verbatim(case: OverrideCase) {
    let mut cfg = sizing_config_of(
        case.base.font_size,
        case.base.padding,
        case.base.gap,
        case.base.min_bubble_width,
        case.base.max_keys,
        case.base.vertical,
    );
    cfg.width = case.width;
    cfg.height = case.height;
    let mut state = State::new(cfg.clone());
    state.set_surface((case.base.screen_w, case.base.screen_h));
    let size = overlay_size_for(&state, &cfg);
    if let Some(width) = case.width {
        prop_assert_eq!(
            size.0,
            width,
            "explicit_width_override_used_verbatim size={size:?} case={case:?}"
        );
    }
    if let Some(height) = case.height {
        prop_assert_eq!(
            size.1,
            height,
            "explicit_height_override_used_verbatim size={size:?} case={case:?}"
        );
    }
}

#[derive(Clone, Debug, Arbitrary)]
struct FullScreenCase {
    base: SizingCase,
    free_float: bool,
    cursor_source: bool,
}

#[tear_pbt::test(runs = 120, seed = 508)]
fn overlay_full_screen_returns_surface_verbatim(case: FullScreenCase) {
    let mut cfg = sizing_config_of(
        case.base.font_size,
        case.base.padding,
        case.base.gap,
        case.base.min_bubble_width,
        case.base.max_keys,
        case.base.vertical,
    );
    cfg.motion = if case.free_float {
        Motion::FreeFloat
    } else {
        Motion::Anchored
    };
    cfg.anchor_source = if case.cursor_source {
        AnchorSource::Cursor
    } else {
        AnchorSource::Screen
    };
    cfg.width = Some(-5.0);
    cfg.height = Some(0.0);
    let mut state = State::new(cfg.clone());
    state.set_surface((case.base.screen_w, case.base.screen_h));
    let size = overlay_size_for(&state, &cfg);
    if cfg.full_screen() {
        prop_assert_eq!(
            size,
            (case.base.screen_w, case.base.screen_h),
            "full_screen_overlay_returns_surface_verbatim size={size:?} case={case:?}"
        );
    }
}

fn opacity_mode_gen() -> Gen<OpacityMode> {
    r#gen::constant_from(vec![
        OpacityMode::Static,
        OpacityMode::ByLength,
        OpacityMode::ByTime,
        OpacityMode::Both,
    ])
}

fn opacity_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-0.5f32, 0.0, 1.0, 2.0])
}

fn opacity_min_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-0.5f32, 0.0, 0.25, 0.5, 1.0, 2.0])
}

fn falloff_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-1.0f32, 0.0, 1.0, 3.0])
}

fn age_gen() -> Gen<f64> {
    r#gen::constant_from(vec![-1.0f64, 0.0, 0.5, 99.0])
}

fn bubble_n_gen() -> Gen<usize> {
    r#gen::constant_from(vec![0usize, 1, 2, 8])
}

fn bubble_i_gen() -> Gen<usize> {
    r#gen::constant_from(vec![0usize, 1, 3, 7, 8, 99])
}

fn alpha_config_of(mode: OpacityMode, opacity: f32, opacity_min: f32, falloff: f32) -> Config {
    Config {
        opacity_mode: mode,
        opacity,
        opacity_min,
        opacity_falloff: falloff,
        key_lifetime_ms: 1000,
        opacity_fade_ms: None,
        ..Default::default()
    }
}

#[derive(Clone, Debug, Arbitrary)]
struct AlphaCase {
    #[arbitrary(with = opacity_mode_gen())]
    mode: OpacityMode,
    #[arbitrary(with = opacity_gen())]
    opacity: f32,
    #[arbitrary(with = opacity_min_gen())]
    opacity_min: f32,
    #[arbitrary(with = falloff_gen())]
    falloff: f32,
    #[arbitrary(with = age_gen())]
    age: f64,
    #[arbitrary(with = bubble_n_gen())]
    n: usize,
    #[arbitrary(with = bubble_i_gen())]
    i: usize,
}

#[tear_pbt::test(runs = 200, seed = 509)]
fn bubble_alpha_within_clamped_opacity_range_for_finite_inputs(case: AlphaCase) {
    let cfg = alpha_config_of(case.mode, case.opacity, case.opacity_min, case.falloff);
    let alpha = bubble_alpha(&cfg, case.n, case.i, case.age);
    let base = case.opacity.clamp(0.0, 1.0);
    let lo = case.opacity_min.clamp(0.0, base);
    prop_assert!(
        alpha.is_finite() && (lo..=base).contains(&alpha),
        "bubble_alpha_within_clamped_opacity_range alpha={alpha} lo={lo} base={base} case={case:?}"
    );
}

#[tear_pbt::test(runs = 150, seed = 510)]
fn bubble_alpha_length_and_age_monotonicity_matches_mode(case: AlphaCase) {
    let cfg = alpha_config_of(case.mode, case.opacity, case.opacity_min, case.falloff);
    let last = case.n.saturating_sub(1);
    match case.mode {
        OpacityMode::Static => {
            prop_assert_eq!(
                bubble_alpha(&cfg, case.n, case.i, case.age),
                bubble_alpha(&cfg, case.n, 0, 0.0),
                "static_bubble_alpha_independent_of_index_and_age case={case:?}"
            );
        }
        OpacityMode::ByLength | OpacityMode::Both => {
            let first = bubble_alpha(&cfg, case.n, 0, case.age);
            let newest = bubble_alpha(&cfg, case.n, last, case.age);
            prop_assert!(
                first <= newest,
                "by_length_bubble_alpha_non_decreasing_in_index first={first} newest={newest} case={case:?}"
            );
        }
        OpacityMode::ByTime => {
            let fresh = bubble_alpha(&cfg, case.n, case.i, 0.0);
            let stale = bubble_alpha(&cfg, case.n, case.i, 99.0);
            prop_assert!(
                fresh >= stale,
                "by_time_bubble_alpha_non_increasing_in_age fresh={fresh} stale={stale} case={case:?}"
            );
        }
    }
    if case.mode == OpacityMode::Both {
        let fresh = bubble_alpha(&cfg, case.n, case.i, 0.0);
        let stale = bubble_alpha(&cfg, case.n, case.i, 99.0);
        prop_assert!(
            fresh >= stale,
            "both_bubble_alpha_non_increasing_in_age fresh={fresh} stale={stale} case={case:?}"
        );
    }
}

#[tear_pbt::test(runs = 120, seed = 511, failure_dir = "none")]
fn bubble_alpha_finite_and_in_unit_range_for_nonfinite_opacity_inputs(case: AlphaHostileCase) {
    let cfg = alpha_config_of(case.mode, case.opacity, case.opacity_min, case.falloff);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        bubble_alpha(&cfg, case.n, case.i, case.age)
    }));
    match result {
        Ok(alpha) => prop_assert!(
            alpha.is_finite() && (0.0..=1.0).contains(&alpha),
            "bubble_alpha_finite_and_in_unit_range alpha={alpha} case={case:?}"
        ),
        Err(_) => prop_assert!(
            false,
            "bubble_alpha_does_not_panic_on_nonfinite_opacity_inputs case={case:?}"
        ),
    }
}

#[derive(Clone, Debug, Arbitrary)]
struct AlphaHostileCase {
    #[arbitrary(with = opacity_mode_gen())]
    mode: OpacityMode,
    #[arbitrary(with = opacity_hostile_gen())]
    opacity: f32,
    #[arbitrary(with = opacity_min_hostile_gen())]
    opacity_min: f32,
    #[arbitrary(with = falloff_gen())]
    falloff: f32,
    #[arbitrary(with = age_gen())]
    age: f64,
    #[arbitrary(with = bubble_n_gen())]
    n: usize,
    #[arbitrary(with = bubble_i_gen())]
    i: usize,
}

fn opacity_hostile_gen() -> Gen<f32> {
    r#gen::constant_from(vec![
        -0.5f32,
        0.0,
        1.0,
        2.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ])
}

fn opacity_min_hostile_gen() -> Gen<f32> {
    r#gen::constant_from(vec![0.25f32, -0.5, 1.0, f32::INFINITY, f32::NAN])
}

// ----- F. Presets name safety + round-trip -----

#[derive(Clone, Debug, Arbitrary)]
struct PresetCase {
    #[arbitrary(with = preset_name_gen())]
    name: String,
    #[arbitrary(with = r#gen::usize_range(0..=20))]
    max_keys: usize,
    #[arbitrary(with = preset_gap_gen())]
    gap: f32,
    #[arbitrary(with = preset_font_gen())]
    font_size: f32,
    #[arbitrary(with = preset_opacity_gen())]
    opacity: f32,
}

fn preset_gap_gen() -> Gen<f32> {
    r#gen::constant_from(vec![-1.0f32, 0.0, 6.0, 9.5])
}

fn preset_font_gen() -> Gen<f32> {
    r#gen::constant_from(vec![20.0f32, 40.0])
}

fn preset_opacity_gen() -> Gen<f32> {
    r#gen::constant_from(vec![0.5f32, 1.0])
}

fn preset_name_gen() -> Gen<String> {
    let names: Vec<String> = vec![
        "normal".to_owned(),
        "my-preset_1".to_owned(),
        "a b".to_owned(),
        "é-preset".to_owned(),
        "preset.toml".to_owned(),
        "a.b".to_owned(),
        ".hidden".to_owned(),
        "..".to_owned(),
        "../x".to_owned(),
        "a/b".to_owned(),
        "a\\b".to_owned(),
        "".to_owned(),
        "-leading-dash".to_owned(),
        "-".to_owned(),
        "_under".to_owned(),
        "a..b".to_owned(),
        "a".repeat(64),
        "a".repeat(65),
        "a".repeat(200),
    ];
    r#gen::constant_from(names)
}

fn unique_preset_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "hyprstroke-tear-{tag}-{}-{n}-{nanos}",
        std::process::id()
    ))
}

fn snapshot_outside(root: &Path, presets_dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(current: &Path, presets_dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(current) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path == presets_dir {
                continue;
            }
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => walk(&path, presets_dir, out),
                Ok(kind) if kind.is_file() => {
                    if let Ok(bytes) = std::fs::read(&path) {
                        out.insert(path, bytes);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, presets_dir, &mut out);
    out
}

fn plant_preset_sentinels(root: &Path) -> (PathBuf, BTreeMap<PathBuf, Vec<u8>>) {
    std::fs::create_dir_all(root).expect("create preset test root");
    let dir = root.join("presets");
    for (file, keys) in [
        ("sentinel.toml", 999),
        ("x.toml", 888),
        ("escape.toml", 777),
    ] {
        std::fs::write(root.join(file), format!("max_keys = {keys}\n"))
            .expect("plant preset sentinel");
    }
    let before = snapshot_outside(root, &dir);
    (dir, before)
}

fn preset_dir_listing(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    names
}

fn preset_config_of(case: &PresetCase) -> Config {
    Config {
        max_keys: case.max_keys,
        gap: case.gap,
        font_size: case.font_size,
        opacity: case.opacity,
        ..Default::default()
    }
}

#[tear_pbt::test(runs = 120, seed = 601)]
fn preset_save_load_roundtrips_or_rejects_cleanly_and_never_escapes_presets_dir(case: PresetCase) {
    let root = unique_preset_root("roundtrip");
    let (dir, before) = plant_preset_sentinels(&root);
    let cfg = preset_config_of(&case);
    // Preset load goes through `From<ConfigWire>`: finite negative gap -> 0, non-finite -> 6.0.
    let mut expected = cfg.clone();
    expected.gap = if expected.gap.is_finite() {
        expected.gap.max(0.0)
    } else {
        6.0
    };
    let cfg_value = toml::Value::try_from(&expected).expect("serialize preset config");
    let save_ok = save_user_preset_in(&dir, &case.name, &cfg).is_ok();
    let loaded = load_user_preset_in(&dir, &case.name).ok();
    let values_equal = loaded
        .as_ref()
        .is_some_and(|c| toml::Value::try_from(c).ok().as_ref() == Some(&cfg_value));
    let load_ok = loaded.is_some();
    let listing = preset_dir_listing(&dir);
    let after = snapshot_outside(&root, &dir);
    let _ = std::fs::remove_dir_all(&root);
    let preset_file = format!("{}.toml", case.name);
    prop_assert_eq!(
        after,
        before,
        "preset_save_load_never_modifies_files_outside_presets_dir name={:?}",
        case.name
    );
    if save_ok {
        prop_assert!(
            load_ok,
            "saved_preset_loads_back name={:?} listing={listing:?}",
            case.name
        );
        prop_assert!(
            values_equal,
            "saved_preset_roundtrips_to_sanitized_config name={:?} case={case:?}",
            case.name
        );
        prop_assert!(
            listing.contains(&preset_file),
            "saved_preset_file_created_inside_presets_dir name={:?} listing={listing:?}",
            case.name
        );
    } else {
        prop_assert!(
            !load_ok,
            "rejected_preset_save_does_not_load name={:?}",
            case.name
        );
        prop_assert!(
            !listing.contains(&preset_file),
            "rejected_preset_save_creates_no_preset_file name={:?} listing={listing:?}",
            case.name
        );
    }
}

#[tear_pbt::test(runs = 120, seed = 602)]
fn preset_delete_never_escapes_presets_dir_and_removes_saved_preset(case: PresetCase) {
    let root = unique_preset_root("delete");
    let (dir, before) = plant_preset_sentinels(&root);
    let cfg = preset_config_of(&case);
    let save_ok = save_user_preset_in(&dir, &case.name, &cfg).is_ok();
    let delete_ok = delete_user_preset_in(&dir, &case.name).is_ok();
    let second_delete_ok = delete_user_preset_in(&dir, &case.name).is_ok();
    let load_after_ok = load_user_preset_in(&dir, &case.name).is_ok();
    let after = snapshot_outside(&root, &dir);
    let _ = std::fs::remove_dir_all(&root);
    prop_assert_eq!(
        after,
        before,
        "preset_delete_never_modifies_files_outside_presets_dir name={:?}",
        case.name
    );
    if save_ok {
        prop_assert!(delete_ok, "saved_preset_delete_is_ok name={:?}", case.name);
        prop_assert!(
            !load_after_ok,
            "deleted_preset_no_longer_loads name={:?}",
            case.name
        );
        prop_assert!(
            !second_delete_ok,
            "second_delete_of_removed_preset_is_err name={:?}",
            case.name
        );
    } else {
        prop_assert!(
            !delete_ok && !load_after_ok,
            "rejected_preset_save_and_delete_are_err name={:?} delete_ok={delete_ok} load_after_ok={load_after_ok}",
            case.name
        );
    }
}

// ----- G. Config legacy alias precedence -----

#[derive(Clone, Debug, Arbitrary)]
struct LegacyCase {
    #[arbitrary(with = separation_raw_gen())]
    separation: Option<String>,
    #[arbitrary(with = trigger_gen())]
    by_max_keys: Option<bool>,
    #[arbitrary(with = trigger_gen())]
    by_space: Option<bool>,
    #[arbitrary(with = trigger_gen())]
    by_time: Option<bool>,
    #[arbitrary(with = trigger_gen())]
    by_enter: Option<bool>,
}

fn separation_raw_gen() -> Gen<Option<String>> {
    r#gen::constant_from(vec![
        None,
        Some("\"none\"".to_owned()),
        Some("\"time\"".to_owned()),
        Some("\"count\"".to_owned()),
        Some("\"space\"".to_owned()),
        Some("\"enter\"".to_owned()),
        Some("\"bogus\"".to_owned()),
        Some("\"\"".to_owned()),
        Some("\"Space\"".to_owned()),
        Some("3".to_owned()),
    ])
}

fn trigger_gen() -> Gen<Option<bool>> {
    r#gen::constant_from(vec![None, Some(true), Some(false)])
}

fn alias_toggles(raw: &str) -> Option<(bool, bool, bool, bool)> {
    match raw {
        "\"none\"" => Some((false, false, false, false)),
        "\"time\"" => Some((false, false, true, false)),
        "\"count\"" => Some((true, false, false, false)),
        "\"space\"" => Some((false, true, false, false)),
        "\"enter\"" => Some((false, false, false, true)),
        _ => None,
    }
}

#[tear_pbt::test(runs = 400, seed = 701)]
fn legacy_separation_alias_fills_only_unset_separate_by_toggles(case: LegacyCase) {
    let mut text = String::new();
    if let Some(raw) = &case.separation {
        text.push_str(&format!("separation = {raw}\n"));
    }
    for (key, value) in [
        ("separate_by_max_keys", case.by_max_keys),
        ("separate_by_space", case.by_space),
        ("separate_by_time", case.by_time),
        ("separate_by_enter", case.by_enter),
    ] {
        if let Some(flag) = value {
            text.push_str(&format!("{key} = {flag}\n"));
        }
    }
    let invalid_separation = case
        .separation
        .as_deref()
        .is_some_and(|raw| alias_toggles(raw).is_none());
    match toml::from_str::<Config>(&text) {
        Err(err) => prop_assert!(
            invalid_separation,
            "invalid_separation_value_is_the_only_parse_error text={text:?} err={err} case={case:?}"
        ),
        Ok(config) => {
            prop_assert!(
                !invalid_separation,
                "invalid_separation_value_is_a_parse_error text={text:?} case={case:?}"
            );
            let (alias_max, alias_space, alias_time, alias_enter) = case
                .separation
                .as_deref()
                .and_then(alias_toggles)
                .unwrap_or((false, false, false, false));
            let expected = (
                case.by_max_keys.unwrap_or(alias_max),
                case.by_space.unwrap_or(alias_space),
                case.by_time.unwrap_or(alias_time),
                case.by_enter.unwrap_or(alias_enter),
            );
            let resolved = (
                config.separate_by_max_keys,
                config.separate_by_space,
                config.separate_by_time,
                config.separate_by_enter,
            );
            prop_assert_eq!(
                resolved,
                expected,
                "explicit_separate_by_beats_separation_alias_and_unset_fills_from_it text={text:?} case={case:?}"
            );
        }
    }
}

// ----- H. State sequences deeper -----

fn expire_exactly_lapsed(state: &mut State, t: f64, step: usize) {
    let lifetime_s = state.config.key_lifetime_ms as f64 / 1000.0;
    let pre = snapshot(state);
    let expected: Vec<KeySnapshot> = pre
        .iter()
        .filter(|k| t - k.combo_at < lifetime_s)
        .cloned()
        .collect();
    let dropped = state.expire(t);
    prop_assert_eq!(
        snapshot(state),
        expected,
        "final_expire_drops_exactly_combos_past_lifetime step={step} t={t} lifetime_ms={} pre_ids={:?}",
        state.config.key_lifetime_ms,
        pre.iter().map(|k| k.id).collect::<Vec<_>>()
    );
    prop_assert_eq!(
        dropped,
        pre.len() != expected.len(),
        "final_expire_returns_true_iff_it_dropped_a_key step={step} t={t}"
    );
    let before_second = snapshot(state);
    prop_assert!(
        !state.expire(t),
        "final_second_expire_at_same_time_returns_false step={step} t={t}"
    );
    prop_assert_eq!(
        snapshot(state),
        before_second,
        "final_second_expire_at_same_time_leaves_keys_unchanged step={step} t={t}"
    );
}

#[tear_pbt::test(runs = 300, seed = 801)]
fn state_sequence_advance_only_leaves_keys_unchanged_and_final_expire_is_exact(case: StateCase) {
    let mut state = State::new(config_of(&case));
    let mut offset_ms: u64 = 0;
    for (step, action) in case.actions.iter().enumerate() {
        state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
        if matches!(action, Action::AdvanceOnly(_)) {
            let before = snapshot(&state);
            apply_action(&mut state, action, &mut offset_ms);
            prop_assert_eq!(
                snapshot(&state),
                before,
                "advance_only_without_expire_leaves_shown_keys_unchanged step={step} action={action:?}"
            );
        } else {
            apply_action(&mut state, action, &mut offset_ms);
        }
        assert_structural_invariants(&state, step, action);
    }
    state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
    expire_exactly_lapsed(&mut state, offset_ms as f64 / 1000.0, case.actions.len());
}

fn release_biased_action_gen() -> Gen<Action> {
    r#gen::constant_from(vec![
        Action::ReleaseKeyA,
        Action::ReleaseKeyA,
        Action::ReleaseKeyA,
        Action::ReleaseKeyB,
        Action::ReleaseKeyB,
        Action::ReleaseKeyB,
        Action::ReleaseShiftLeft,
        Action::ReleaseShiftLeft,
        Action::ReleaseControlLeft,
        Action::ReleaseControlLeft,
        Action::ReleaseSpace,
        Action::ReleaseSpace,
        Action::ReleaseReturn,
        Action::ReleaseReturn,
        Action::PressKeyA,
        Action::PressKeyB,
        Action::PressShiftLeft,
        Action::PressControlLeft,
        Action::FeedKeyA,
        Action::FeedKeyB,
        Action::AdvanceMs(100),
        Action::AdvanceOnly(150),
        Action::Expire,
    ])
}

#[derive(Clone, Debug, Arbitrary)]
struct ReleaseHeavyCase {
    base: StateCase,
    #[arbitrary(with = r#gen::vec(release_biased_action_gen(), 0..=40))]
    actions: Vec<Action>,
}

#[tear_pbt::test(runs = 300, seed = 802)]
fn state_sequence_release_heavy_keeps_invariants_and_release_never_changes_keys(
    case: ReleaseHeavyCase,
) {
    let mut state = State::new(config_of(&case.base));
    let mut offset_ms: u64 = 0;
    for (step, action) in case.actions.iter().enumerate() {
        state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
        if release_code(action).is_some() {
            let before = snapshot(&state);
            apply_action(&mut state, action, &mut offset_ms);
            prop_assert_eq!(
                snapshot(&state),
                before,
                "key_release_never_changes_shown_keys step={step} action={action:?}"
            );
        } else {
            apply_action(&mut state, action, &mut offset_ms);
        }
        assert_structural_invariants(&state, step, action);
    }
    state.set_fixed_elapsed(offset_ms as f64 / 1000.0);
    expire_exactly_lapsed(&mut state, offset_ms as f64 / 1000.0, case.actions.len());
}
