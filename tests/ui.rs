use hyprstroke::config::Anchor;
use hyprstroke::config::AnchorSource;
use hyprstroke::config::ComboOrder;
use hyprstroke::config::Config;
use hyprstroke::config::CursorCorner;
use hyprstroke::config::FloatDirection;
use hyprstroke::config::KeyOrientation;
use hyprstroke::config::Motion;
use hyprstroke::config::OpacityMode;
use hyprstroke::config::TextAlign;
use hyprstroke::key::from_code;
use hyprstroke::sizing;
use hyprstroke::state::State;
use hyprstroke::view::bubble_alpha;
use hyprstroke::view::bubble_key;
use hyprstroke::view::cluster_origin;
use hyprstroke::view::combo_label;
use hyprstroke::view::float_position;
use hyprstroke::view::label_width;
use hyprstroke::view::shown_separations;
use hyprstroke::view::view;
use rune::Env;
use rune::Runtime;

const CODES: &[&str] = &[
    "KEY_A",
    "KEY_B",
    "KEY_C",
    "KEY_D",
    "KEY_E",
    "KEY_F",
    "Shift_L",
    "ControlLeft",
];

fn keys_rect(anchor: Anchor, count: usize) -> [f32; 4] {
    let config = Config {
        anchor,
        max_keys: 8,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in CODES.iter().take(count) {
        state.feed(from_code(code));
    }
    let mut rt = Runtime::new(state, view, (620.0, 140.0), Env::new(true, 2.0));
    rt.frame(0.0);
    rt.presented("keys").unwrap().0
}

fn state_with(codes: &[&str]) -> State {
    let mut state = State::new(Config::default());
    for code in codes {
        state.feed(from_code(code));
    }
    state
}

fn rendered_label(rt: &Runtime<State>, key: &str) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .and_then(|element| element.label)
}

#[test]
fn keystroke_mode_renders_one_bubble_per_key() {
    let state = state_with(&["KEY_H", "KEY_I"]);
    let keys = bubble_keys(&state);
    let mut rt = Runtime::new(state, view, (620.0, 140.0), Env::new(true, 2.0));
    rt.frame(0.0);

    assert!(rt.find("keys").is_some());
    assert_eq!(keys.len(), 2);
    for key in &keys {
        assert!(rt.find(key).is_some(), "missing bubble {key}");
    }
}

fn combo_state(max_keys: bool, space: bool, by_time: bool) -> State {
    let config = Config {
        separate_by_max_keys: max_keys,
        separate_by_space: space,
        separate_by_time: by_time,
        separation_size: 2,
        separation_gap_ms: 250,
        anchor: Anchor::BottomLeft,
        ..Default::default()
    };
    State::new(config)
}

fn bubble_keys(state: &State) -> Vec<String> {
    (0..state.separations_len())
        .map(|separation| bubble_key(state, separation))
        .collect()
}

fn render(state: State) -> (Runtime<State>, Vec<String>) {
    let keys = bubble_keys(&state);
    let surface = sizing::overlay_size_for(&state, &state.config);
    let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
    rt.frame(0.0);
    (rt, keys)
}

#[test]
fn separation_merges_keys_into_one_bubble_with_joined_label() {
    let mut state = combo_state(true, false, false);
    for code in ["KEY_H", "KEY_I"] {
        state.feed(from_code(code));
    }
    assert_eq!(combo_label(&state, 0), "H I");

    let (rt, keys) = render(state);
    assert_eq!(keys.len(), 1, "a 2-key combo must be one bubble");
    assert!(rt.find(&keys[0]).is_some());
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("H I"));
}

#[test]
fn each_combo_gets_its_own_bubble() {
    let mut state = combo_state(true, false, false);
    for code in ["KEY_A", "KEY_B", "KEY_C", "KEY_D"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_count(), 2);
    assert_eq!(combo_label(&state, 0), "A B");
    assert_eq!(combo_label(&state, 1), "C D");

    let (rt, keys) = render(state);
    assert_eq!(keys.len(), 2);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A B"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("C D"));
}

#[test]
fn space_trigger_puts_a_visible_marker_inside_the_bubble() {
    let mut state = combo_state(false, true, false);
    for code in ["KEY_H", "KEY_E", "KEY_L", "KEY_L", "KEY_O", "Space"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_count(), 1);
    assert_eq!(state.separation_members(0), vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(combo_label(&state, 0), "H E L L O␣");

    let (rt, keys) = render(state);
    assert_eq!(keys.len(), 1, "the Space stays in the one combo");
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("H E L L O␣"));
    assert!(rt.find("sep-0").is_none());
    assert!(rt.find("sep-1").is_none());
}

#[test]
fn space_closed_bubble_ends_with_a_visible_marker() {
    let mut state = combo_state(false, true, false);
    for code in ["KEY_H", "KEY_E", "KEY_L", "KEY_L", "KEY_O", "Space"] {
        state.feed(from_code(code));
    }
    assert_eq!(combo_label(&state, 0), "H E L L O␣");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("H E L L O␣"));
    assert!(rt.find("sep-0").is_none(), "no separate marker node");
}

#[test]
fn left_space_closed_combo_keeps_the_marker_last() {
    let config: Config =
        toml::from_str("separate_by_space = true\ncombo_order = \"left\"\n").unwrap();
    let mut state = State::new(config);
    for code in ["KEY_A", "KEY_B", "Space"] {
        state.feed(from_code(code));
    }
    assert_eq!(combo_label(&state, 0), "B A␣");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("B A␣"));
}

#[test]
fn visible_marker_adds_to_the_measured_bubble_width() {
    let cfg = Config::default();
    let plain = hyprstroke::view::label_width(&cfg, "ABCDEFGHIJ");
    let marked = hyprstroke::view::label_width(&cfg, "ABCDEFGHIJ␣");
    assert!(
        marked > plain,
        "the visible marker must widen the label: {plain} -> {marked}"
    );
}

#[test]
fn enter_closed_bubble_ends_with_a_visible_marker() {
    let config = Config {
        separate_by_enter: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["KEY_A", "KEY_B", "Return"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_count(), 1);
    assert_eq!(combo_label(&state, 0), "A B↵");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A B↵"));
    assert!(rt.find("sep-0").is_none(), "no separate marker node");
}

#[test]
fn left_enter_closed_combo_keeps_the_marker_last() {
    let config = Config {
        separate_by_enter: true,
        combo_order: ComboOrder::Left,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["KEY_A", "KEY_B", "Return"] {
        state.feed(from_code(code));
    }
    assert_eq!(combo_label(&state, 0), "B A↵");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("B A↵"));
}

#[test]
fn unclosed_combo_has_no_trailing_marker() {
    let mut state = combo_state(true, false, false);
    for code in ["KEY_A", "KEY_B"] {
        state.feed(from_code(code));
    }
    let label = combo_label(&state, 0);
    assert_eq!(label, "A B");
    assert!(!label.ends_with('␣') && !label.ends_with('↵'));

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A B"));
}

#[test]
fn no_separator_elements_are_ever_emitted() {
    let mut state = combo_state(true, true, true);
    for code in ["KEY_A", "KEY_B", "Space", "KEY_C", "KEY_D"] {
        state.feed(from_code(code));
    }
    let (rt, _) = render(state);
    for i in 0..8 {
        assert!(
            rt.find(&format!("sep-{i}")).is_none(),
            "sep-{i} still emitted"
        );
    }
}

#[test]
fn combo_label_omits_hidden_modifiers_without_moving_boundaries() {
    let config = Config {
        show_modifiers: false,
        separate_by_max_keys: true,
        separation_size: 2,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["ControlLeft", "KEY_A", "KEY_B", "KEY_C"] {
        state.feed(from_code(code));
    }

    assert_eq!(state.separation_count(), 2);
    assert_eq!(state.separation_members(0), vec![0, 1]);
    assert_eq!(state.separation_members(1), vec![2, 3]);
    assert_eq!(combo_label(&state, 0), "A");
    assert_eq!(combo_label(&state, 1), "B C");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("B C"));
}

#[test]
fn space_triggered_combo_keeps_visible_marker_with_hidden_modifier() {
    let config = Config {
        show_modifiers: false,
        separate_by_space: true,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["ControlLeft", "KEY_H", "KEY_I", "Space"] {
        state.feed(from_code(code));
    }

    assert_eq!(state.separation_count(), 1);
    assert_eq!(state.separation_members(0), vec![0, 1, 2, 3]);
    assert_eq!(combo_label(&state, 0), "H I␣");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("H I␣"));
}

#[test]
fn combo_label_keeps_visible_modifiers_when_show_modifiers_is_on() {
    let config = Config {
        show_modifiers: true,
        separate_by_max_keys: true,
        separation_size: 4,
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["ControlLeft", "KEY_A"] {
        state.feed(from_code(code));
    }

    assert_eq!(combo_label(&state, 0), "Ctrl A");
}

#[test]
fn bubbles_have_a_positive_size() {
    let state = state_with(&["KEY_A"]);
    let keys = bubble_keys(&state);
    let mut rt = Runtime::new(state, view, (620.0, 140.0), Env::new(true, 2.0));
    rt.frame(0.0);

    let (rect, _) = rt.presented(&keys[0]).unwrap();
    assert!(rect[2] > 0.0 && rect[3] > 0.0, "bubble rect: {rect:?}");
}

#[test]
fn left_anchor_holds_left_edge_as_bubbles_grow() {
    let one = keys_rect(Anchor::TopLeft, 1);
    let eight = keys_rect(Anchor::TopLeft, 8);

    assert!(
        eight[2] > one[2] + 20.0,
        "content did not grow: {one:?} -> {eight:?}"
    );
    assert!(
        (one[0] - eight[0]).abs() < 0.5,
        "left edge moved: {one:?} -> {eight:?}"
    );
}

#[test]
fn right_anchor_holds_right_edge_as_bubbles_grow() {
    let one = keys_rect(Anchor::BottomRight, 1);
    let eight = keys_rect(Anchor::BottomRight, 8);

    let right_one = one[0] + one[2];
    let right_eight = eight[0] + eight[2];
    assert!(
        one[2] < eight[2] - 20.0,
        "content did not grow: {one:?} -> {eight:?}"
    );
    assert!(
        (right_one - right_eight).abs() < 0.5,
        "right edge moved: {one:?} -> {eight:?}"
    );
}

#[test]
fn vertical_layout_swaps_axis() {
    fn layout(orientation: KeyOrientation) -> ([f32; 4], [f32; 4], [f32; 4]) {
        let config = Config {
            key_orientation: orientation,
            max_keys: 8,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.set_surface((2400.0, 1400.0));
        for code in CODES {
            state.feed(from_code(code));
        }
        let bubble_keys = bubble_keys(&state);
        let mut rt = Runtime::new(state, view, (620.0, 600.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let keys = rt.presented("keys").unwrap().0;
        let first = rt.presented(&bubble_keys[0]).unwrap().0;
        let last = rt.presented(&bubble_keys[7]).unwrap().0;
        (keys, first, last)
    }

    let (keys, first, last) = layout(KeyOrientation::Vertical);
    assert!(
        keys[3] > keys[2],
        "vertical keys must be taller than wide: {keys:?}"
    );
    assert!(
        first[1] < last[1],
        "vertical keys must stack downward: {first:?} -> {last:?}"
    );

    let (keys, first, last) = layout(KeyOrientation::Horizontal);
    assert!(
        keys[2] > keys[3],
        "horizontal keys must be wider than tall: {keys:?}"
    );
    assert!(
        first[0] < last[0],
        "horizontal keys must run rightward: {first:?} -> {last:?}"
    );
}

const WIDE_CODES: &[&str] = &[
    "Shift_L",
    "Super_L",
    "CapsLock",
    "ControlLeft",
    "Shift_L",
    "Super_L",
    "CapsLock",
    "ControlLeft",
];

fn wide_state(orientation: KeyOrientation, anchor: Anchor) -> State {
    let config = Config {
        key_orientation: orientation,
        anchor,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((2400.0, 1400.0));
    for code in WIDE_CODES {
        state.feed(from_code(code));
    }
    state
}

fn assert_inside(rect: [f32; 4], surface: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -1.0
            && rect[1] >= -1.0
            && rect[0] + rect[2] <= surface.0 + 1.0
            && rect[1] + rect[3] <= surface.1 + 1.0,
        "{what} {rect:?} escapes surface {surface:?}"
    );
}

#[test]
fn eight_wide_modifiers_fit_horizontally_at_derived_size() {
    let state = wide_state(KeyOrientation::Horizontal, Anchor::BottomRight);
    let bubble_keys = bubble_keys(&state);
    let surface = sizing::overlay_size_for(&state, &state.config);
    let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
    rt.frame(0.0);

    assert_inside(rt.presented("keys").unwrap().0, surface, "keys");
    for key in bubble_keys {
        assert_inside(rt.presented(&key).unwrap().0, surface, &key);
    }
}

#[test]
fn eight_wide_modifiers_fit_vertically_at_right_anchor() {
    let state = wide_state(KeyOrientation::Vertical, Anchor::BottomRight);
    let bubble_keys = bubble_keys(&state);
    let surface = sizing::overlay_size_for(&state, &state.config);
    let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
    rt.frame(0.0);

    for key in bubble_keys {
        let rect = rt.presented(&key).unwrap().0;
        assert!(
            rect[0] >= -1.0 && rect[0] + rect[2] <= surface.0 + 1.0,
            "{key} {rect:?} escapes surface width {surface:?}"
        );
    }
}

#[test]
fn eight_single_chars_still_fit_at_derived_size() {
    for orientation in [KeyOrientation::Horizontal, KeyOrientation::Vertical] {
        let config = Config {
            key_orientation: orientation,
            anchor: Anchor::BottomRight,
            ..Default::default()
        };
        let mut state = State::new(config);
        for code in [
            "KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E", "KEY_F", "KEY_G", "KEY_H",
        ] {
            state.feed(from_code(code));
        }
        let surface = sizing::overlay_size_for(&state, &state.config);
        let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
        rt.frame(0.0);
        assert_inside(rt.presented("keys").unwrap().0, surface, "keys");
    }
}

#[test]
fn bubbles_fit_at_font_and_padding_extremes() {
    for font_size in [10.0, 20.0, 40.0] {
        for padding in [0.0, 10.0, 24.0, 32.0] {
            for orientation in [KeyOrientation::Horizontal, KeyOrientation::Vertical] {
                let config = Config {
                    font_size,
                    padding,
                    key_orientation: orientation,
                    anchor: Anchor::BottomRight,
                    ..Default::default()
                };

                let mut state = State::new(config);
                state.set_surface((4400.0, 2600.0));
                for code in WIDE_CODES {
                    state.feed(from_code(code));
                }
                let bubble_keys = bubble_keys(&state);
                let surface = sizing::overlay_size_for(&state, &state.config);
                let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
                rt.frame(0.0);

                for key in bubble_keys {
                    let rect = rt.presented(&key).unwrap().0;
                    assert!(
                        rect[0] >= -1.0
                            && rect[1] >= -1.0
                            && rect[0] + rect[2] <= surface.0 + 1.0
                            && rect[1] + rect[3] <= surface.1 + 1.0,
                        "font={font_size} pad={padding} {orientation:?}: {key} {rect:?} escapes {surface:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn overlay_size_for_is_independent_of_label_content() {
    let config = Config::default();
    let mut narrow = State::new(config.clone());
    for code in ["KEY_A", "KEY_B"] {
        narrow.feed(from_code(code));
    }
    let mut wide = State::new(config.clone());
    for code in ["Shift_L", "Super_L", "CapsLock", "ScrollLock"] {
        wide.feed(from_code(code));
    }
    let narrow_size = sizing::overlay_size_for(&narrow, &narrow.config);
    let wide_size = sizing::overlay_size_for(&wide, &wide.config);
    assert_eq!(
        narrow_size, wide_size,
        "label content changed the surface: {narrow_size:?} -> {wide_size:?}"
    );
}

/// 1920x1200 physical at 1.25 scale, as reported by `cursor::screen_size()`.
const LOGICAL_SCREEN: (f32, f32) = (1536.0, 960.0);

fn capacity_state(orientation: KeyOrientation) -> (State, Config) {
    let config = Config {
        key_orientation: orientation,
        max_keys: 8,
        ..Default::default()
    };
    let mut state = State::new(config.clone());
    state.set_surface(LOGICAL_SCREEN);
    (state, config)
}

#[test]
fn horizontal_capacity_caps_surface_to_the_screen_width() {
    let (state, config) = capacity_state(KeyOrientation::Horizontal);
    let size = sizing::overlay_size_for(&state, &config);
    assert!(
        size.0 <= LOGICAL_SCREEN.0,
        "surface {size:?} exceeds the {}pt screen width",
        LOGICAL_SCREEN.0
    );
}

#[test]
fn feed_caps_visible_bubbles_and_drops_oldest_first() {
    let (mut state, _) = capacity_state(KeyOrientation::Horizontal);
    state.config.max_keys = 3;
    for code in ["KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E", "KEY_F"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separations_len(), 3, "max_keys caps visible bubbles");
    assert_eq!(
        state.labels(),
        "DEF",
        "the oldest bubbles must be dropped first"
    );
}

#[test]
fn vertical_capacity_keeps_max_keys_within_the_screen_height() {
    let (mut state, config) = capacity_state(KeyOrientation::Vertical);
    for code in [
        "KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E", "KEY_F", "KEY_G", "KEY_H",
    ] {
        state.feed(from_code(code));
    }
    assert_eq!(state.keys.len(), 8, "the vertical screen fits all 8 keys");
    let size = sizing::overlay_size_for(&state, &config);
    assert!(
        size.1 <= LOGICAL_SCREEN.1 - 48.0,
        "vertical surface {size:?} exceeds the usable height"
    );
}

#[test]
fn effective_capacity_is_independent_of_label_length() {
    fn measure(codes: &[&str]) -> (usize, (f32, f32)) {
        let (mut state, config) = capacity_state(KeyOrientation::Horizontal);
        for code in codes {
            state.feed(from_code(code));
        }
        (state.keys.len(), sizing::overlay_size_for(&state, &config))
    }
    let short = measure(&[
        "KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E", "KEY_F", "KEY_G", "KEY_H",
    ]);
    let long = measure(&[
        "ScrollLock",
        "CapsLock",
        "ControlLeft",
        "Shift_L",
        "Super_L",
        "PrintScreen",
        "Escape",
        "Backspace",
    ]);
    assert_eq!(short, long, "label content changed capacity or surface");
}

#[test]
fn geometry_uses_fixed_margins_and_no_inset() {
    let mut cfg = Config {
        anchor: Anchor::TopLeft,
        ..Default::default()
    };
    let (_, top_margin, _, top_inset) = hyprstroke::view::geometry(&cfg);
    assert_eq!((top_margin, top_inset), (0.0, 0.0));

    cfg.anchor = Anchor::BottomRight;
    let (_, bottom_margin, _, bottom_inset) = hyprstroke::view::geometry(&cfg);
    assert_eq!((bottom_margin, bottom_inset), (48.0, 0.0));
}

#[test]
fn default_surface_still_yields_a_finite_capacity() {
    let cfg = Config::default();
    let capacity = sizing::effective_capacity(State::new(cfg.clone()).surface, &cfg);
    assert!(
        capacity >= 1 && capacity <= cfg.max_keys,
        "capacity {capacity} out of range"
    );
}

#[test]
fn long_combo_labels_are_not_truncated_and_grow_the_bubble() {
    let config = Config {
        separate_by_max_keys: true,
        separation_size: 30,
        max_keys: 30,
        separator: "".to_owned(),
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((6400.0, 1400.0));
    for _ in 0..25 {
        state.feed(from_code("KEY_A"));
    }
    let label = combo_label(&state, 0);
    assert_eq!(label.chars().count(), 25, "label was truncated: {label}");
    assert_eq!(state.separation_count(), 1);

    let (rt, keys) = render(state);
    assert_eq!(
        rendered_label(&rt, &keys[0]).as_deref(),
        Some(label.as_str())
    );
    let width = rt.presented(&keys[0]).unwrap().0[2];
    assert!(
        width > 200.0,
        "a 25-character combo should be wide: {width}"
    );
}

#[test]
fn overlay_size_for_grows_with_max_keys() {
    let mut config = Config {
        max_keys: 4,
        ..Default::default()
    };
    let small = sizing::overlay_size_for(&State::new(config.clone()), &config);
    config.max_keys = 16;
    let large = sizing::overlay_size_for(&State::new(config.clone()), &config);
    assert!(
        large.0 > small.0,
        "max_keys did not grow the surface: {small:?} -> {large:?}"
    );
}

#[test]
fn min_bubble_width_is_folded_into_surface_sizing() {
    let mut cfg = Config {
        key_orientation: KeyOrientation::Horizontal,
        max_keys: 8,
        min_bubble_width: None,
        ..Default::default()
    };
    let base_ref = cfg.worst_case_bubble_width();
    let base_cap = sizing::effective_capacity(State::new(cfg.clone()).surface, &cfg);
    let _base_surface = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);

    cfg.min_bubble_width = Some(400.0);
    let wide_ref = cfg.worst_case_bubble_width();
    let wide_cap = sizing::effective_capacity(State::new(cfg.clone()).surface, &cfg);
    let wide_surface = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);

    assert!(
        base_ref < 400.0,
        "base reference should be the old ~240pt: {base_ref}"
    );
    assert!(
        wide_ref >= 400.0,
        "min width not folded into reference: {wide_ref}"
    );
    assert!(
        wide_cap < base_cap,
        "capacity overcounted with 400pt min: {base_cap} -> {wide_cap}"
    );
    assert!(
        wide_surface.0 >= wide_cap as f32 * 400.0,
        "surface too narrow for {wide_cap} bubbles of >=400pt: {:?}",
        wide_surface.0
    );
}

#[test]
fn overlay_size_for_honours_config_overrides() {
    let config = Config {
        width: Some(500.0),
        height: Some(50.0),
        ..Default::default()
    };
    let state = State::new(config.clone());
    assert_eq!(sizing::overlay_size_for(&state, &config), (500.0, 50.0));
}

#[test]
fn center_anchor_holds_center_as_bubbles_grow() {
    let one = keys_rect(Anchor::BottomCenter, 1);
    let eight = keys_rect(Anchor::BottomCenter, 8);

    let center_one = one[0] + one[2] / 2.0;
    let center_eight = eight[0] + eight[2] / 2.0;
    assert!(
        (center_one - center_eight).abs() < 0.5,
        "center moved: {one:?} -> {eight:?}"
    );
}

#[test]
fn time_trigger_starts_a_new_combo_after_the_gap() {
    let mut state = combo_state(false, false, true);
    for (code, at) in [("KEY_A", 0.0), ("KEY_B", 0.1), ("KEY_C", 0.4)] {
        state.set_elapsed(at);
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_of(1), 0);
    assert_eq!(state.separation_of(2), 1);
    assert_eq!(combo_label(&state, 0), "A B");
    assert_eq!(combo_label(&state, 1), "C");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A B"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("C"));
}

#[test]
fn max_keys_trigger_starts_a_combo_every_separation_size() {
    let mut state = combo_state(true, false, false);
    for code in ["KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_count(), 3);
    assert_eq!(combo_label(&state, 0), "A B");
    assert_eq!(combo_label(&state, 1), "C D");
    assert_eq!(combo_label(&state, 2), "E");

    let (rt, keys) = render(state);
    assert_eq!(keys.len(), 3);
    for key in &keys {
        assert!(rt.find(key).is_some(), "missing combo {key}");
    }
}

#[test]
fn space_trigger_ends_the_combo_but_keeps_the_space_inside() {
    let mut state = combo_state(false, true, false);
    for code in ["KEY_A", "Space", "KEY_B"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_of(1), 0);
    assert_eq!(state.separation_of(2), 1);
    assert_eq!(combo_label(&state, 0), "A␣");
    assert_eq!(combo_label(&state, 1), "B");

    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A␣"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("B"));
}

#[test]
fn all_triggers_can_be_active_together() {
    let mut state = combo_state(true, true, true);
    state.config.separation_size = 4;
    for (code, at) in [
        ("KEY_A", 0.0),
        ("Space", 0.1),
        ("KEY_B", 0.4),
        ("KEY_C", 0.5),
        ("KEY_D", 0.6),
        ("KEY_E", 0.7),
        ("KEY_F", 1.0),
    ] {
        state.set_elapsed(at);
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_of(2), 1, "Space closed combo 0");
    assert_eq!(
        state.separation_of(4),
        1,
        "max keys count resets after Space"
    );
    assert_eq!(state.separation_of(6), 2, "max keys closed combo 1");
    assert_eq!(combo_label(&state, 0), "A␣");
    assert_eq!(combo_label(&state, 1), "B C D E");
    assert_eq!(combo_label(&state, 2), "F");
}

#[test]
fn no_separation_keeps_each_key_in_its_own_bubble() {
    let mut state = combo_state(false, false, false);
    for code in ["KEY_A", "KEY_B", "KEY_C"] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separation_count(), 3);
    let (rt, keys) = render(state);
    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("B"));
    assert_eq!(rendered_label(&rt, &keys[2]).as_deref(), Some("C"));
    assert_eq!(keys.len(), 3);
}

fn float_state(direction: FloatDirection, anchor: Anchor, elapsed: f64) -> State {
    let config = Config {
        motion: Motion::FreeFloat,
        free_float_direction: direction,
        free_float_velocity: 120.0,
        anchor,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((800.0, 600.0));
    state.set_elapsed(0.0);
    state.feed(from_code("KEY_A"));
    state.set_elapsed(elapsed);
    state
}

fn float_y(state: &State) -> f32 {
    let keys = bubble_keys(state);
    let mut rt = Runtime::new(state.clone(), view, state.surface, Env::new(true, 2.0));
    rt.frame(0.0);
    rt.presented(&keys[0]).unwrap().0[1]
}

#[test]
fn free_float_position_advances_with_time() {
    let start = float_y(&float_state(FloatDirection::Up, Anchor::BottomCenter, 0.0));
    let later = float_y(&float_state(FloatDirection::Up, Anchor::BottomCenter, 1.0));
    assert!(
        (start - later - 120.0).abs() < 3.0,
        "expected ~120pt upward drift, got {start} -> {later}"
    );
}

#[test]
fn free_float_direction_follows_the_anchored_edge() {
    let bottom = float_y(&float_state(FloatDirection::Up, Anchor::BottomCenter, 1.0));
    let bottom_at_spawn = float_y(&float_state(FloatDirection::Up, Anchor::BottomCenter, 0.0));
    assert!(bottom < bottom_at_spawn, "bottom anchor must drift up");

    let top = float_y(&float_state(FloatDirection::Up, Anchor::TopCenter, 1.0));
    let top_at_spawn = float_y(&float_state(FloatDirection::Up, Anchor::TopCenter, 0.0));
    assert!(top > top_at_spawn, "top anchor must drift down");
}

fn topmost_bubble(rt: &Runtime<State>, keys: &[String], x: f32, y: f32) -> Option<String> {
    let picked = rt.element_at(x, y)?;
    let info = rt.elements();
    let mut idx = info
        .iter()
        .position(|element| element.path == picked.path())?;
    loop {
        if let Some(key) = info[idx].key.as_deref()
            && keys.iter().any(|candidate| candidate == key)
        {
            return Some(key.to_owned());
        }
        idx = info[idx].parent?;
    }
}

#[test]
fn free_float_newest_key_paints_last() {
    let mut state = float_state(FloatDirection::Up, Anchor::BottomCenter, 0.0);
    state.feed(from_code("KEY_B"));
    let keys = bubble_keys(&state);
    let mut rt = Runtime::new(state, view, (800.0, 600.0), Env::new(true, 2.0));
    rt.frame(0.0);
    let first = rt.presented(&keys[0]).unwrap().0;
    let top = topmost_bubble(
        &rt,
        &keys,
        first[0] + first[2] / 2.0,
        first[1] + first[3] / 2.0,
    );
    assert_eq!(
        top.as_deref(),
        Some(keys[1].as_str()),
        "newest bubble must paint on top"
    );
}

#[test]
fn cursor_corners_anchor_the_rendered_cluster_to_the_cursor() {
    let cursor = (400.0, 300.0);
    let expected_x = cursor.0;
    let expected_y = cursor.1;

    for (corner, anchor_right, anchor_bottom) in [
        (CursorCorner::TopLeft, false, false),
        (CursorCorner::TopRight, true, false),
        (CursorCorner::BottomLeft, false, true),
        (CursorCorner::BottomRight, true, true),
    ] {
        let config = Config {
            anchor_source: AnchorSource::Cursor,
            cursor_anchor_corner: corner,
            max_keys: 4,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.set_surface((800.0, 600.0));
        state.set_cursor(Some(cursor));
        for code in ["KEY_A", "KEY_B", "KEY_C"] {
            state.feed(from_code(code));
        }
        let mut rt = Runtime::new(state, view, (800.0, 600.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let rect = rt.presented("keys").unwrap().0;
        let (left, top) = (rect[0], rect[1]);
        let (right, bottom) = (left + rect[2], top + rect[3]);
        let x = if anchor_right { right } else { left };
        let y = if anchor_bottom { bottom } else { top };
        assert!(
            (x - expected_x).abs() <= 2.0,
            "{corner:?}: right/left edge {x} != cursor {expected_x}; rect {rect:?}"
        );
        assert!(
            (y - expected_y).abs() <= 2.0,
            "{corner:?}: bottom/top edge {y} != cursor {expected_y}; rect {rect:?}"
        );
    }
}

#[test]
fn cursor_corners_ignore_hidden_modifiers_when_anchoring() {
    let cursor = (400.0, 300.0);
    let expected_x = cursor.0;
    let expected_y = cursor.1;

    for (corner, anchor_right, anchor_bottom) in [
        (CursorCorner::TopLeft, false, false),
        (CursorCorner::TopRight, true, false),
        (CursorCorner::BottomLeft, false, true),
        (CursorCorner::BottomRight, true, true),
    ] {
        let config = Config {
            anchor_source: AnchorSource::Cursor,
            cursor_anchor_corner: corner,
            show_modifiers: false,
            key_orientation: KeyOrientation::Vertical,
            max_keys: 4,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.set_surface((800.0, 600.0));
        state.set_cursor(Some(cursor));
        for code in ["KEY_A", "Shift_L", "KEY_B", "ControlLeft"] {
            state.feed(from_code(code));
        }
        let mut rt = Runtime::new(state, view, (800.0, 600.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let rect = rt.presented("keys").unwrap().0;
        let (left, top) = (rect[0], rect[1]);
        let (right, bottom) = (left + rect[2], top + rect[3]);
        let x = if anchor_right { right } else { left };
        let y = if anchor_bottom { bottom } else { top };
        assert!(
            (x - expected_x).abs() <= 2.0,
            "{corner:?}: right/left edge {x} != cursor {expected_x}; rect {rect:?}"
        );
        assert!(
            (y - expected_y).abs() <= 2.0,
            "{corner:?}: bottom/top edge {y} != cursor {expected_y}; rect {rect:?}"
        );
    }
}

#[test]
fn cursor_without_ipc_falls_back_to_screen_center() {
    let config = Config {
        anchor_source: AnchorSource::Cursor,
        cursor_anchor_corner: CursorCorner::TopLeft,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((800.0, 600.0));
    assert_eq!(cluster_origin(&state).0, 400.0);
    assert_eq!(cluster_origin(&state).1, 300.0);
}

#[test]
fn float_position_depends_on_spawn_time() {
    let state = float_state(FloatDirection::Up, Anchor::BottomCenter, 1.0);
    let (_, y_older) = float_position(&state, 0.0, 100.0);
    let (_, y_newer) = float_position(&state, 0.5, 100.0);
    assert!(
        y_older < y_newer,
        "an older key must drift further up than a newer one"
    );
}

#[test]
fn free_float_renders_one_bubble_per_combo_with_no_separators() {
    let config = Config {
        motion: Motion::FreeFloat,
        separate_by_max_keys: true,
        separation_size: 2,
        anchor: Anchor::BottomCenter,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((1200.0, 900.0));
    state.set_elapsed(0.0);
    for code in ["KEY_A", "KEY_B", "KEY_C", "KEY_D"] {
        state.feed(from_code(code));
    }
    let first_width = hyprstroke::view::label_width(&state.config, "A B");
    let second_width = hyprstroke::view::label_width(&state.config, "C D");
    let keys = bubble_keys(&state);
    let mut rt = Runtime::new(state, view, (800.0, 600.0), Env::new(true, 2.0));
    rt.frame(0.0);

    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("A B"));
    assert_eq!(rendered_label(&rt, &keys[1]).as_deref(), Some("C D"));
    assert_eq!(keys.len(), 2);
    assert!(
        rt.find("sep-1").is_none(),
        "separators must not render in free-float"
    );

    let first = rt.presented(&keys[0]).unwrap().0;
    let second = rt.presented(&keys[1]).unwrap().0;
    assert!(
        (first[2] - first_width).abs() <= 1.0 && (second[2] - second_width).abs() <= 1.0,
        "free-float widths must follow their labels: {first:?} vs {second:?}"
    );
}

#[test]
fn free_float_space_combo_keeps_its_visible_marker() {
    let config = Config {
        motion: Motion::FreeFloat,
        separate_by_space: true,
        anchor: Anchor::BottomCenter,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((800.0, 600.0));
    state.set_elapsed(0.0);
    for code in ["KEY_H", "KEY_I", "Space"] {
        state.feed(from_code(code));
    }
    let keys = bubble_keys(&state);
    let mut rt = Runtime::new(state, view, (800.0, 600.0), Env::new(true, 2.0));
    rt.frame(0.0);

    assert_eq!(rendered_label(&rt, &keys[0]).as_deref(), Some("H I␣"));
    assert_eq!(keys.len(), 1);
    assert!(rt.find("sep-0").is_none());
}

#[test]
fn newest_bubble_is_brightest_by_length() {
    let cfg = Config {
        opacity_mode: OpacityMode::ByLength,
        ..Default::default()
    };
    let oldest = bubble_alpha(&cfg, 3, 0, 0.0);
    let middle = bubble_alpha(&cfg, 3, 1, 0.0);
    let newest = bubble_alpha(&cfg, 3, 2, 0.0);
    assert!(
        oldest < middle && middle < newest,
        "newest must be brightest: {oldest}, {middle}, {newest}"
    );
}

#[test]
fn bubble_width_tracks_its_own_label() {
    let (narrow, narrow_keys) = render(state_with(&["KEY_A"]));
    let (wide, wide_keys) = render(state_with(&["ScrollLock"]));
    let a = narrow.presented(&narrow_keys[0]).unwrap().0[2];
    let scroll_lock = wide.presented(&wide_keys[0]).unwrap().0[2];
    assert!(
        a < scroll_lock - 1.0,
        "A ({a}) must be narrower than ScrollLock ({scroll_lock})"
    );
}

#[test]
fn min_bubble_width_widens_a_short_bubble() {
    let config = Config {
        min_bubble_width: Some(200.0),
        ..Default::default()
    };
    let mut state = State::new(config);
    state.feed(from_code("KEY_A"));
    let (rt, keys) = render(state);
    let width = rt.presented(&keys[0]).unwrap().0[2];
    assert!(width >= 200.0, "short bubble was not clamped: {width}");
}

#[test]
fn no_min_bubble_width_keeps_the_font_size_floor() {
    let config = Config::default();
    assert_eq!(config.min_bubble_width, None);
    let mut state = State::new(config.clone());
    state.feed(from_code("KEY_A"));
    let (rt, keys) = render(state);
    let width = rt.presented(&keys[0]).unwrap().0[2];
    assert_eq!(width, config.font_size * 2.2);
}

#[test]
fn a_bubble_width_does_not_depend_on_its_neighbours() {
    let (alone, alone_keys) = render(state_with(&["KEY_A"]));
    let a_alone = alone.presented(&alone_keys[0]).unwrap().0[2];
    let (two, two_keys) = render(state_with(&["KEY_A", "KEY_B"]));
    let a_with_neighbour = two.presented(&two_keys[0]).unwrap().0[2];
    assert!(
        (a_alone - a_with_neighbour).abs() <= 1.0,
        "the first bubble changed width when a neighbour was added: {a_alone} -> {a_with_neighbour}"
    );
}

fn combo_bubble_width(codes: &[&str]) -> f32 {
    let config = Config {
        separate_by_max_keys: true,
        separation_size: 8,
        separator: "".to_owned(),
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in codes {
        state.feed(from_code(code));
    }
    let (rt, keys) = render(state);
    rt.presented(&keys[0]).unwrap().0[2]
}

#[test]
fn separated_bubble_width_scales_with_its_contents() {
    let one = combo_bubble_width(&["KEY_A"]);
    let two = combo_bubble_width(&["KEY_A", "KEY_B"]);
    let four = combo_bubble_width(&["KEY_A", "KEY_B", "KEY_C", "KEY_D"]);
    assert!(
        one < two && two < four,
        "separated width did not grow: {one}, {two}, {four}"
    );
}

#[test]
fn default_float_velocity_is_280() {
    assert_eq!(Config::default().free_float_velocity, 280.0);
}

#[test]
fn new_settings_controls_replace_the_removed_ones() {
    use hyprstroke::settings::Settings;
    use hyprstroke::settings::{self};

    for (pane, present, absent) in [
        (settings::Pane::Appearance, "text-align", "bubble-width"),
        (
            settings::Pane::Behavior,
            "combo-order",
            "max-description-chars",
        ),
    ] {
        let mut s = Settings::from_config(Config::default());
        s.pane = pane;
        let mut rt = Runtime::new(
            s,
            settings::view,
            settings::SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        assert!(rt.find(present).is_some(), "{pane:?} is missing {present}");
        assert!(rt.find(absent).is_none(), "{pane:?} still has {absent}");
    }
}

#[test]
fn a_surviving_bubble_keeps_its_key_when_the_oldest_is_dropped() {
    let config = Config {
        max_keys: 3,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((800.0, 600.0));
    for code in ["KEY_A", "KEY_B", "KEY_C"] {
        state.feed(from_code(code));
    }
    let (before, before_keys) = render(state.clone());
    let before_labels: Vec<_> = before_keys
        .iter()
        .map(|key| rendered_label(&before, key))
        .collect();

    state.feed(from_code("KEY_D"));
    assert_eq!(state.labels(), "BCD");
    let (after, after_keys) = render(state);

    let mut survivors = 0;
    for key in &after_keys {
        if let Some(position) = before_keys.iter().position(|candidate| candidate == key) {
            assert_eq!(
                rendered_label(&after, key),
                before_labels[position],
                "{key} inherited a different bubble's content"
            );
            survivors += 1;
        }
    }
    assert_eq!(survivors, 2, "two keys should survive the drain");
}

fn count_separated_float_state() -> State {
    let config = Config {
        separate_by_max_keys: true,
        separation_size: 3,
        motion: Motion::FreeFloat,
        anchor: Anchor::BottomLeft,
        free_float_velocity: 0.0,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((1600.0, 900.0));
    for (code, at) in [
        ("KEY_A", 0.0),
        ("KEY_B", 0.3),
        ("KEY_C", 0.6),
        ("KEY_D", 1.5),
        ("KEY_E", 1.8),
        ("KEY_F", 2.1),
    ] {
        state.set_elapsed(at);
        state.feed(from_code(code));
    }
    state
}

#[test]
fn count_separation_keeps_untouched_bubble_key_label_and_rect_after_expiry() {
    let mut state = count_separated_float_state();
    state.set_elapsed(2.1);
    let before_keys = bubble_keys(&state);
    let (before, _) = render(state.clone());
    let second = before_keys[1].clone();
    let second_label = rendered_label(&before, &second);
    let second_rect = before.presented(&second).unwrap().0;
    assert_eq!(second_label.as_deref(), Some("D E F"));

    assert!(
        state.expire(1.81),
        "the oldest combo's last key aged past the lifetime"
    );
    state.set_elapsed(2.1);
    let after_keys = bubble_keys(&state);
    let (after, _) = render(state);

    assert_eq!(after_keys, vec![second.clone()]);
    assert_eq!(rendered_label(&after, &second), second_label);
    let after_rect = after.presented(&second).unwrap().0;
    assert!(
        (after_rect[0] - second_rect[0]).abs() < 1.0
            && (after_rect[1] - second_rect[1]).abs() < 1.0,
        "untouched combo moved: {second_rect:?} -> {after_rect:?}"
    );
    assert_eq!(after_rect[2], second_rect[2]);
    assert_eq!(after_rect[3], second_rect[3]);
}

#[test]
fn free_float_surviving_combo_rect_survives_another_combo_expiry() {
    let mut state = count_separated_float_state();
    state.set_elapsed(2.1);
    let second = bubble_keys(&state)[1].clone();
    let (before, _) = render(state.clone());
    let before_rect = before.presented(&second).unwrap().0;

    assert!(
        state.expire(1.81),
        "the oldest combo's last key aged past the lifetime"
    );
    state.set_elapsed(2.1);
    let (after, _) = render(state);
    let after_rect = after.presented(&second).unwrap().0;

    assert!(
        (after_rect[1] - before_rect[1]).abs() < 1.0,
        "another combo expiring moved the survivor: {before_rect:?} -> {after_rect:?}"
    );
    assert_eq!(after_rect[0], before_rect[0]);
}

#[test]
fn feed_keeps_only_screen_capacity_bubbles() {
    let config = Config {
        max_keys: 8,
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((1536.0, 900.0));
    for code in [
        "KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E", "KEY_F", "KEY_G", "KEY_H",
    ] {
        state.feed(from_code(code));
    }
    assert_eq!(state.separations_len(), 6);
    assert_eq!(state.labels(), "CDEFGH");

    let keys = bubble_keys(&state);
    let surface = sizing::overlay_size_for(&state, &state.config);
    let mut rt = Runtime::new(state, view, surface, Env::new(true, 2.0));
    rt.frame(0.0);
    assert_inside(rt.presented("keys").unwrap().0, surface, "keys");
    for key in &keys {
        assert_inside(rt.presented(key).unwrap().0, surface, key);
    }
}

#[test]
fn full_screen_overlay_viewport_covers_long_combo() {
    let config = Config {
        motion: Motion::FreeFloat,
        anchor_source: AnchorSource::Cursor,
        key_orientation: KeyOrientation::Vertical,
        text_align: TextAlign::Right,
        separate_by_max_keys: true,
        separation_size: 30,
        max_keys: 30,
        separator: "".to_owned(),
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((1920.0, 1080.0));
    for _ in 0..25 {
        state.feed(from_code("KEY_A"));
    }

    let cfg = &state.config;
    let label_w = label_width(cfg, &combo_label(&state, 0));
    let viewport = sizing::overlay_size_for(&state, cfg);
    assert!(
        viewport.0 >= label_w,
        "full-screen viewport {viewport:?} is narrower than the {label_w}pt combo"
    );
}

#[test]
fn overlay_width_tracks_longest_label_non_fullscreen() {
    let config = Config {
        key_orientation: KeyOrientation::Vertical,
        separate_by_max_keys: true,
        separation_size: 30,
        max_keys: 30,
        separator: "".to_owned(),
        ..Default::default()
    };
    let mut state = State::new(config);
    state.set_surface((1920.0, 1080.0));
    for _ in 0..25 {
        state.feed(from_code("KEY_A"));
    }

    let cfg = &state.config;
    let widest = shown_separations(&state)
        .into_iter()
        .map(|separation| label_width(cfg, &combo_label(&state, separation)))
        .fold(0.0_f32, f32::max);
    let required = widest + cfg.padding * 2.0;
    let viewport = sizing::overlay_size_for(&state, cfg);
    assert!(
        viewport.0 >= required,
        "non-full-screen overlay {viewport:?} is narrower than {required}pt (widest {widest})"
    );
}

#[test]
fn growing_combo_bubble_width_lands_on_the_same_frame() {
    // The background must not spring behind a text label that grew in place.
    // Without El::instant_changes() on the bubble, the width animates over ~30
    // frames while the text shows the full label immediately.
    let config = Config {
        text_align: TextAlign::Right,
        separate_by_max_keys: true,
        separation_size: 40,
        max_keys: 40,
        separator: " ".to_owned(),
        ..Default::default()
    };
    let mut state = State::new(config);
    for code in ["ControlLeft", "ShiftLeft"] {
        state.feed(from_code(code));
    }
    let mut rt = Runtime::new(state, view, (1920.0, 1080.0), Env::new(true, 1.0));
    rt.frame(0.0);
    for _ in 0..240 {
        rt.frame(1.0 / 120.0);
    }

    for code in ["ControlLeft", "ShiftLeft", "PrintScreen"] {
        rt.update(|s, _| s.feed(from_code(code)));
    }
    rt.frame(1.0 / 120.0);

    let width_now = |rt: &Runtime<State>| {
        rt.elements()
            .iter()
            .find(|e| e.key.as_deref() == Some("combo-0"))
            .map(|e| e.rect[2])
            .expect("combo bubble")
    };
    let first = width_now(&rt);
    let text = rt
        .elements()
        .iter()
        .find_map(|e| e.text.clone())
        .expect("bubble text");
    assert_eq!(text, "Ctrl Shift Ctrl Shift PrintScreen");

    for _ in 0..240 {
        rt.frame(1.0 / 120.0);
    }
    let settled = width_now(&rt);
    assert!(
        (first - settled).abs() < 0.5,
        "background width {first} on the change frame differs from settled {settled}: it springs behind the text"
    );
}

#[test]
fn combo_order_has_one_home_as_a_choice_dialog() {
    use hyprstroke::settings::SETTINGS_SIZE;
    use hyprstroke::settings::Settings;
    use hyprstroke::settings::{self};

    let mut s = Settings::from_config(Config::default());
    s.pane = settings::Pane::Behavior;
    let mut rt = Runtime::new(s, settings::view, SETTINGS_SIZE, Env::new(true, 2.0));
    rt.frame(0.0);

    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .all(|e| { e.role != "radiogroup" || e.label.as_deref() != Some("Combo order") }),
        "Combo order must not render as an inline SegmentedControl"
    );
    assert!(
        elements.iter().all(|e| {
            e.key.as_deref() != Some("combo-order-right")
                && e.key.as_deref() != Some("combo-order-left")
        }),
        "the Combo order options belong in a dropdown, not inline"
    );
    let control = elements
        .iter()
        .find(|e| e.role == "combobox" && e.label.as_deref() == Some("Combo order"))
        .expect("Combo order dropdown missing");
    assert_eq!(control.role, "combobox", "Combo order must be a dropdown");
}

#[test]
fn boolean_settings_are_inline_switches() {
    use hyprstroke::settings::SETTINGS_SIZE;
    use hyprstroke::settings::Settings;
    use hyprstroke::settings::{self};

    let mut s = Settings::from_config(Config::default());
    s.pane = settings::Pane::Behavior;
    s.config.combine_chords = true;
    let mut rt = Runtime::new(s, settings::view, SETTINGS_SIZE, Env::new(true, 2.0));
    rt.frame(0.0);

    for key in [
        "show-modifiers",
        "color-modifiers",
        "descriptive-key-names",
        "translate-shifted-keys",
        "lowercase-unshifted-letters",
        "combine-chords",
        "deduplicate-repeated-bubbles",
    ] {
        let switch_key = format!("{key}-switch");
        let switch = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(switch_key.as_str()))
            .unwrap_or_else(|| panic!("{key} is not an inline Switch row"));
        assert_eq!(switch.role, "switch", "{key} is not a Switch");
        assert!(switch.focusable, "{key} switch must be enabled");
    }
}

#[test]
fn numeric_dialog_shows_a_live_preview() {
    use hyprstroke::settings::DialogKind;
    use hyprstroke::settings::MIN_SETTINGS_SIZE;
    use hyprstroke::settings::Settings;
    use hyprstroke::settings::{self};

    fn caption(rt: &Runtime<Settings>) -> String {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("preview-caption"))
            .and_then(|e| e.text)
            .unwrap_or_default()
    }

    let mut s = Settings::from_config(Config::default());
    s.dialog = Some(DialogKind::Numeric("radius"));
    let mut rt = Runtime::new(s, settings::view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
    rt.frame(0.0);

    assert!(
        rt.find("numeric-preview").is_some(),
        "preview stage missing"
    );
    assert!(
        rt.find("preview-art").is_some(),
        "preview illustration missing"
    );
    assert!(rt.find("numeric-reset").is_some(), "reset button missing");
    assert_eq!(
        caption(&rt),
        "Corner radius 8 px",
        "the preview must reflect the current value"
    );
}

#[test]
fn moved_settings_have_exactly_one_search_result_each() {
    use hyprstroke::settings::SETTINGS_SIZE;
    use hyprstroke::settings::Settings;
    use hyprstroke::settings::{self};
    use rune::Key;
    use rune::KeyEvent;
    use rune::Mods;

    fn result_count(query: &str) -> usize {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            settings::view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let (x, y) = rt.find("settings-search").expect("search field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        for ch in query.chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }
        rt.elements()
            .iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("search-result-"))
            })
            .count()
    }

    for query in [
        "Separate by Space",
        "Combo order",
        "Separator",
        "Corner radius",
        "Drift velocity",
        "Translate shifted keys",
        "Lowercase unshifted letters",
    ] {
        assert_eq!(result_count(query), 1, "{query} must have one search home");
    }
}
