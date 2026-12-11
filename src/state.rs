use std::time::Instant;

use crate::config::Config;
use crate::key::Key;
use crate::key::KeyKind;
use crate::key::is_enter_label;
use crate::key::is_shift_code;
use crate::key::is_space_label;
use crate::key::shifted_glyph;
use crate::proto::Event;

fn is_single_letter(label: &str) -> bool {
    let mut chars = label.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_alphabetic())
}

#[derive(Debug, Clone)]
pub struct ShownKey {
    pub key: Key,
    pub at: f64,
    pub id: u64,
    pub combo_id: u64,
    pub combo_at: f64,
    pub base_label: String,
    pub repeat_count: u32,
}

impl ShownKey {
    fn counted_label(base: &str, count: u32) -> String {
        if count == 1 {
            base.to_owned()
        } else {
            format!("{} x{}", base, count)
        }
    }

    fn relabel_uncounted(&mut self, label: String) {
        self.key.label.clone_from(&label);
        self.base_label = label;
        self.repeat_count = 1;
    }
}

#[derive(Debug, Clone)]
struct HeldKey {
    code: String,
    pressed_at: f64,
    bubble: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct State {
    pub config: Config,
    pub keys: Vec<ShownKey>,
    pub surface: (f32, f32),
    pub cursor: Option<(f32, f32)>,
    origin: Instant,
    fixed_elapsed: Option<f64>,
    next_id: u64,
    next_combo_id: u64,
    held: Vec<HeldKey>,
    chord_anchor: Option<u64>,
    chord_completed: bool,
}

fn lowercase_unshifted_letter(label: String, lowercase: bool) -> String {
    if lowercase && label.len() == 1 && label.as_bytes()[0].is_ascii_uppercase() {
        label.to_ascii_lowercase()
    } else {
        label
    }
}

impl State {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            keys: Vec::new(),
            surface: (1920.0, 1080.0),
            cursor: None,
            origin: Instant::now(),
            fixed_elapsed: None,
            next_id: 0,
            next_combo_id: 0,
            held: Vec::new(),
            chord_anchor: None,
            chord_completed: false,
        }
    }

    pub fn elapsed(&self) -> f64 {
        self.fixed_elapsed
            .unwrap_or_else(|| self.origin.elapsed().as_secs_f64())
    }

    pub fn set_elapsed(&mut self, secs: f64) {
        self.fixed_elapsed = None;
        self.origin = Instant::now() - std::time::Duration::from_secs_f64(secs.max(0.0));
    }

    /// Pin the clock to a fixed value so every read within one view build agrees.
    /// The daemon leaves this unset and advances time with wall-clock `elapsed()`.
    pub fn set_fixed_elapsed(&mut self, secs: f64) {
        self.fixed_elapsed = Some(secs.max(0.0));
    }

    pub fn feed(&mut self, key: Key) {
        let base_label = key.label.clone();
        if self.config.deduplicate_repeated_bubbles
            && (self.config.dedupe_letters || !is_single_letter(&base_label))
            && let Some(last) = self.keys.last_mut()
            && last.base_label == base_label
        {
            let count = last.repeat_count + 1;
            last.repeat_count = count;
            last.key.label = ShownKey::counted_label(&last.base_label, count);
            return;
        }
        let at = self.elapsed();
        let id = self.next_id;
        self.next_id += 1;
        self.keys.push(ShownKey {
            key,
            at,
            id,
            combo_id: 0,
            combo_at: at,
            base_label,
            repeat_count: 1,
        });

        let i = self.keys.len() - 1;
        let (combo_id, combo_at) = if self.boundary_before(i) {
            let combo_id = self.next_combo_id;
            self.next_combo_id += 1;
            (combo_id, at)
        } else if i > 0 {
            (self.keys[i - 1].combo_id, self.keys[i - 1].combo_at)
        } else {
            let combo_id = self.next_combo_id;
            self.next_combo_id += 1;
            (combo_id, at)
        };
        self.keys[i].combo_id = combo_id;
        self.keys[i].combo_at = combo_at;

        let max_bubbles = crate::sizing::effective_capacity(self.surface, &self.config).max(1);
        while self.separations_len() > max_bubbles {
            let members = self.separation_members(0);
            let Some(&first) = members.first() else {
                break;
            };
            let last = *members.last().unwrap();
            self.keys.drain(first..last + 1);
        }
    }

    /// Ages each combo from its birth, so keys joining it never extend its life.
    /// Returns true when at least one key was dropped.
    pub fn expire(&mut self, now: f64) -> bool {
        let lifetime = self.config.key_lifetime_ms as f64 / 1000.0;
        let lapsed: Vec<u64> = self
            .combo_separations()
            .into_iter()
            .filter_map(|members| {
                let first = *members.first()?;
                (now - self.keys[first].combo_at >= lifetime).then_some(self.keys[first].combo_id)
            })
            .collect();
        let before = self.keys.len();
        self.keys.retain(|shown| !lapsed.contains(&shown.combo_id));
        before != self.keys.len()
    }

    /// Expires against the same monotonic clock `feed` stamps with.
    pub fn expire_elapsed(&mut self) -> bool {
        self.expire(self.elapsed())
    }

    pub fn set_surface(&mut self, size: (f32, f32)) {
        self.surface = size;
    }

    pub fn set_cursor(&mut self, position: Option<(f32, f32)>) {
        self.cursor = position;
    }

    fn feed_unshifted_code(&mut self, code: &str) {
        let key = crate::key::from_code_named(code, self.config.descriptive_key_names);
        let shift_held = self.held.iter().any(|held| is_shift_code(&held.code));
        let lowercase = self.config.lowercase_unshifted_letters && !shift_held;
        self.feed(Key::new(
            lowercase_unshifted_letter(key.label, lowercase),
            key.kind,
        ));
    }

    pub fn apply_event(&mut self, event: Event) {
        match event {
            Event::KeyPress { code } => {
                if !self.config.combine_chords {
                    self.feed_unshifted_code(&code);
                    return;
                }
                if self.config.combine_require_modifier
                    && self.held.is_empty()
                    && self.chord_anchor.is_none()
                    && crate::key::from_code_named(&code, self.config.descriptive_key_names).kind
                        != KeyKind::Modifier
                {
                    self.feed_unshifted_code(&code);
                    return;
                }
                if self.held.iter().any(|held| held.code == code) {
                    return;
                }
                let now = self.elapsed();
                if self
                    .chord_anchor
                    .is_some_and(|id| !self.keys.iter().any(|shown| shown.id == id))
                {
                    self.chord_anchor = None;
                    self.chord_completed = false;
                }
                let hold_threshold = self.config.chord_hold_ms as f64 / 1000.0;
                let deliberate = self
                    .held
                    .iter()
                    .any(|held| now - held.pressed_at >= hold_threshold);
                self.held.push(HeldKey {
                    code: code.clone(),
                    pressed_at: now,
                    bubble: None,
                });

                if deliberate {
                    let label = self.held_label();
                    if self.chord_completed {
                        self.feed(Key::new(label, KeyKind::Character));
                        let new_id = self.keys.last().map(|shown| shown.id).unwrap_or(0);
                        self.bind_held_bubbles(new_id);
                        self.chord_anchor = Some(new_id);
                        self.chord_completed = false;
                        return;
                    }
                    if let Some(anchor_id) = self.chord_anchor {
                        self.absorb_held_bubbles(anchor_id);
                        if self.keys.iter().any(|shown| shown.id == anchor_id) {
                            if self.config.deduplicate_repeated_bubbles
                                && (self.config.dedupe_letters || !is_single_letter(&label))
                            {
                                let anchor_combo = self
                                    .keys
                                    .iter()
                                    .find(|shown| shown.id == anchor_id)
                                    .map(|shown| shown.combo_id);
                                let prior_id = self
                                    .keys
                                    .iter()
                                    .find(|shown| {
                                        shown.id != anchor_id
                                            && shown.base_label == label
                                            && (self.config.dedupe_between_bubbles
                                                || anchor_combo == Some(shown.combo_id))
                                    })
                                    .map(|shown| shown.id);
                                if let Some(prior_id) = prior_id {
                                    let count = self
                                        .keys
                                        .iter()
                                        .find(|shown| shown.id == prior_id)
                                        .map_or(1, |shown| shown.repeat_count + 1);
                                    if let Some(prior) =
                                        self.keys.iter_mut().find(|shown| shown.id == prior_id)
                                    {
                                        prior.repeat_count = count;
                                        prior.key.label =
                                            ShownKey::counted_label(&prior.base_label, count);
                                    }
                                    self.keys.retain(|shown| shown.id != anchor_id);
                                    self.chord_anchor = Some(prior_id);
                                    for held in &mut self.held {
                                        if held.bubble == Some(anchor_id) {
                                            held.bubble = Some(prior_id);
                                        }
                                    }
                                    return;
                                }
                            }
                            let shown = self
                                .keys
                                .iter_mut()
                                .find(|shown| shown.id == anchor_id)
                                .unwrap();
                            shown.relabel_uncounted(label);
                            shown.key.kind = KeyKind::Character;
                            return;
                        }
                    }
                    self.feed(Key::new(label, KeyKind::Character));
                    let new_id = self.keys.last().map(|shown| shown.id).unwrap_or(0);
                    self.absorb_held_bubbles(new_id);
                    self.chord_anchor = Some(new_id);
                    if let Some(held) = self.held.last_mut() {
                        held.bubble = Some(new_id);
                    }
                    return;
                }

                let shift_held = self.held.iter().any(|held| is_shift_code(&held.code));
                let translate = self.config.translate_shifted_keys && shift_held;
                let lowercase = self.config.lowercase_unshifted_letters && !shift_held;

                if translate && !is_shift_code(&code) {
                    let glyph = shifted_glyph(&code).map(str::to_owned).unwrap_or_else(|| {
                        lowercase_unshifted_letter(
                            crate::key::from_code_named(&code, self.config.descriptive_key_names)
                                .label,
                            lowercase,
                        )
                    });
                    let shift_bubble = self
                        .held
                        .iter()
                        .find(|held| is_shift_code(&held.code))
                        .and_then(|held| held.bubble);
                    let reusable = shift_bubble.filter(|id| {
                        self.keys
                            .iter()
                            .any(|shown| shown.id == *id && shown.base_label == "Shift")
                    });
                    if let Some(bubble_id) = reusable {
                        if let Some(shown) =
                            self.keys.iter_mut().find(|shown| shown.id == bubble_id)
                        {
                            shown.relabel_uncounted(glyph);
                            shown.key.kind = KeyKind::Character;
                        }
                        if let Some(held) = self.held.last_mut() {
                            held.bubble = Some(bubble_id);
                        }
                        self.chord_anchor = Some(bubble_id);
                        return;
                    }
                    self.feed(Key::new(glyph, KeyKind::Character));
                    let bubble = self.keys.last().map(|shown| shown.id);
                    if self.chord_anchor.is_none() {
                        self.chord_anchor = bubble;
                        self.chord_completed = false;
                    }
                    if let Some(held) = self.held.last_mut() {
                        held.bubble = bubble;
                    }
                    return;
                }

                self.feed(Key::new(
                    lowercase_unshifted_letter(
                        crate::key::from_code_named(&code, self.config.descriptive_key_names).label,
                        lowercase,
                    ),
                    KeyKind::Character,
                ));
                let bubble = self.keys.last().map(|shown| shown.id);
                if self.chord_anchor.is_none() {
                    self.chord_anchor = bubble;
                    self.chord_completed = false;
                }
                if let Some(held) = self.held.last_mut() {
                    held.bubble = bubble;
                }
            }
            Event::KeyRelease { code } => {
                if !self.config.combine_chords {
                    return;
                }
                let before = self.held.len();
                self.held.retain(|held| held.code != code);
                if self.held.len() < before {
                    self.chord_completed = true;
                }
                if self.held.is_empty() {
                    self.chord_anchor = None;
                }
            }
        }
    }

    fn bind_held_bubbles(&mut self, anchor_id: u64) {
        for held in &mut self.held {
            held.bubble = Some(anchor_id);
        }
    }

    fn absorb_held_bubbles(&mut self, anchor_id: u64) {
        let to_remove: Vec<u64> = self
            .held
            .iter()
            .filter_map(|held| held.bubble.filter(|id| *id != anchor_id))
            .collect();
        if to_remove.is_empty() {
            return;
        }
        self.keys.retain(|shown| !to_remove.contains(&shown.id));
        for held in &mut self.held {
            if held.bubble.is_some_and(|id| to_remove.contains(&id)) {
                held.bubble = None;
            }
        }
    }

    fn held_label(&self) -> String {
        let shift_held = self.held.iter().any(|held| is_shift_code(&held.code));
        let translate = self.config.translate_shifted_keys && shift_held;
        let lowercase = self.config.lowercase_unshifted_letters && !shift_held;
        self.held
            .iter()
            .filter(|held| !translate || !is_shift_code(&held.code))
            .map(|held| {
                let label = if translate {
                    shifted_glyph(&held.code)
                        .map(str::to_owned)
                        .unwrap_or_else(|| {
                            crate::key::from_code_named(
                                &held.code,
                                self.config.descriptive_key_names,
                            )
                            .label
                        })
                } else {
                    crate::key::from_code_named(&held.code, self.config.descriptive_key_names).label
                };
                lowercase_unshifted_letter(label, lowercase)
            })
            .collect::<Vec<_>>()
            .join("+")
    }

    /// A combo ends before key `i` when any enabled trigger fires. With no
    /// triggers enabled every key stands alone, preserving the default view.
    /// The Space key stays in the combo that it closes, as its trailing char.
    fn boundary_before(&self, i: usize) -> bool {
        if i == 0 || i >= self.keys.len() {
            return false;
        }
        let cfg = &self.config;
        if !cfg.any_separation() {
            return true;
        }
        if cfg.separate_by_max_keys {
            let current = self.keys[i - 1].combo_id;
            let mut start = i;
            while start > 0 && self.keys[start - 1].combo_id == current {
                start -= 1;
            }
            if i - start >= cfg.separation_size.max(1) {
                return true;
            }
        }
        if cfg.separate_by_time
            && self.keys[i].at - self.keys[i - 1].at >= cfg.separation_gap_ms as f64 / 1000.0
        {
            return true;
        }
        if cfg.separate_by_space && is_space_label(&self.keys[i - 1].key.label) {
            return true;
        }
        cfg.separate_by_enter && is_enter_label(&self.keys[i - 1].key.label)
    }

    /// Separations of key indices sharing a stored combo id, in insertion order.
    fn combo_separations(&self) -> Vec<Vec<usize>> {
        let mut separations: Vec<Vec<usize>> = Vec::new();
        for (index, shown) in self.keys.iter().enumerate() {
            match separations
                .iter_mut()
                .find(|members| self.keys[members[0]].combo_id == shown.combo_id)
            {
                Some(members) => members.push(index),
                None => separations.push(vec![index]),
            }
        }
        separations
    }

    /// Combo index for the key at `index`. A boundary before index 0 cannot exist.
    pub fn separation_of(&self, index: usize) -> usize {
        self.combo_separations()
            .iter()
            .position(|members| members.contains(&index))
            .unwrap_or(0)
    }

    /// Indices of the keys in `separation`, in feed order.
    pub fn separation_members(&self, separation: usize) -> Vec<usize> {
        self.combo_separations()
            .into_iter()
            .nth(separation)
            .unwrap_or_default()
    }

    pub fn separation_count(&self) -> usize {
        self.combo_separations().len()
    }

    /// Number of visible bubbles, i.e. combos.
    pub fn separations_len(&self) -> usize {
        self.separation_count()
    }

    /// Combo id of the first key in `separation`, stable while that key survives.
    pub fn combo_id_for_separation(&self, separation: usize) -> u64 {
        self.separation_members(separation)
            .first()
            .map_or(0, |&i| self.keys[i].combo_id)
    }

    /// The last key of `separation` closes it; a Space there adds a trailing separator.
    pub fn separation_closed_by_space(&self, separation: usize) -> bool {
        self.config.separate_by_space
            && self
                .separation_members(separation)
                .last()
                .is_some_and(|&i| is_space_label(&self.keys[i].key.label))
    }

    /// The last key of `separation` closes it; an Enter there can be shown as a marker.
    pub fn separation_closed_by_enter(&self, separation: usize) -> bool {
        self.config.separate_by_enter
            && self
                .separation_members(separation)
                .last()
                .is_some_and(|&i| is_enter_label(&self.keys[i].key.label))
    }

    pub fn labels(&self) -> String {
        self.keys
            .iter()
            .map(|shown| shown.key.label.as_str())
            .collect()
    }
}

pub fn demo_state() -> State {
    let mut state = State::new(Config::default());
    for code in ["KEY_H", "KEY_E", "KEY_L", "KEY_L", "KEY_O"] {
        state.feed(crate::key::from_code(code));
    }
    state
}

#[cfg(test)]
mod tests {
    use std::time::Duration;
    use std::time::Instant;

    use super::*;

    #[test]
    fn keeps_only_max_keys() {
        let config = Config {
            max_keys: 2,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.feed(Key::character("a"));
        state.feed(Key::character("b"));
        state.feed(Key::character("c"));
        assert_eq!(state.labels(), "bc");
    }

    #[test]
    fn expires_keys_after_lifetime() {
        let mut state = demo_state();
        assert!(!state.expire(0.5));
        assert!(state.expire(1.5));
        assert!(state.keys.is_empty());
    }

    #[test]
    fn expire_drops_a_whole_combo_at_once() {
        let mut state = combo_state(true, false, false);
        state.config.separation_size = 3;
        state.set_elapsed(0.0);
        state.feed(Key::character("a"));
        state.set_elapsed(0.1);
        state.feed(Key::character("b"));
        state.set_elapsed(0.2);
        state.feed(Key::character("c"));

        assert_eq!(state.separation_count(), 1);
        assert!(
            !state.expire(1.0),
            "the last key is still within the lifetime"
        );
        assert_eq!(state.labels(), "abc");
        assert!(
            state.expire(1.5),
            "the last key passed the lifetime; the whole combo must go"
        );
        assert!(
            state.keys.is_empty(),
            "late keys must vanish with the combo"
        );
    }

    #[test]
    fn expire_never_leaves_a_partial_combo() {
        let mut state = combo_state(true, false, false);
        state.config.separation_size = 3;
        state.set_elapsed(0.0);
        state.feed(Key::character("a"));
        state.set_elapsed(0.1);
        state.feed(Key::character("b"));
        state.set_elapsed(0.2);
        state.feed(Key::character("c"));

        assert!(
            state.expire(1.45),
            "the last key's timer has lapsed, so the whole combo must go"
        );
        assert!(
            state.keys.is_empty(),
            "expected no partial combo, got {:?}",
            state.labels()
        );
    }

    #[test]
    fn expire_drops_late_key_with_its_combo() {
        let mut state = combo_state(true, false, false);
        state.config.separation_size = 3;
        state.set_elapsed(0.0);
        state.feed(Key::character("a"));
        state.set_elapsed(0.8);
        state.feed(Key::character("b"));

        assert_eq!(state.separation_count(), 1);
        assert!(
            !state.expire(1.1),
            "the newest key is only 0.3s old, but the combo's birth keeps it alive until 1.2s"
        );
        assert_eq!(state.labels(), "ab");
        assert!(
            state.expire(1.25),
            "a late key must not extend the combo's life past its birth"
        );
        assert!(state.keys.is_empty(), "late key outlived its combo");
    }

    #[test]
    fn a_growing_bubble_lives_a_full_lifetime_from_its_first_key() {
        let mut config = Config::default();
        config.key_lifetime_ms = 5000;
        config.motion = crate::config::Motion::FreeFloat;
        config.free_float_velocity = 120.0;
        config.separate_by_max_keys = true;
        config.separation_size = 8;
        let mut state = State::new(config);

        state.set_elapsed(0.0);
        state.feed(Key::character("a"));
        state.set_elapsed(4.0);
        state.feed(Key::character("b"));
        assert_eq!(state.separation_count(), 1, "the keys must share a bubble");
        assert_eq!(state.separation_members(0), vec![0, 1]);

        state.set_elapsed(4.9);
        assert!(
            !state.expire(4.9),
            "the bubble is 4.9s old and must still be on screen"
        );
        assert_eq!(state.labels(), "ab");

        assert!(
            state.keys[0].combo_at < 0.01,
            "the bubble's birth time must not be rebased by an appended key: {}",
            state.keys[0].combo_at
        );
        let travel = |at: f64| {
            let (x, y) = crate::view::float_position(&state, at, 0.0);
            let (bx, by) = crate::view::float_position(&state, 4.9, 0.0);
            ((x - bx).powi(2) + (y - by).powi(2)).sqrt()
        };
        assert!(
            (travel(0.0) - 120.0 * 4.9).abs() < 0.5,
            "drift must age from birth: {}",
            travel(0.0)
        );
        assert!(
            (travel(4.0) - 120.0 * 0.9).abs() < 0.5,
            "the appended key's arrival is only 0.9s of travel: {}",
            travel(4.0)
        );

        let expiry = state.keys[0].combo_at + 5.0;
        state.set_elapsed(expiry - 0.01);
        assert!(
            !state.expire(expiry - 0.01),
            "the bubble must survive until one lifetime past its first key"
        );
        assert_eq!(state.labels(), "ab");

        state.set_elapsed(expiry);
        assert!(
            state.expire(expiry),
            "the bubble must expire exactly one lifetime after its first key"
        );
        assert!(state.keys.is_empty(), "the whole bubble must go");
    }

    #[test]
    fn feed_stamps_key_with_time_since_origin() {
        let mut state = State::new(Config::default());
        state.origin = Instant::now() - Duration::from_secs(10);
        state.feed(Key::character("A"));
        let at = state.keys[0].at;
        assert!((9.5..10.5).contains(&at), "expected ~10s, got {at}");
    }

    fn combo_state(max_keys: bool, space: bool, by_time: bool) -> State {
        let config = Config {
            separate_by_max_keys: max_keys,
            separate_by_space: space,
            separate_by_time: by_time,
            separation_size: 2,
            separation_gap_ms: 250,
            key_lifetime_ms: 1200,
            ..Default::default()
        };
        State::new(config)
    }

    fn enter_state() -> State {
        let config = Config {
            separate_by_enter: true,
            ..Default::default()
        };
        State::new(config)
    }

    #[test]
    fn max_keys_trigger_ends_each_combo_after_separation_size_keys() {
        let mut state = combo_state(true, false, false);
        for code in ["KEY_A", "KEY_B", "KEY_C", "KEY_D", "KEY_E"] {
            state.feed(Key::character(code));
        }
        assert_eq!(state.separation_of(0), 0);
        assert_eq!(state.separation_of(1), 0);
        assert_eq!(state.separation_of(2), 1);
        assert_eq!(state.separation_of(4), 2);
        assert_eq!(state.separation_count(), 3);
    }

    #[test]
    fn space_trigger_keeps_space_in_the_closing_combo() {
        let mut state = combo_state(false, true, false);
        for code in ["KEY_H", "KEY_I", "Space", "KEY_J"] {
            state.feed(crate::key::from_code(code));
        }
        assert_eq!(state.separation_of(2), 0);
        assert_eq!(state.separation_of(3), 1);
        assert_eq!(state.separation_members(0), vec![0, 1, 2]);
        assert!(state.separation_closed_by_space(0));
        assert!(!state.separation_closed_by_space(1));
    }

    #[test]
    fn enter_trigger_starts_a_new_combo_after_an_enter_key() {
        let mut state = enter_state();
        state.feed(Key::character("a"));
        state.feed(crate::key::from_code("Return"));
        state.feed(Key::character("b"));

        assert_eq!(state.separation_members(0), vec![0, 1]);
        assert_eq!(state.separation_members(1), vec![2]);
        assert!(state.separation_closed_by_enter(0));
        assert!(!state.separation_closed_by_enter(1));
    }

    #[test]
    fn enter_trigger_off_keeps_enter_keys_in_one_combo() {
        let config = Config {
            separate_by_max_keys: true,
            separation_size: 4,
            separate_by_enter: false,
            ..Default::default()
        };
        let mut state = State::new(config);
        state.feed(Key::character("a"));
        state.feed(crate::key::from_code("KEY_ENTER"));
        state.feed(Key::character("b"));

        assert_eq!(state.separation_count(), 1);
        assert!(!state.separation_closed_by_enter(0));
    }

    #[test]
    fn time_trigger_ends_a_combo_after_the_configured_gap() {
        let mut state = combo_state(false, false, true);
        for (code, at) in [("KEY_A", 0.0), ("KEY_B", 0.1), ("KEY_C", 0.4)] {
            state.set_elapsed(at);
            state.feed(Key::character(code));
        }
        assert_eq!(state.separation_of(1), 0);
        assert_eq!(state.separation_of(2), 1);
    }

    #[test]
    fn all_triggers_can_be_active_at_once() {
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
            state.feed(crate::key::from_code(code));
        }
        assert_eq!(state.separation_of(1), 0);
        assert_eq!(state.separation_of(2), 1, "Space closed combo 0");
        assert_eq!(
            state.separation_of(4),
            1,
            "max keys count resets after Space"
        );
        assert_eq!(state.separation_of(6), 2, "the gap closed combo 1");
        assert!(state.separation_closed_by_space(0));
    }

    #[test]
    fn max_keys_count_resets_after_a_space_boundary() {
        let mut state = combo_state(true, true, false);
        state.config.separation_size = 4;
        state.feed(Key::character("a"));
        state.feed(crate::key::from_code("Space"));
        for label in ["b", "c", "d", "e", "f", "g", "h", "i"] {
            state.feed(Key::character(label));
        }

        assert_eq!(state.separation_of(2), 1, "Space starts a fresh combo");
        assert_eq!(
            state.separation_of(4),
            1,
            "max keys must count from the Space boundary, not from global index 0"
        );
        for sep in 0..state.separation_count() {
            let len = state.separation_members(sep).len();
            assert!(len <= 4, "combo {sep} has {len} keys, over the 4-key cap");
        }
    }

    #[test]
    fn no_trigger_keeps_every_key_in_its_own_combo() {
        let mut state = combo_state(false, false, false);
        for code in ["KEY_A", "KEY_B", "KEY_C"] {
            state.feed(Key::character(code));
        }
        assert_eq!(state.separation_count(), 3);
        assert_eq!(state.separation_members(0), vec![0]);
        assert_eq!(state.separation_members(1), vec![1]);
        assert_eq!(state.separation_members(2), vec![2]);
    }

    #[test]
    fn first_key_after_idle_survives_next_expiry() {
        let mut state = State::new(Config::default());
        state.origin = Instant::now() - Duration::from_secs(10);
        state.feed(Key::character("A"));
        assert!(!state.expire_elapsed(), "first key after idle was dropped");
        assert_eq!(state.labels(), "A");
    }
}
