use std::sync::Once;

use rune::Align;
use rune::Cx;
use rune::El;
use rune::ScreenEdge;
use rune::col;
use rune::color;
use rune::el;
use rune::row;
use rune::text;
use rune::text::TextSystem;
use rune::text::advance;
use rune::tok::TextStyle;

use crate::config::Anchor;
use crate::config::AnchorSource;
use crate::config::ComboOrder;
use crate::config::Config;
use crate::config::CursorCorner;
use crate::config::FloatDirection;
use crate::config::FontFamily;
use crate::config::KeyOrientation;
use crate::config::Motion;
use crate::config::OpacityMode;
use crate::config::TextAlign;
use crate::key::KeyKind;
use crate::key::is_enter_label;
use crate::key::is_space_label;
use crate::state::State;

/// Maps the config's anchor onto Rune's edge placement with fixed margins:
/// 0 on top, 48 on the bottom, and no horizontal inset.
pub fn geometry(cfg: &Config) -> (ScreenEdge, f32, Align, f32) {
    let edge = match cfg.anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => ScreenEdge::Top,
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => ScreenEdge::Bottom,
    };
    let align = match cfg.anchor {
        Anchor::TopLeft | Anchor::BottomLeft => Align::Start,
        Anchor::TopRight | Anchor::BottomRight => Align::End,
        Anchor::TopCenter | Anchor::BottomCenter => Align::Center,
    };
    let margin = match edge {
        ScreenEdge::Top => 0.0,
        ScreenEdge::Bottom => 48.0,
    };
    let inset = 0.0;
    (edge, margin, align, inset)
}

/// The layer surface rectangle this config produces on a `screen` of the given
/// size, mirroring Rune's `overlay/placement.rs`. Used to check placement stays
/// on screen without a compositor.
pub fn surface_rect(cfg: &Config, screen: (f32, f32), size: (f32, f32)) -> [f32; 4] {
    let (edge, margin, align, inset) = geometry(cfg);
    let x = match align {
        Align::Start => inset,
        Align::Center => (screen.0 - size.0) / 2.0,
        Align::End => screen.0 - size.0 - inset,
    };
    let y = match edge {
        ScreenEdge::Top => margin,
        ScreenEdge::Bottom => screen.1 - size.1 - margin,
    };
    [x, y, size.0, size.1]
}

/// Alpha for bubble `i` of `n` shown keys at `age` seconds.
/// `opacity_falloff` is an exponent on both normalised fade factors; at its
/// default of 1.0 the factors are the linear ones.
fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

pub fn bubble_alpha(cfg: &Config, n: usize, i: usize, age: f64) -> f32 {
    let defaults = Config::default();
    let base = finite_or(cfg.opacity, defaults.opacity).clamp(0.0, 1.0);
    if cfg.opacity_mode == OpacityMode::Static {
        return base;
    }
    let min = finite_or(cfg.opacity_min, defaults.opacity_min).clamp(0.0, base);
    let span = base - min;
    let falloff = finite_or(cfg.opacity_falloff, defaults.opacity_falloff).max(0.0);
    let age = if age.is_nan() { 0.0 } else { age };
    let length = if n <= 1 {
        1.0
    } else {
        (i as f32 / (n - 1) as f32).clamp(0.0, 1.0)
    };
    let life = cfg.opacity_fade_ms.unwrap_or(cfg.key_lifetime_ms) as f64 / 1000.0;
    let time = if life <= 0.0 {
        0.0
    } else {
        (1.0 - (age / life).clamp(0.0, 1.0)) as f32
    };
    match cfg.opacity_mode {
        OpacityMode::Static => base,
        OpacityMode::ByLength => min + span * length.powf(falloff),
        OpacityMode::ByTime => min + span * time.powf(falloff),
        OpacityMode::Both => min + span * (length * time).powf(falloff),
    }
}

/// Width of one bubble from its own label only. Fonts are seeded once so
/// `advance` measures with the families the overlay is drawn with.
pub fn label_width(cfg: &Config, label: &str) -> f32 {
    static FONTS: Once = Once::new();
    FONTS.call_once(|| {
        TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
    });
    let mut style = TextStyle::new(cfg.font_size, cfg.font_weight);
    if cfg.font_family == FontFamily::Mono {
        style = style.mono();
    }
    (advance(label, style) + cfg.padding * 2.0)
        .max(cfg.min_bubble_width.unwrap_or(cfg.font_size * 2.2))
}

/// Rune text alignment for a configured bubble alignment.
pub fn label_align(align: TextAlign) -> Align {
    match align {
        TextAlign::Left => Align::Start,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::End,
    }
}

/// Joins member labels with `separator`, adding a space at a boundary that
/// touches a multi-character label when the separator is empty.
fn join_labels(labels: &[String], separator: &str) -> String {
    let mut joined = String::new();
    for (index, label) in labels.iter().enumerate() {
        if index > 0 {
            let previous = &labels[index - 1];
            let multi = previous.chars().count() > 1 || label.chars().count() > 1;
            if separator.is_empty() && multi {
                joined.push(' ');
            } else {
                joined.push_str(separator);
            }
        }
        joined.push_str(label);
    }
    joined
}

/// Single label for one combo. A Space-closed combo drops its Space member and
/// ends in `␣`; an Enter-closed combo drops its Enter member and ends in `↵`.
/// Max-N and time closures add no trailing character. `Left` reverses the
/// member order but leaves the marker last. `space_hide_marker` /
/// `enter_hide_marker` drop only the marker; the closing key stays hidden.
///
/// Members join with the configured separator. When the separator is empty, a
/// boundary touching a multi-character label (a modifier such as `Ctrl`) gets a
/// single space so the compound reads `Ctrl C`, while single-character keys stay
/// tight (`abc`). A non-empty separator is used verbatim, so `Ctrl·C` never gains
/// a stray space.
pub fn combo_label(s: &State, separation: usize) -> String {
    let separator = s.config.separator.clone();
    let closed_by_space = s.separation_closed_by_space(separation);
    let closed_by_enter = s.separation_closed_by_enter(separation);
    let shown = shown_indices(s);
    let mut labels: Vec<String> = s
        .separation_members(separation)
        .into_iter()
        .filter(|&i| shown.contains(&i))
        .filter(|&i| {
            let label = &s.keys[i].key.label;
            !(closed_by_space && is_space_label(label))
                && !(closed_by_enter && is_enter_label(label))
        })
        .map(|i| s.keys[i].key.label.clone())
        .collect();
    if s.config.combo_order == ComboOrder::Left {
        labels.reverse();
    }
    let joined = join_labels(&labels, &separator);
    if closed_by_space && !s.config.space_hide_marker {
        format!("{joined}␣")
    } else if closed_by_enter && !s.config.enter_hide_marker {
        format!("{joined}↵")
    } else {
        joined
    }
}

/// Indices of keys the renderer draws. Sizing and rendering share this list so
/// hidden modifiers cannot inflate the cursor cluster box.
pub fn shown_indices(s: &State) -> Vec<usize> {
    s.keys
        .iter()
        .enumerate()
        .filter(|(_, shown)| s.config.show_modifiers || shown.key.kind != KeyKind::Modifier)
        .map(|(index, _)| index)
        .collect()
}

/// Stable node key for one bubble. Keystrokes use the key's monotonic id;
/// combos use the separation's monotonic id, so a survivor never inherits the node
/// identity or position of a bubble that was removed.
pub fn bubble_key(s: &State, separation: usize) -> String {
    if s.config.any_separation() {
        format!("combo-{}", s.combo_id_for_separation(separation))
    } else {
        let index = s
            .separation_members(separation)
            .into_iter()
            .next()
            .unwrap_or(0);
        format!("key-{}", s.keys[index].id)
    }
}

/// Separations that contain at least one rendered key.
pub fn shown_separations(s: &State) -> Vec<usize> {
    let shown = shown_indices(s);
    (0..s.separations_len())
        .filter(|separation| shown.iter().any(|&i| s.separation_of(i) == *separation))
        .collect()
}

/// Bounding size of the rendered key cluster inside the full-screen surface.
/// It matches the cursor-mode row/column exactly, with no root padding.
pub fn cluster_size(s: &State) -> (f32, f32) {
    let cfg = &s.config;
    let key_h = (cfg.font_size * 2.2).max(cfg.padding * 2.0);
    let widths: Vec<f32> = shown_separations(s)
        .into_iter()
        .map(|separation| label_width(cfg, &combo_label(s, separation)))
        .collect();
    let n = widths.len().max(1);
    let gaps = (n - 1) as f32 * cfg.gap();
    let total: f32 = widths.iter().sum();
    if cfg.key_orientation == KeyOrientation::Vertical {
        (
            widths.iter().copied().fold(0.0, f32::max),
            n as f32 * key_h + gaps,
        )
    } else {
        (total + gaps, key_h)
    }
}

/// Top-left of the cluster inside a full-screen surface for the cursor preset.
pub fn cluster_origin(s: &State) -> (f32, f32) {
    let (cx, cy) = s.cursor.unwrap_or((s.surface.0 / 2.0, s.surface.1 / 2.0));
    let (w, h) = cluster_size(s);
    match s.config.cursor_anchor_corner {
        CursorCorner::TopLeft => (cx, cy),
        CursorCorner::TopRight => (cx - w, cy),
        CursorCorner::BottomLeft => (cx, cy - h),
        CursorCorner::BottomRight => (cx - w, cy - h),
    }
}

/// Absolute position of a drifting bubble at its spawn timestamp plus travel.
/// Position depends only on the spawn time and velocity; paint order handles overlap.
pub fn float_position(s: &State, at: f64, width: f32) -> (f32, f32) {
    let cfg = &s.config;
    let key_h = (cfg.font_size * 2.2).max(cfg.padding * 2.0);
    let (edge, _, align, _) = geometry(cfg);
    let x = match align {
        Align::Start => cfg.padding,
        Align::Center => (s.surface.0 - width) / 2.0,
        Align::End => s.surface.0 - width - cfg.padding,
    };
    let y = match edge {
        ScreenEdge::Top => cfg.padding,
        ScreenEdge::Bottom => s.surface.1 - key_h - cfg.padding,
    };
    let travel = cfg.free_float_velocity * (s.elapsed() - at).max(0.0) as f32;
    let (dx, dy) = match cfg.effective_float_direction() {
        FloatDirection::Up => (0.0, -travel),
        FloatDirection::Down => (0.0, travel),
        FloatDirection::Left => (-travel, 0.0),
        FloatDirection::Right => (travel, 0.0),
    };
    (x + dx, y + dy)
}

pub fn bubble_el(
    cfg: &Config,
    label: &str,
    kind: KeyKind,
    key: String,
    alpha: f32,
    caret_key: Option<String>,
) -> El {
    let theme = rune_theme_opencode::theme(true);
    let token = |name: &str| theme.color(name);
    let foreground =
        color::hex(&cfg.colors.foreground).unwrap_or_else(|| token("v2-text-text-base"));
    let mut font = TextStyle::new(cfg.font_size, cfg.font_weight);
    if cfg.font_family == FontFamily::Mono {
        font = font.mono();
    }
    let align = label_align(cfg.text_align);

    let (fill, ink) = match kind {
        KeyKind::Modifier if cfg.color_modifiers => (
            color::hex(&cfg.colors.modifier_background)
                .unwrap_or_else(|| token("v2-background-bg-layer-03")),
            color::hex(&cfg.colors.modifier_foreground)
                .unwrap_or_else(|| token("v2-text-text-accent")),
        ),
        _ => (
            color::hex(&cfg.colors.key_background)
                .unwrap_or_else(|| token("v2-background-bg-layer-02")),
            color::hex(&cfg.colors.key_foreground).unwrap_or(foreground),
        ),
    };

    let width = label_width(cfg, label);
    let height = cfg.font_size * 2.2;
    let inner_h = (height - cfg.padding * 2.0).max(0.0);
    let mut node = el()
        .key(key)
        .label(label.to_owned())
        .instant_changes()
        .w(width)
        .h(height)
        .padding(cfg.padding)
        .radius(cfg.radius)
        .fill(fill.alpha(alpha))
        .center_y()
        .child(
            text(label.to_owned())
                .font(font)
                .color(ink.alpha(alpha))
                .w_full()
                .align(align),
        );
    if let Some(caret_key) = caret_key {
        let caret_w = 2.0_f32.min(width);
        let caret_h = inner_h.min(cfg.font_size.max(1.0)).max(1.0);
        let x = if cfg.combo_order == ComboOrder::Left {
            cfg.padding
        } else {
            (width - cfg.padding - caret_w).max(cfg.padding)
        };
        let y = cfg.padding + (inner_h - caret_h).max(0.0) / 2.0;
        node = node.child(
            el().key(caret_key)
                .size(caret_w, caret_h)
                .absolute(x, y)
                .radius(1.0)
                .fill(ink.alpha(alpha * 0.55))
                .a11y_hidden(),
        );
    }
    node
}

pub fn view(s: &State, _: &mut Cx<State>) -> El {
    view_el(s)
}

pub fn view_el(s: &State) -> El {
    let cfg = &s.config;
    let now = s.elapsed();

    let shown: Vec<_> = shown_indices(s)
        .into_iter()
        .map(|index| (index, &s.keys[index]))
        .collect();
    let separations = shown_separations(s);
    let n = separations.len();
    let mut children: Vec<(El, f64)> = Vec::new();

    for (position, &separation) in separations.iter().enumerate() {
        let members: Vec<_> = shown
            .iter()
            .filter(|(original, _)| s.separation_of(*original) == separation)
            .collect();
        let Some((_, first)) = members.first() else {
            continue;
        };
        let at = first.combo_at;
        let age = (now - at).max(0.0);
        let key = bubble_key(s, separation);
        let caret_key = (members.len() > 1).then(|| format!("{key}-caret"));
        children.push((
            bubble_el(
                cfg,
                &combo_label(s, separation),
                if cfg.color_modifiers {
                    first.key.kind
                } else {
                    KeyKind::Character
                },
                key,
                bubble_alpha(cfg, n, position, age),
                caret_key,
            ),
            at,
        ));
    }

    if cfg.motion == Motion::FreeFloat {
        let positioned: Vec<El> = children
            .into_iter()
            .enumerate()
            .map(|(i, (node, at))| {
                let width = label_width(cfg, &combo_label(s, separations[i]));
                let (x, y) = float_position(s, at, width);
                node.absolute(x, y).paint_order(i as i16)
            })
            .collect();
        return col().key("keys").w_full().h_full().children(positioned);
    }

    let container = if cfg.key_orientation == KeyOrientation::Vertical {
        col()
    } else {
        row()
    };
    let content = container
        .key("keys")
        .gap(cfg.gap())
        .children(children.into_iter().map(|(node, _)| node));

    if cfg.anchor_source == AnchorSource::Cursor {
        let (x, y) = cluster_origin(s);
        return col()
            .key("cursor-root")
            .w_full()
            .h_full()
            .child(content.absolute(x, y));
    }

    let root = match cfg.anchor {
        Anchor::TopLeft | Anchor::BottomLeft => col().items_start(),
        Anchor::TopRight | Anchor::BottomRight => col().items_end(),
        Anchor::TopCenter | Anchor::BottomCenter => col().items_center(),
    };
    let root = match cfg.anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => root.justify_start(),
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => root.justify_end(),
    };
    root.w_full().h_full().padding(cfg.padding).child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geom(anchor: Anchor) -> (ScreenEdge, f32, Align, f32) {
        let cfg = Config {
            anchor,
            ..Default::default()
        };
        geometry(&cfg)
    }

    #[test]
    fn top_anchors_use_zero_margin_and_inset() {
        for anchor in [Anchor::TopLeft, Anchor::TopCenter, Anchor::TopRight] {
            let (edge, margin, _, inset) = geom(anchor);
            assert_eq!(edge, ScreenEdge::Top, "{anchor:?}");
            assert_eq!(margin, 0.0, "{anchor:?}");
            assert_eq!(inset, 0.0, "{anchor:?}");
        }
    }

    #[test]
    fn bottom_anchors_use_a_48_point_margin_and_no_inset() {
        for anchor in [
            Anchor::BottomLeft,
            Anchor::BottomCenter,
            Anchor::BottomRight,
        ] {
            let (edge, margin, _, inset) = geom(anchor);
            assert_eq!(edge, ScreenEdge::Bottom, "{anchor:?}");
            assert_eq!(margin, 48.0, "{anchor:?}");
            assert_eq!(inset, 0.0, "{anchor:?}");
        }
    }

    #[test]
    fn anchor_maps_to_alignment() {
        assert_eq!(geom(Anchor::TopLeft).2, Align::Start);
        assert_eq!(geom(Anchor::BottomRight).2, Align::End);
        assert_eq!(geom(Anchor::BottomCenter).2, Align::Center);
    }

    #[test]
    fn surface_rect_stays_on_screen() {
        let screen = (1920.0, 1200.0);
        let surface = (320.0, 64.0);
        for anchor in [
            Anchor::TopLeft,
            Anchor::TopCenter,
            Anchor::TopRight,
            Anchor::BottomLeft,
            Anchor::BottomCenter,
            Anchor::BottomRight,
        ] {
            let cfg = Config {
                anchor,
                ..Default::default()
            };
            let r = surface_rect(&cfg, screen, surface);
            assert!(r[0] >= 0.0 && r[1] >= 0.0, "{anchor:?} -> {r:?}");
            assert!(
                r[0] + r[2] <= screen.0 && r[1] + r[3] <= screen.1,
                "{anchor:?} -> {r:?}"
            );
        }
    }

    fn alpha_config(opacity: OpacityMode) -> Config {
        Config {
            opacity: 1.0,
            opacity_min: 0.25,
            opacity_falloff: 1.0,
            opacity_mode: opacity,
            key_lifetime_ms: 1000,
            opacity_fade_ms: None,
            ..Default::default()
        }
    }

    #[test]
    fn static_opacity_is_constant() {
        let cfg = alpha_config(OpacityMode::Static);
        let first = bubble_alpha(&cfg, 8, 0, 0.0);
        let last = bubble_alpha(&cfg, 8, 7, 50.0);
        assert_eq!(first, 1.0);
        assert_eq!(
            last, first,
            "static opacity must not depend on index or age"
        );
    }

    #[test]
    fn by_length_monotonic() {
        let cfg = alpha_config(OpacityMode::ByLength);
        let first = bubble_alpha(&cfg, 8, 0, 0.0);
        let middle = bubble_alpha(&cfg, 8, 3, 0.0);
        let last = bubble_alpha(&cfg, 8, 7, 0.0);
        assert_eq!(first, 0.25);
        assert_eq!(last, 1.0);
        assert!(
            first < middle && middle < last,
            "newest must be brightest: {first}, {middle}, {last}"
        );
    }

    #[test]
    fn by_time_clamps() {
        let cfg = alpha_config(OpacityMode::ByTime);
        assert_eq!(
            bubble_alpha(&cfg, 8, 0, -5.0),
            1.0,
            "negative age clamps to base"
        );
        assert_eq!(bubble_alpha(&cfg, 8, 0, 0.0), 1.0);
        assert_eq!(bubble_alpha(&cfg, 8, 0, 0.5), 0.625);
        assert_eq!(
            bubble_alpha(&cfg, 8, 0, 5.0),
            0.25,
            "age past life clamps to min"
        );
    }

    #[test]
    fn both_is_bounded() {
        let cfg = alpha_config(OpacityMode::Both);
        for i in 0..8 {
            for age in [0.0, 0.25, 0.5, 1.0, 5.0] {
                let a = bubble_alpha(&cfg, 8, i, age);
                assert!(
                    (0.25..=1.0).contains(&a),
                    "alpha {a} out of range at i={i}, age={age}"
                );
            }
        }
        assert_eq!(bubble_alpha(&cfg, 8, 0, 0.0), 0.25);
        assert_eq!(bubble_alpha(&cfg, 8, 7, 0.0), 1.0);
    }

    #[test]
    fn text_align_maps_to_rune_align() {
        assert_eq!(label_align(TextAlign::Left), Align::Start);
        assert_eq!(label_align(TextAlign::Center), Align::Center);
        assert_eq!(label_align(TextAlign::Right), Align::End);
    }

    #[test]
    fn label_width_uses_only_the_label() {
        let cfg = Config::default();
        let a = label_width(&cfg, "A");
        let scroll_lock = label_width(&cfg, "ScrollLock");
        assert!(
            a < scroll_lock,
            "A ({a}) should be narrower than ScrollLock ({scroll_lock})"
        );
        assert_eq!(
            label_width(&cfg, "A"),
            a,
            "measurement must be deterministic"
        );
        assert!(a >= cfg.font_size * 2.2, "width must have a small floor");
    }

    #[test]
    fn min_bubble_width_clamps_short_labels() {
        let cfg = Config {
            min_bubble_width: Some(200.0),
            ..Default::default()
        };
        assert_eq!(label_width(&cfg, "A"), 200.0);
        assert!(label_width(&cfg, "WWWWWWWWWWWWWWWWWWWW") > 200.0);
    }

    fn combined_label(separator: &str, codes: &[&str]) -> String {
        let cfg = Config {
            show_modifiers: true,
            separate_by_max_keys: true,
            separation_size: 8,
            separator: separator.to_owned(),
            ..Default::default()
        };
        let mut state = State::new(cfg);
        for code in codes {
            state.feed(crate::key::from_code(code));
        }
        combo_label(&state, 0)
    }

    #[test]
    fn empty_separator_keeps_multi_character_labels_apart() {
        assert_eq!(combined_label("", &["ControlLeft", "KEY_A"]), "Ctrl A");
        assert_eq!(
            combined_label("", &["ControlLeft", "ShiftLeft", "KEY_A"]),
            "Ctrl Shift A"
        );
        assert_eq!(
            combined_label("", &["KEY_A", "KEY_B", "KEY_C"]),
            "ABC",
            "single-character keys stay tight without a separator"
        );
    }

    #[test]
    fn non_empty_separator_is_used_verbatim_for_modifiers() {
        assert_eq!(combined_label("·", &["ControlLeft", "KEY_A"]), "Ctrl·A");
        assert_eq!(
            combined_label("·", &["ControlLeft", "ShiftLeft", "KEY_A"]),
            "Ctrl·Shift·A",
            "a dotted separator must not gain a stray space"
        );
    }

    fn closed_label(
        codes: &[&str],
        space: bool,
        enter: bool,
        space_hide: bool,
        enter_hide: bool,
    ) -> (String, Vec<String>) {
        let cfg = Config {
            show_modifiers: true,
            separate_by_space: space,
            separate_by_enter: enter,
            space_hide_marker: space_hide,
            enter_hide_marker: enter_hide,
            ..Default::default()
        };
        let mut state = State::new(cfg);
        for code in codes {
            state.feed(crate::key::from_code(code));
        }
        let label = combo_label(&state, 0);
        let members = state
            .separation_members(0)
            .into_iter()
            .map(|i| state.keys[i].key.label.clone())
            .collect();
        (label, members)
    }

    #[test]
    fn space_marker_hides_only_the_marker_not_the_key() {
        let (shown, members) = closed_label(
            &["ControlLeft", "KEY_H", "KEY_I", "Space"],
            true,
            false,
            false,
            false,
        );
        assert_eq!(shown, "Ctrl H I␣");
        assert!(members.iter().any(|m| m == "␣"), "Space member kept");

        let (hidden, members) = closed_label(
            &["ControlLeft", "KEY_H", "KEY_I", "Space"],
            true,
            false,
            true,
            false,
        );
        assert_eq!(hidden, "Ctrl H I", "the ␣ marker must be dropped");
        assert!(
            members.iter().any(|m| m == "␣"),
            "the Space key stays in the combo; only its label and marker are hidden"
        );
        assert!(!hidden.contains('␣') && !hidden.contains("Space"));
    }

    #[test]
    fn enter_marker_hides_only_the_marker_not_the_key() {
        let (shown, members) = closed_label(
            &["ControlLeft", "KEY_E", "Return"],
            false,
            true,
            false,
            false,
        );
        assert_eq!(shown, "Ctrl E↵");
        assert!(members.iter().any(|m| m == "↵"), "Enter member kept");

        let (hidden, members) = closed_label(
            &["ControlLeft", "KEY_E", "Return"],
            false,
            true,
            false,
            true,
        );
        assert_eq!(hidden, "Ctrl E", "the ↵ marker must be dropped");
        assert!(
            members.iter().any(|m| m == "↵"),
            "the Enter key stays in the combo; only its label and marker are hidden"
        );
        assert!(!hidden.contains('↵'));
    }

    #[test]
    fn no_min_bubble_width_keeps_the_font_size_floor() {
        let cfg = Config::default();
        assert_eq!(cfg.min_bubble_width, None);
        assert_eq!(label_width(&cfg, "A"), cfg.font_size * 2.2);
    }
}
