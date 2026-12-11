use crate::config::Config;
use crate::config::KeyOrientation;
use crate::state::State;
use crate::view::combo_label;
use crate::view::geometry;
use crate::view::label_width;
use crate::view::shown_separations;

/// Number of worst-case-width bubbles that fit on `screen`, never more than `max_keys`.
/// Derived only from screen geometry and config, so it stays constant per keystroke.
pub fn effective_capacity(screen: (f32, f32), cfg: &Config) -> usize {
    let (_, margin, _, inset) = geometry(cfg);
    let vertical = cfg.key_orientation == KeyOrientation::Vertical;
    let per_key = if vertical {
        (cfg.font_size * 2.2).max(cfg.padding * 2.0)
    } else {
        cfg.worst_case_bubble_width()
    };
    let available = if vertical {
        screen.1 - margin
    } else {
        screen.0 - inset
    };
    let footprint = per_key + cfg.gap();
    if footprint <= 0.0 {
        return cfg.max_keys.max(1);
    }
    let usable = available + cfg.gap() - cfg.padding * 2.0;
    let fits = if usable <= 0.0 {
        0
    } else {
        (usable / footprint).floor() as usize
    };
    fits.max(1).min(cfg.max_keys.max(1))
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

fn positive_finite(value: f32) -> f32 {
    if value.is_finite() {
        value.max(1.0)
    } else {
        1.0
    }
}

/// Surface size for the effective key capacity. A full-screen config uses the
/// whole surface so long combos cannot be clipped; otherwise the width is the
/// larger of the config-only worst case and the widest shown label.
pub fn overlay_size_for(state: &State, cfg: &Config) -> (f32, f32) {
    if cfg.full_screen() {
        return state.surface;
    }

    let defaults = Config::default();
    let font_size = finite_or(cfg.font_size, defaults.font_size);
    let padding = finite_or(cfg.padding, defaults.padding);
    let gap = finite_or(cfg.gap(), defaults.gap);
    let per_key_width = finite_or(cfg.worst_case_bubble_width(), font_size * 2.2);
    let per_key_height = (font_size * 2.2).max(padding * 2.0);
    let capacity = effective_capacity(state.surface, cfg);
    let gaps = capacity.saturating_sub(1) as f32 * gap;
    let edges = padding * 2.0;
    let widest_label = shown_separations(state)
        .into_iter()
        .map(|separation| label_width(cfg, &combo_label(state, separation)))
        .fold(0.0, f32::max);

    let (derived_width, derived_height) = if cfg.key_orientation == KeyOrientation::Vertical {
        (
            per_key_width + edges,
            capacity as f32 * per_key_height + gaps + edges,
        )
    } else {
        (
            (capacity as f32 * per_key_width + gaps + edges).max(320.0),
            per_key_height + edges,
        )
    };
    let derived_width = derived_width.max(widest_label + edges);
    (
        cfg.width.unwrap_or_else(|| positive_finite(derived_width)),
        cfg.height
            .unwrap_or_else(|| positive_finite(derived_height)),
    )
}
