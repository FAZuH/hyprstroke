use std::path::Path;
use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FontFamily {
    Sans,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OpacityMode {
    Static,
    ByLength,
    ByTime,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComboOrder {
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    Anchored,
    FreeFloat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FloatDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorSource {
    Screen,
    Cursor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum WorkspaceMode {
    #[default]
    All,
    FollowCurrent,
    Specific,
}

pub const ANCHORS: [&str; 6] = [
    "top_left",
    "top_center",
    "top_right",
    "bottom_left",
    "bottom_center",
    "bottom_right",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Colors {
    pub background: String,
    pub foreground: String,
    pub key_background: String,
    pub key_foreground: String,
    pub modifier_background: String,
    pub modifier_foreground: String,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            background: "#161616ff".into(),
            foreground: "#fafafaff".into(),
            key_background: "#2e2e2eff".into(),
            key_foreground: "#fafafaff".into(),
            modifier_background: "#3a3a3aff".into(),
            modifier_foreground: "#a2bcffff".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Config {
    pub anchor: Anchor,
    /// Floor for a bubble's width; `None` uses `font_size * 2.2`.
    pub min_bubble_width: Option<f32>,
    /// Bubble fill opacity, 0.0 (transparent) to 1.0 (opaque).
    pub opacity: f32,
    pub key_orientation: KeyOrientation,
    pub opacity_mode: OpacityMode,
    /// Floor for non-static opacity modes, clamped to `0..=opacity`.
    pub opacity_min: f32,
    /// Exponent applied to the length and age fade factors; 1.0 is linear.
    pub opacity_falloff: f32,
    /// Age fade duration in milliseconds; `None` uses `key_lifetime_ms`.
    pub opacity_fade_ms: Option<u64>,
    /// Explicit overlay surface size; `None` derives it from `max_keys` and a worst-case width.
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Maximum number of visible bubbles, not characters.
    pub max_keys: usize,
    pub key_lifetime_ms: u64,
    pub font_size: f32,
    pub font_weight: f32,
    pub font_family: FontFamily,
    pub padding: f32,
    pub gap: f32,
    /// Alias for `gap`; when set it takes precedence.
    pub spacing: Option<f32>,
    pub radius: f32,
    pub text_align: TextAlign,
    pub show_modifiers: bool,
    /// Paint modifier keys with the modifier colors instead of the key colors.
    pub color_modifiers: bool,
    pub descriptive_key_names: bool,
    /// Show the symbol a held Shift types (`Shift+4` becomes `$`) in chord labels.
    pub translate_shifted_keys: bool,
    /// Show letters lowercase in chord labels unless Shift is held.
    pub lowercase_unshifted_letters: bool,
    pub separate_by_max_keys: bool,
    pub separate_by_space: bool,
    pub separate_by_time: bool,
    pub separate_by_enter: bool,
    /// Hide the `␣` marker a Space-closed combo appends; the Space key is still dropped.
    pub space_hide_marker: bool,
    /// Hide the `↵` marker an Enter-closed combo appends; the Enter key is still dropped.
    pub enter_hide_marker: bool,
    /// Merge overlapping keys into one `+`-joined bubble; not a separation boundary.
    pub combine_chords: bool,
    /// Only merge a chord when its first key is a modifier.
    pub combine_require_modifier: bool,
    /// How long a held key must be held before the next key joins it in a chord, in ms.
    pub chord_hold_ms: u64,
    /// Collapse consecutive identical keys or chords into one bubble with an `xN` count.
    pub deduplicate_repeated_bubbles: bool,
    /// Allow chord deduplication to match bubbles across a separation boundary.
    pub dedupe_between_bubbles: bool,
    /// Include letter keys in chord deduplication.
    pub dedupe_letters: bool,
    pub separation_gap_ms: u64,
    pub separation_size: usize,
    pub separator: String,
    pub combo_order: ComboOrder,
    /// Restart the detached simulation's keystroke stream when the config file changes.
    pub simulation_reset_on_update: bool,
    pub motion: Motion,
    pub free_float_velocity: f32,
    pub free_float_direction: FloatDirection,
    pub anchor_source: AnchorSource,
    pub cursor_anchor_corner: CursorCorner,
    pub workspace_mode: WorkspaceMode,
    pub workspace_id: Option<i32>,
    pub colors: Colors,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SeparationAlias {
    None,
    Time,
    Count,
    Space,
    Enter,
}

impl SeparationAlias {
    fn toggles(self) -> (bool, bool, bool, bool) {
        match self {
            Self::None => (false, false, false, false),
            Self::Time => (false, false, true, false),
            Self::Count => (true, false, false, false),
            Self::Space => (false, true, false, false),
            Self::Enter => (false, false, false, true),
        }
    }
}

/// Deserialization shape that records which combo toggles were explicitly set,
/// so the legacy `separation` alias can fill only the ones left unset.
#[derive(Default, Deserialize)]
struct ConfigWire {
    anchor: Option<Anchor>,
    min_bubble_width: Option<f32>,
    opacity: Option<f32>,
    key_orientation: Option<KeyOrientation>,
    opacity_mode: Option<OpacityMode>,
    opacity_min: Option<f32>,
    opacity_falloff: Option<f32>,
    opacity_fade_ms: Option<Option<u64>>,
    width: Option<Option<f32>>,
    height: Option<Option<f32>>,
    max_keys: Option<usize>,
    key_lifetime_ms: Option<u64>,
    font_size: Option<f32>,
    font_weight: Option<f32>,
    font_family: Option<FontFamily>,
    padding: Option<f32>,
    gap: Option<f32>,
    spacing: Option<Option<f32>>,
    radius: Option<f32>,
    text_align: Option<TextAlign>,
    show_modifiers: Option<bool>,
    color_modifiers: Option<bool>,
    descriptive_key_names: Option<bool>,
    translate_shifted_keys: Option<bool>,
    lowercase_unshifted_letters: Option<bool>,
    separate_by_max_keys: Option<bool>,
    separate_by_space: Option<bool>,
    separate_by_time: Option<bool>,
    separate_by_enter: Option<bool>,
    space_hide_marker: Option<bool>,
    enter_hide_marker: Option<bool>,
    combine_chords: Option<bool>,
    combine_require_modifier: Option<bool>,
    chord_hold_ms: Option<u64>,
    deduplicate_repeated_bubbles: Option<bool>,
    dedupe_between_bubbles: Option<bool>,
    dedupe_letters: Option<bool>,
    separation: Option<SeparationAlias>,
    separation_gap_ms: Option<u64>,
    separation_size: Option<usize>,
    separator: Option<String>,
    combo_order: Option<ComboOrder>,
    simulation_reset_on_update: Option<bool>,
    motion: Option<Motion>,
    free_float_velocity: Option<f32>,
    free_float_direction: Option<FloatDirection>,
    anchor_source: Option<AnchorSource>,
    cursor_anchor_corner: Option<CursorCorner>,
    workspace_mode: Option<WorkspaceMode>,
    workspace_id: Option<i32>,
    colors: Option<Colors>,
}

fn clamped_unit_or(value: Option<f32>, fallback: f32) -> f32 {
    value
        .filter(|v| v.is_finite())
        .map_or(fallback, |v| v.clamp(0.0, 1.0))
}

fn non_negative_or(value: Option<f32>, fallback: f32) -> f32 {
    value
        .filter(|v| v.is_finite())
        .map_or(fallback, |v| v.max(0.0))
}

fn positive_or(value: Option<f32>, fallback: f32) -> f32 {
    value
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(fallback)
}

fn positive_optional(value: Option<f32>) -> Option<f32> {
    value.filter(|v| v.is_finite() && *v > 0.0)
}

fn non_negative_optional(value: Option<f32>) -> Option<f32> {
    value.filter(|v| v.is_finite() && *v >= 0.0)
}

impl From<ConfigWire> for Config {
    fn from(wire: ConfigWire) -> Self {
        let defaults = Self::default();
        let (by_max, by_space, by_time, by_enter) = wire
            .separation
            .map_or((false, false, false, false), SeparationAlias::toggles);
        Self {
            anchor: wire.anchor.unwrap_or(defaults.anchor),
            min_bubble_width: positive_optional(wire.min_bubble_width),
            opacity: clamped_unit_or(wire.opacity, defaults.opacity),
            key_orientation: wire.key_orientation.unwrap_or(defaults.key_orientation),
            opacity_mode: wire.opacity_mode.unwrap_or(defaults.opacity_mode),
            opacity_min: clamped_unit_or(wire.opacity_min, defaults.opacity_min),
            opacity_falloff: non_negative_or(wire.opacity_falloff, defaults.opacity_falloff),
            opacity_fade_ms: wire.opacity_fade_ms.unwrap_or(defaults.opacity_fade_ms),
            width: positive_optional(wire.width.unwrap_or(defaults.width)),
            height: positive_optional(wire.height.unwrap_or(defaults.height)),
            max_keys: wire.max_keys.unwrap_or(defaults.max_keys),
            key_lifetime_ms: wire.key_lifetime_ms.unwrap_or(defaults.key_lifetime_ms),
            font_size: positive_or(wire.font_size, defaults.font_size),
            font_weight: positive_or(wire.font_weight, defaults.font_weight),
            font_family: wire.font_family.unwrap_or(defaults.font_family),
            padding: non_negative_or(wire.padding, defaults.padding),
            gap: non_negative_or(wire.gap, defaults.gap),
            spacing: non_negative_optional(wire.spacing.unwrap_or(defaults.spacing)),
            radius: non_negative_or(wire.radius, defaults.radius),
            text_align: wire.text_align.unwrap_or(defaults.text_align),
            show_modifiers: wire.show_modifiers.unwrap_or(defaults.show_modifiers),
            color_modifiers: wire.color_modifiers.unwrap_or(defaults.color_modifiers),
            descriptive_key_names: wire
                .descriptive_key_names
                .unwrap_or(defaults.descriptive_key_names),
            translate_shifted_keys: wire
                .translate_shifted_keys
                .unwrap_or(defaults.translate_shifted_keys),
            lowercase_unshifted_letters: wire
                .lowercase_unshifted_letters
                .unwrap_or(defaults.lowercase_unshifted_letters),
            separate_by_max_keys: wire.separate_by_max_keys.unwrap_or(by_max),
            separate_by_space: wire.separate_by_space.unwrap_or(by_space),
            separate_by_time: wire.separate_by_time.unwrap_or(by_time),
            separate_by_enter: wire.separate_by_enter.unwrap_or(by_enter),
            space_hide_marker: wire.space_hide_marker.unwrap_or(false),
            enter_hide_marker: wire.enter_hide_marker.unwrap_or(false),
            combine_chords: wire.combine_chords.unwrap_or(defaults.combine_chords),
            combine_require_modifier: wire
                .combine_require_modifier
                .unwrap_or(defaults.combine_require_modifier),
            chord_hold_ms: wire.chord_hold_ms.unwrap_or(defaults.chord_hold_ms),
            deduplicate_repeated_bubbles: wire
                .deduplicate_repeated_bubbles
                .unwrap_or(defaults.deduplicate_repeated_bubbles),
            dedupe_between_bubbles: wire
                .dedupe_between_bubbles
                .unwrap_or(defaults.dedupe_between_bubbles),
            dedupe_letters: wire.dedupe_letters.unwrap_or(defaults.dedupe_letters),
            separation_gap_ms: wire.separation_gap_ms.unwrap_or(defaults.separation_gap_ms),
            separation_size: wire.separation_size.unwrap_or(defaults.separation_size),
            separator: wire.separator.unwrap_or(defaults.separator),
            combo_order: wire.combo_order.unwrap_or(defaults.combo_order),
            simulation_reset_on_update: wire
                .simulation_reset_on_update
                .unwrap_or(defaults.simulation_reset_on_update),
            motion: wire.motion.unwrap_or(defaults.motion),
            free_float_velocity: non_negative_or(
                wire.free_float_velocity,
                defaults.free_float_velocity,
            ),
            free_float_direction: wire
                .free_float_direction
                .unwrap_or(defaults.free_float_direction),
            anchor_source: wire.anchor_source.unwrap_or(defaults.anchor_source),
            cursor_anchor_corner: wire
                .cursor_anchor_corner
                .unwrap_or(defaults.cursor_anchor_corner),
            workspace_mode: wire.workspace_mode.unwrap_or(defaults.workspace_mode),
            workspace_id: wire.workspace_id.or(defaults.workspace_id),
            colors: wire.colors.unwrap_or(defaults.colors),
        }
    }
}

impl<'de> Deserialize<'de> for Config {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ConfigWire::deserialize(deserializer).map(Into::into)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            anchor: Anchor::BottomCenter,
            min_bubble_width: None,
            opacity: 1.0,
            key_orientation: KeyOrientation::Horizontal,
            opacity_mode: OpacityMode::Static,
            opacity_min: 0.25,
            opacity_falloff: 1.0,
            opacity_fade_ms: None,
            width: None,
            height: None,
            max_keys: 8,
            key_lifetime_ms: 1200,
            font_size: 20.0,
            font_weight: 600.0,
            font_family: FontFamily::Sans,
            padding: 10.0,
            gap: 6.0,
            spacing: None,
            radius: 8.0,
            text_align: TextAlign::Center,
            show_modifiers: true,
            color_modifiers: false,
            descriptive_key_names: false,
            translate_shifted_keys: false,
            lowercase_unshifted_letters: false,
            separate_by_max_keys: false,
            separate_by_space: false,
            separate_by_time: false,
            separate_by_enter: false,
            space_hide_marker: false,
            enter_hide_marker: false,
            combine_chords: false,
            combine_require_modifier: false,
            chord_hold_ms: 150,
            deduplicate_repeated_bubbles: false,
            dedupe_between_bubbles: true,
            dedupe_letters: false,
            separation_gap_ms: 250,
            separation_size: 4,
            separator: " ".to_owned(),
            combo_order: ComboOrder::Right,
            simulation_reset_on_update: false,
            motion: Motion::Anchored,
            free_float_velocity: 280.0,
            free_float_direction: FloatDirection::Up,
            anchor_source: AnchorSource::Screen,
            cursor_anchor_corner: CursorCorner::BottomRight,
            workspace_mode: WorkspaceMode::All,
            workspace_id: None,
            colors: Colors::default(),
        }
    }
}

impl Config {
    pub fn gap(&self) -> f32 {
        self.spacing.unwrap_or(self.gap)
    }

    /// Config-only worst-case width used for surface sizing. Keeps the surface
    /// independent of label content so keystrokes never resize it.
    pub fn worst_case_bubble_width(&self) -> f32 {
        (self.font_size * 11.0 + self.padding * 2.0).max(self.min_bubble_width.unwrap_or(0.0))
    }

    pub fn any_separation(&self) -> bool {
        self.separate_by_max_keys
            || self.separate_by_space
            || self.separate_by_time
            || self.separate_by_enter
    }

    pub fn full_screen(&self) -> bool {
        self.motion == Motion::FreeFloat || self.anchor_source == AnchorSource::Cursor
    }

    /// Up means away from the anchored edge, so a Top anchor drifts Down.
    pub fn effective_float_direction(&self) -> FloatDirection {
        let top = matches!(
            self.anchor,
            Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight
        );
        match (top, self.free_float_direction) {
            (true, FloatDirection::Up) => FloatDirection::Down,
            (_, direction) => direction,
        }
    }

    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("hyprstroke")
            .join("config.toml")
    }

    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        toml::from_str(&text).map_err(|source| ConfigError::Parse {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn load_or_default() -> Self {
        let path = Self::path();
        if !path.exists() {
            return Self::default();
        }
        match Self::load(&path) {
            Ok(config) => config,
            Err(err) => {
                eprintln!("hyprstroke: {err}; using defaults");
                Self::default()
            }
        }
    }

    pub fn save(path: &Path, config: &Self) -> Result<(), ConfigError> {
        let text =
            toml::to_string_pretty(config).map_err(|source| ConfigError::Serialize { source })?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent).map_err(|source| ConfigError::Write {
            path: parent.to_path_buf(),
            source,
        })?;
        let temp = parent.join(format!(".config.toml.{}.tmp", std::process::id()));
        std::fs::write(&temp, text).map_err(|source| ConfigError::Write {
            path: temp.clone(),
            source,
        })?;
        std::fs::rename(&temp, path).map_err(|source| ConfigError::Write {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Every key the `config` CLI accepts, in struct declaration order.
    pub fn keys() -> &'static [KeySpec] {
        KEYS
    }

    /// One key's effective value, as the `config` CLI prints it. `None` means
    /// an optional key is unset.
    pub fn get_key(&self, key: &str) -> Result<Option<String>, KeyError> {
        let spec = key_spec(key).ok_or_else(|| KeyError::unknown(key))?;
        let table = toml::Value::try_from(self)?;
        match lookup(&table, key) {
            Some(value) => Ok(Some(render_value(value))),
            None if matches!(spec.kind, KeyKind::MaybeFloat | KeyKind::MaybeInt) => Ok(None),
            None => Err(KeyError::Rejected {
                key: key.to_owned(),
                message: "missing from the serialized config".to_owned(),
            }),
        }
    }

    /// Sets one key from command-line text, validating it through the same
    /// TOML parser `config.toml` uses, and returns the updated config.
    pub fn set_key(&mut self, key: &str, raw: &str) -> Result<(), KeyError> {
        let spec = key_spec(key).ok_or_else(|| KeyError::unknown(key))?;
        let mut table = toml::Value::try_from(&*self)?;
        match parse_key_value(spec, raw)? {
            Parsed::Set(value) => insert_at(&mut table, key, value),
            Parsed::Remove => remove_at(&mut table, key),
        }
        *self = table
            .try_into()
            .map_err(|source: toml::de::Error| KeyError::Rejected {
                key: key.to_owned(),
                message: source.to_string(),
            })?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("cannot serialise config: {source}")]
    Serialize {
        #[source]
        source: toml::ser::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// The value shape of one config key, used by the `config` CLI to parse input
/// and to render it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Bool,
    Int,
    Float,
    Text,
    Choice(&'static [&'static str]),
    /// An optional numeric key; setting it to `unset` removes it.
    MaybeFloat,
    MaybeInt,
}

/// One entry of the config key registry.
#[derive(Debug, Clone, Copy)]
pub struct KeySpec {
    pub name: &'static str,
    pub kind: KeyKind,
}

const KEY_ORIENTATIONS: &[&str] = &["horizontal", "vertical"];
const OPACITY_MODES: &[&str] = &["static", "by_length", "by_time", "both"];
const FONT_FAMILIES: &[&str] = &["sans", "mono"];
const TEXT_ALIGNS: &[&str] = &["left", "center", "right"];
const COMBO_ORDERS: &[&str] = &["right", "left"];
const MOTIONS: &[&str] = &["anchored", "free_float"];
const FLOAT_DIRECTIONS: &[&str] = &["up", "down", "left", "right"];
const ANCHOR_SOURCES: &[&str] = &["screen", "cursor"];
const CURSOR_CORNERS: &[&str] = &["top_left", "top_right", "bottom_left", "bottom_right"];
const WORKSPACE_MODES: &[&str] = &["all", "follow_current", "specific"];

/// Every key in [`Config`] and [`Colors`], in struct declaration order.
/// `colors.<field>` names a field of the nested `[colors]` table.
pub const KEYS: &[KeySpec] = &[
    KeySpec {
        name: "anchor",
        kind: KeyKind::Choice(&ANCHORS),
    },
    KeySpec {
        name: "min_bubble_width",
        kind: KeyKind::MaybeFloat,
    },
    KeySpec {
        name: "opacity",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "key_orientation",
        kind: KeyKind::Choice(KEY_ORIENTATIONS),
    },
    KeySpec {
        name: "opacity_mode",
        kind: KeyKind::Choice(OPACITY_MODES),
    },
    KeySpec {
        name: "opacity_min",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "opacity_falloff",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "opacity_fade_ms",
        kind: KeyKind::MaybeInt,
    },
    KeySpec {
        name: "width",
        kind: KeyKind::MaybeFloat,
    },
    KeySpec {
        name: "height",
        kind: KeyKind::MaybeFloat,
    },
    KeySpec {
        name: "max_keys",
        kind: KeyKind::Int,
    },
    KeySpec {
        name: "key_lifetime_ms",
        kind: KeyKind::Int,
    },
    KeySpec {
        name: "font_size",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "font_weight",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "font_family",
        kind: KeyKind::Choice(FONT_FAMILIES),
    },
    KeySpec {
        name: "padding",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "gap",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "spacing",
        kind: KeyKind::MaybeFloat,
    },
    KeySpec {
        name: "radius",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "text_align",
        kind: KeyKind::Choice(TEXT_ALIGNS),
    },
    KeySpec {
        name: "show_modifiers",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "color_modifiers",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "descriptive_key_names",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "translate_shifted_keys",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "lowercase_unshifted_letters",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "separate_by_max_keys",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "separate_by_space",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "separate_by_time",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "separate_by_enter",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "space_hide_marker",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "enter_hide_marker",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "combine_chords",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "combine_require_modifier",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "chord_hold_ms",
        kind: KeyKind::Int,
    },
    KeySpec {
        name: "deduplicate_repeated_bubbles",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "dedupe_between_bubbles",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "dedupe_letters",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "separation_gap_ms",
        kind: KeyKind::Int,
    },
    KeySpec {
        name: "separation_size",
        kind: KeyKind::Int,
    },
    KeySpec {
        name: "separator",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "combo_order",
        kind: KeyKind::Choice(COMBO_ORDERS),
    },
    KeySpec {
        name: "simulation_reset_on_update",
        kind: KeyKind::Bool,
    },
    KeySpec {
        name: "motion",
        kind: KeyKind::Choice(MOTIONS),
    },
    KeySpec {
        name: "free_float_velocity",
        kind: KeyKind::Float,
    },
    KeySpec {
        name: "free_float_direction",
        kind: KeyKind::Choice(FLOAT_DIRECTIONS),
    },
    KeySpec {
        name: "anchor_source",
        kind: KeyKind::Choice(ANCHOR_SOURCES),
    },
    KeySpec {
        name: "cursor_anchor_corner",
        kind: KeyKind::Choice(CURSOR_CORNERS),
    },
    KeySpec {
        name: "workspace_mode",
        kind: KeyKind::Choice(WORKSPACE_MODES),
    },
    KeySpec {
        name: "workspace_id",
        kind: KeyKind::MaybeInt,
    },
    KeySpec {
        name: "colors.background",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "colors.foreground",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "colors.key_background",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "colors.key_foreground",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "colors.modifier_background",
        kind: KeyKind::Text,
    },
    KeySpec {
        name: "colors.modifier_foreground",
        kind: KeyKind::Text,
    },
];

pub fn key_spec(name: &str) -> Option<&'static KeySpec> {
    KEYS.iter().find(|spec| spec.name == name)
}

pub fn key_names() -> impl Iterator<Item = &'static str> {
    KEYS.iter().map(|spec| spec.name)
}

#[derive(Debug, Error)]
pub enum KeyError {
    #[error("unknown config key {key:?}; valid keys: {valid}")]
    Unknown { key: String, valid: String },
    #[error("{key}: expected {expected}, got {value:?}")]
    Invalid {
        key: String,
        expected: String,
        value: String,
    },
    #[error("{key}: expected one of {choices}, got {value:?}")]
    InvalidChoice {
        key: String,
        choices: String,
        value: String,
    },
    #[error("{key}: {message}")]
    Rejected { key: String, message: String },
    #[error("cannot serialise config: {0}")]
    Serialize(#[from] toml::ser::Error),
}

impl KeyError {
    fn unknown(key: &str) -> Self {
        Self::Unknown {
            key: key.to_owned(),
            valid: key_names().collect::<Vec<_>>().join(", "),
        }
    }
}

enum Parsed {
    Set(toml::Value),
    Remove,
}

fn unset(raw: &str) -> bool {
    matches!(raw, "unset" | "none" | "null")
}

fn finite_f32(number: f64) -> Option<f64> {
    (number.is_finite() && (number as f32).is_finite()).then_some(number)
}

fn text_value(raw: &str) -> String {
    match toml::from_str::<toml::Value>(&format!("v = {raw}")) {
        Ok(toml::Value::Table(mut table)) if table.len() == 1 => match table.remove("v") {
            Some(toml::Value::String(text)) => text,
            _ => raw.to_owned(),
        },
        _ => raw.to_owned(),
    }
}

fn parse_key_value(spec: &KeySpec, raw: &str) -> Result<Parsed, KeyError> {
    let key = spec.name;
    let invalid = |expected: &str| KeyError::Invalid {
        key: key.to_owned(),
        expected: expected.to_owned(),
        value: raw.to_owned(),
    };
    match spec.kind {
        KeyKind::Bool => raw
            .parse::<bool>()
            .map(|flag| Parsed::Set(toml::Value::Boolean(flag)))
            .map_err(|_| invalid("true or false")),
        KeyKind::Int => raw
            .parse::<i64>()
            .map(|number| Parsed::Set(toml::Value::Integer(number)))
            .map_err(|_| invalid("an integer")),
        KeyKind::Float => raw
            .parse::<f64>()
            .ok()
            .and_then(finite_f32)
            .map(|number| Parsed::Set(toml::Value::Float(number)))
            .ok_or_else(|| invalid("a number")),
        KeyKind::Text => Ok(Parsed::Set(toml::Value::String(text_value(raw)))),
        KeyKind::Choice(choices) => {
            if choices.contains(&raw) {
                Ok(Parsed::Set(toml::Value::String(raw.to_owned())))
            } else {
                Err(KeyError::InvalidChoice {
                    key: key.to_owned(),
                    choices: choices.join(" | "),
                    value: raw.to_owned(),
                })
            }
        }
        KeyKind::MaybeFloat => {
            if unset(raw) {
                Ok(Parsed::Remove)
            } else {
                raw.parse::<f64>()
                    .ok()
                    .and_then(finite_f32)
                    .map(|number| Parsed::Set(toml::Value::Float(number)))
                    .ok_or_else(|| invalid("a number or unset"))
            }
        }
        KeyKind::MaybeInt => {
            if unset(raw) {
                Ok(Parsed::Remove)
            } else {
                raw.parse::<i64>()
                    .map(|number| Parsed::Set(toml::Value::Integer(number)))
                    .map_err(|_| invalid("an integer or unset"))
            }
        }
    }
}

pub(crate) fn lookup<'a>(table: &'a toml::Value, key: &str) -> Option<&'a toml::Value> {
    let mut current = table;
    for part in key.split('.') {
        current = current.as_table()?.get(part)?;
    }
    Some(current)
}

fn insert_at(table: &mut toml::Value, key: &str, value: toml::Value) {
    let mut current = table;
    let mut parts = key.split('.').peekable();
    while let Some(part) = parts.next() {
        let map = current
            .as_table_mut()
            .expect("a serialized config is a table");
        if parts.peek().is_none() {
            map.insert(part.to_owned(), value);
            return;
        }
        current = map
            .entry(part.to_owned())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    }
}

fn remove_at(table: &mut toml::Value, key: &str) {
    let mut current = table;
    let mut parts = key.split('.').peekable();
    while let Some(part) = parts.next() {
        let Some(map) = current.as_table_mut() else {
            return;
        };
        if parts.peek().is_none() {
            map.remove(part);
            return;
        }
        let Some(next) = map.get_mut(part) else {
            return;
        };
        current = next;
    }
}

fn render_value(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => text.clone(),
        toml::Value::Float(number) => format_float(*number),
        toml::Value::Integer(number) => number.to_string(),
        toml::Value::Boolean(flag) => flag.to_string(),
        other => other.to_string(),
    }
}

/// Config floats are `f32`; print the shortest `f32` form with a decimal
/// point so the output parses back as a float rather than an integer.
pub(crate) fn format_float(number: f64) -> String {
    let short = number as f32;
    let text = short.to_string();
    if !short.is_finite() || text.contains(['.', 'e', 'E']) {
        text
    } else {
        format!("{text}.0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_apply_to_missing_fields() {
        let config: Config = toml::from_str("").unwrap();
        assert_eq!(config.max_keys, 8);
        assert_eq!(config.opacity, 1.0);
        assert_eq!(config.colors.key_background, "#2e2e2eff");
    }

    #[test]
    fn simulation_reset_on_update_defaults_off_and_round_trips() {
        let config: Config = toml::from_str("").unwrap();
        assert!(!config.simulation_reset_on_update);

        let config = Config {
            simulation_reset_on_update: true,
            ..Default::default()
        };
        let text = toml::to_string_pretty(&config).unwrap();
        let loaded: Config = toml::from_str(&text).unwrap();
        assert!(loaded.simulation_reset_on_update);
    }

    #[test]
    fn example_config_parses() {
        let text = include_str!("../config.example.toml");
        let config: Config = toml::from_str(text).unwrap();
        assert_eq!(config.anchor, Anchor::BottomCenter);
        assert_eq!(config.key_lifetime_ms, 1200);
    }

    #[test]
    fn unknown_keys_do_not_break_parsing() {
        let config: Config = toml::from_str("mode = \"bubble\"\nfrom_the_future = 3\n").unwrap();
        assert_eq!(config.max_keys, 8);
    }

    #[test]
    fn spacing_overrides_gap() {
        let config: Config = toml::from_str("gap = 6.0\nspacing = 9.0").unwrap();
        assert_eq!(config.gap(), 9.0);
    }

    #[test]
    fn opacity_config_round_trip() {
        let config = Config {
            key_orientation: KeyOrientation::Vertical,
            opacity_mode: OpacityMode::Both,
            opacity_min: 0.4,
            opacity_falloff: 2.0,
            opacity_fade_ms: Some(800),
            ..Default::default()
        };

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-opacity-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert_eq!(loaded.key_orientation, KeyOrientation::Vertical);
        assert_eq!(loaded.opacity_mode, OpacityMode::Both);
        assert_eq!(loaded.opacity_min, 0.4);
        assert_eq!(loaded.opacity_falloff, 2.0);
        assert_eq!(loaded.opacity_fade_ms, Some(800));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn saved_config_parses_back() {
        let config = Config {
            anchor: Anchor::TopRight,
            min_bubble_width: Some(180.0),
            opacity: 0.75,
            width: Some(540.0),
            ..Default::default()
        };

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-config-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert_eq!(loaded.anchor, Anchor::TopRight);
        assert_eq!(loaded.min_bubble_width, Some(180.0));
        assert_eq!(loaded.opacity, 0.75);
        assert_eq!(loaded.width, Some(540.0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn translate_shifted_keys_defaults_off_and_round_trips() {
        let config: Config = toml::from_str("mode = \"keystroke\"").unwrap();
        assert!(!config.translate_shifted_keys);
        let config: Config = toml::from_str("translate_shifted_keys = true").unwrap();
        assert!(config.translate_shifted_keys);
        let text = toml::to_string_pretty(&config).unwrap();
        let round: Config = toml::from_str(&text).unwrap();
        assert!(round.translate_shifted_keys);
    }

    #[test]
    fn lowercase_unshifted_letters_defaults_off_and_round_trips() {
        let config: Config = toml::from_str("mode = \"keystroke\"").unwrap();
        assert!(!config.lowercase_unshifted_letters);
        let config: Config = toml::from_str("lowercase_unshifted_letters = true").unwrap();
        assert!(config.lowercase_unshifted_letters);
        let text = toml::to_string_pretty(&config).unwrap();
        let round: Config = toml::from_str(&text).unwrap();
        assert!(round.lowercase_unshifted_letters);
    }

    #[test]
    fn new_mode_fields_default_when_missing() {
        let config: Config = toml::from_str("mode = \"keystroke\"").unwrap();
        assert!(!config.descriptive_key_names);
        assert!(!config.separate_by_max_keys);
        assert!(!config.separate_by_space);
        assert!(!config.separate_by_time);
        assert_eq!(config.separation_gap_ms, 250);
        assert_eq!(config.separation_size, 4);
        assert_eq!(config.separator, " ");
        assert_eq!(config.text_align, TextAlign::Center);
        assert_eq!(config.combo_order, ComboOrder::Right);
        assert_eq!(config.motion, Motion::Anchored);
        assert_eq!(config.free_float_velocity, 280.0);
        assert_eq!(config.free_float_direction, FloatDirection::Up);
        assert_eq!(config.anchor_source, AnchorSource::Screen);
        assert_eq!(config.cursor_anchor_corner, CursorCorner::BottomRight);
        assert_eq!(config.min_bubble_width, None);
        assert!(!config.separate_by_enter);
        assert_eq!(config.workspace_mode, WorkspaceMode::All);
        assert_eq!(config.workspace_id, None);
    }

    #[test]
    fn new_mode_fields_round_trip() {
        let config = Config {
            descriptive_key_names: true,
            separate_by_max_keys: true,
            separate_by_space: true,
            separate_by_time: false,
            separation_gap_ms: 500,
            separation_size: 6,
            separator: "·".to_owned(),
            text_align: TextAlign::Right,
            combo_order: ComboOrder::Left,
            motion: Motion::FreeFloat,
            free_float_velocity: 200.0,
            free_float_direction: FloatDirection::Left,
            anchor_source: AnchorSource::Cursor,
            cursor_anchor_corner: CursorCorner::TopLeft,
            ..Default::default()
        };

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-modes-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert!(loaded.descriptive_key_names);
        assert!(loaded.separate_by_max_keys);
        assert!(loaded.separate_by_space);
        assert!(!loaded.separate_by_time);
        assert_eq!(loaded.separation_gap_ms, 500);
        assert_eq!(loaded.separation_size, 6);
        assert_eq!(loaded.separator, "·");
        assert_eq!(loaded.text_align, TextAlign::Right);
        assert_eq!(loaded.combo_order, ComboOrder::Left);
        assert_eq!(loaded.motion, Motion::FreeFloat);
        assert_eq!(loaded.free_float_velocity, 200.0);
        assert_eq!(loaded.free_float_direction, FloatDirection::Left);
        assert_eq!(loaded.anchor_source, AnchorSource::Cursor);
        assert_eq!(loaded.cursor_anchor_corner, CursorCorner::TopLeft);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn legacy_separate_by_space_enables_the_space_toggle() {
        let config: Config =
            toml::from_str("mode = \"keystroke\"\nseparation = \"space\"\n").unwrap();
        assert!(!config.separate_by_max_keys);
        assert!(config.separate_by_space);
        assert!(!config.separate_by_time);
        assert!(config.any_separation());
    }

    #[test]
    fn legacy_separation_none_leaves_all_toggles_off() {
        let config: Config = toml::from_str("separation = \"none\"\n").unwrap();
        assert!(!config.separate_by_max_keys);
        assert!(!config.separate_by_space);
        assert!(!config.separate_by_time);
        assert!(!config.any_separation());
    }

    #[test]
    fn legacy_separate_by_time_enables_the_time_toggle() {
        let config: Config = toml::from_str("separation = \"time\"\n").unwrap();
        assert!(!config.separate_by_max_keys);
        assert!(!config.separate_by_space);
        assert!(config.separate_by_time);
    }

    #[test]
    fn legacy_separation_count_enables_the_max_keys_toggle() {
        let config: Config = toml::from_str("separation = \"count\"\n").unwrap();
        assert!(config.separate_by_max_keys);
        assert!(!config.separate_by_space);
        assert!(!config.separate_by_time);
    }

    #[test]
    fn legacy_alias_fills_toggles_that_are_not_explicitly_set() {
        let config: Config =
            toml::from_str("separation = \"space\"\nseparate_by_time = true\n").unwrap();
        assert!(
            config.separate_by_space,
            "legacy value must fill the unset toggle"
        );
        assert!(config.separate_by_time, "explicit value must be preserved");
        assert!(!config.separate_by_max_keys);
    }

    #[test]
    fn explicit_false_overrides_a_true_legacy_alias() {
        let config: Config =
            toml::from_str("separation = \"space\"\nseparate_by_space = false\n").unwrap();
        assert!(
            !config.separate_by_space,
            "explicit false must win over the alias"
        );
        assert!(!config.separate_by_max_keys);
        assert!(!config.separate_by_time);
        assert!(!config.any_separation());
    }

    #[test]
    fn absent_legacy_alias_leaves_the_new_field_defaults() {
        let config: Config = toml::from_str("mode = \"keystroke\"\n").unwrap();
        assert!(!config.separate_by_max_keys);
        assert!(!config.separate_by_space);
        assert!(!config.separate_by_time);
    }

    #[test]
    fn worst_case_width_is_a_config_only_upper_bound() {
        let mut config = Config {
            font_size: 20.0,
            padding: 10.0,
            ..Default::default()
        };
        assert_eq!(config.worst_case_bubble_width(), 240.0);
        config.font_size = 40.0;
        assert_eq!(config.worst_case_bubble_width(), 460.0);
    }

    #[test]
    fn text_align_and_combo_order_parse_from_snake_case() {
        let config: Config =
            toml::from_str("text_align = \"left\"\ncombo_order = \"left\"\n").unwrap();
        assert_eq!(config.text_align, TextAlign::Left);
        assert_eq!(config.combo_order, ComboOrder::Left);
    }

    #[test]
    fn effective_float_direction_flips_up_for_top_anchor() {
        let mut config = Config {
            free_float_direction: FloatDirection::Up,
            anchor: Anchor::TopLeft,
            ..Default::default()
        };
        assert_eq!(config.effective_float_direction(), FloatDirection::Down);
        config.anchor = Anchor::BottomLeft;
        assert_eq!(config.effective_float_direction(), FloatDirection::Up);
        config.free_float_direction = FloatDirection::Right;
        config.anchor = Anchor::TopLeft;
        assert_eq!(config.effective_float_direction(), FloatDirection::Right);
    }

    #[test]
    fn new_slice_fields_default_when_missing() {
        let config: Config = toml::from_str("mode = \"keystroke\"").unwrap();
        assert_eq!(config.min_bubble_width, None);
        assert!(!config.separate_by_enter);
        assert_eq!(config.workspace_mode, WorkspaceMode::All);
        assert_eq!(config.workspace_id, None);
    }

    #[test]
    fn new_slice_fields_round_trip() {
        let config = Config {
            min_bubble_width: Some(120.0),
            separate_by_enter: true,
            workspace_mode: WorkspaceMode::Specific,
            workspace_id: Some(-7),
            ..Default::default()
        };

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-slice-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert_eq!(loaded.min_bubble_width, Some(120.0));
        assert!(loaded.separate_by_enter);
        assert_eq!(loaded.workspace_mode, WorkspaceMode::Specific);
        assert_eq!(loaded.workspace_id, Some(-7));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn workspace_mode_parses_from_snake_case() {
        let all: Config = toml::from_str("workspace_mode = \"all\"").unwrap();
        assert_eq!(all.workspace_mode, WorkspaceMode::All);
        let follow: Config = toml::from_str("workspace_mode = \"follow_current\"").unwrap();
        assert_eq!(follow.workspace_mode, WorkspaceMode::FollowCurrent);
        let specific: Config = toml::from_str("workspace_mode = \"specific\"").unwrap();
        assert_eq!(specific.workspace_mode, WorkspaceMode::Specific);
    }

    #[test]
    fn legacy_offset_and_mode_keys_still_parse_as_noops() {
        let config: Config = toml::from_str(
            "offset_x = 12.0\noffset_y = -48.0\ncursor_offset = [3.0, 4.0]\nmode = \"bubble\"\n",
        )
        .unwrap();
        assert_eq!(config.anchor, Anchor::BottomCenter);
        assert_eq!(config.max_keys, 8);
    }

    #[test]
    fn removed_offset_fields_do_not_serialize() {
        let text = toml::to_string_pretty(&Config::default()).unwrap();
        for key in ["offset_x", "offset_y", "cursor_offset"] {
            assert!(!text.contains(key), "{key} is still serialized");
        }
    }

    #[test]
    fn separate_by_enter_counts_as_separation() {
        let config: Config = toml::from_str("separate_by_enter = true").unwrap();
        assert!(config.separate_by_enter);
        assert!(!config.separate_by_space);
        assert!(config.any_separation());
    }

    #[test]
    fn legacy_separate_by_enter_enables_the_enter_toggle() {
        let config: Config = toml::from_str("separation = \"enter\"").unwrap();
        assert!(config.separate_by_enter);
        assert!(config.any_separation());
    }

    #[test]
    fn marker_hide_flags_default_false_and_round_trip() {
        let config: Config =
            toml::from_str("separate_by_space = true\nseparate_by_enter = true").unwrap();
        assert!(!config.space_hide_marker);
        assert!(!config.enter_hide_marker);

        let config = Config {
            space_hide_marker: true,
            enter_hide_marker: true,
            ..Default::default()
        };
        let dir = std::env::temp_dir().join(format!("hyprstroke-marker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert!(loaded.space_hide_marker);
        assert!(loaded.enter_hide_marker);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn combine_chords_round_trip() {
        let mut config = Config::default();
        assert!(!config.combine_chords);
        config.combine_chords = true;

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-combine-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert!(loaded.combine_chords);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn chord_hold_ms_defaults_to_150_and_round_trips() {
        assert_eq!(Config::default().chord_hold_ms, 150);
        let legacy: Config = toml::from_str("mode = \"keystroke\"\n").unwrap();
        assert_eq!(legacy.chord_hold_ms, 150);

        let config = Config {
            chord_hold_ms: 400,
            ..Default::default()
        };
        let dir =
            std::env::temp_dir().join(format!("hyprstroke-chord-hold-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.chord_hold_ms, 400);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn combine_chords_defaults_to_false_when_absent() {
        let config: Config = toml::from_str("mode = \"keystroke\"\n").unwrap();
        assert!(!config.combine_chords);
    }

    #[test]
    fn deduplicate_repeated_bubbles_defaults_to_false() {
        assert!(!Config::default().deduplicate_repeated_bubbles);
        let config: Config = toml::from_str("mode = \"keystroke\"\n").unwrap();
        assert!(!config.deduplicate_repeated_bubbles);
    }

    #[test]
    fn deduplicate_repeated_bubbles_round_trip() {
        let mut config = Config::default();
        assert!(!config.deduplicate_repeated_bubbles);
        config.deduplicate_repeated_bubbles = true;

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-dedup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert!(loaded.deduplicate_repeated_bubbles);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn struct_fields(source: &str, name: &str) -> Vec<String> {
        let start = source
            .find(&format!("pub struct {name} {{"))
            .unwrap_or_else(|| panic!("no struct {name}"));
        let body = &source[start..];
        let end = body.find("\n}").unwrap();
        body[..end]
            .lines()
            .filter_map(|line| {
                let rest = line.trim().strip_prefix("pub ")?;
                rest.split_once(':')
                    .map(|(field, _)| field.trim().to_owned())
            })
            .collect()
    }

    #[test]
    fn every_config_field_has_a_key() {
        let source = include_str!("config.rs");
        let mut missing = Vec::new();
        for field in struct_fields(source, "Config") {
            if field != "colors" && key_spec(&field).is_none() {
                missing.push(field);
            }
        }
        for field in struct_fields(source, "Colors") {
            let key = format!("colors.{field}");
            if key_spec(&key).is_none() {
                missing.push(key);
            }
        }
        assert!(missing.is_empty(), "config keys missing: {missing:?}");
    }

    fn sample(spec: &KeySpec) -> &'static str {
        // 1.5 would clamp to 1.0 on load.
        if matches!(spec.name, "opacity" | "opacity_min") {
            return "0.5";
        }
        match spec.kind {
            KeyKind::Bool => "true",
            KeyKind::Int => "12",
            KeyKind::Float => "1.5",
            KeyKind::Text => "sample",
            KeyKind::Choice(choices) => choices[0],
            KeyKind::MaybeFloat => "2.5",
            KeyKind::MaybeInt => "9",
        }
    }

    #[test]
    fn every_key_round_trips_through_set_get_and_the_parser() {
        for spec in KEYS {
            let mut config = Config::default();
            config
                .set_key(spec.name, sample(spec))
                .unwrap_or_else(|err| panic!("{}: {err}", spec.name));
            let got = config
                .get_key(spec.name)
                .unwrap()
                .unwrap_or_else(|| panic!("{} is unset after set", spec.name));
            assert_eq!(got, sample(spec), "{} did not round-trip", spec.name);

            let text = toml::to_string_pretty(&config).unwrap();
            let loaded: Config = toml::from_str(&text).unwrap();
            assert_eq!(
                loaded.get_key(spec.name).unwrap().as_deref(),
                Some(sample(spec)),
                "{} did not survive save and load",
                spec.name
            );
        }
    }

    #[test]
    fn optional_keys_can_be_unset() {
        let mut config = Config {
            width: Some(480.0),
            spacing: Some(7.0),
            ..Default::default()
        };
        config.set_key("width", "unset").unwrap();
        config.set_key("spacing", "none").unwrap();
        assert_eq!(config.width, None);
        assert_eq!(config.spacing, None);
        assert_eq!(config.get_key("width").unwrap(), None);
        assert_eq!(config.get_key("spacing").unwrap(), None);
    }

    #[test]
    fn unknown_keys_name_the_valid_keys() {
        let err = Config::default().get_key("nope").unwrap_err();
        let text = err.to_string();
        assert!(text.contains("unknown config key \"nope\""), "{text}");
        assert!(text.contains("anchor"), "{text}");
        assert!(text.contains("colors.background"), "{text}");

        let mut config = Config::default();
        assert!(config.set_key("height ", "1.0").is_err());
    }

    #[test]
    fn invalid_choices_name_the_valid_values() {
        let mut config = Config::default();
        let text = config.set_key("anchor", "middle").unwrap_err().to_string();
        assert!(text.contains("top_left"), "{text}");
        assert!(text.contains("bottom_right"), "{text}");
    }

    #[test]
    fn out_of_range_values_are_rejected_by_the_parser() {
        let mut config = Config::default();
        assert!(config.set_key("max_keys", "-1").is_err());
        assert!(config.set_key("opacity", "not-a-number").is_err());
        assert!(config.set_key("workspace_mode", "everywhere").is_err());
        assert_eq!(
            config.max_keys, 8,
            "a rejected value must not change the config"
        );
    }

    #[test]
    fn set_key_sanitizes_finite_values_and_rejects_nonfinite() {
        let mut config = Config::default();
        config.set_key("font_size", "30").unwrap();
        config.set_key("opacity", "0.5").unwrap();
        config.set_key("width", "100").unwrap();
        assert_eq!(config.width, Some(100.0), "seeded width");
        assert!(
            config.set_key("font_size", "inf").is_err(),
            "font_size inf is rejected like other non-finite input"
        );
        assert_eq!(
            config.font_size, 30.0,
            "a rejected value must not change the config"
        );
        config.set_key("font_size", "-5").unwrap();
        assert_eq!(config.font_size, 20.0, "font_size -5 becomes the default");
        config.set_key("opacity", "2").unwrap();
        assert_eq!(config.opacity, 1.0, "opacity 2 clamps to 1");
        config.set_key("padding", "-5").unwrap();
        assert_eq!(config.padding, 0.0, "padding -5 becomes 0");
        config.set_key("width", "-5").unwrap();
        assert_eq!(config.width, None, "width -5 becomes unset");
    }

    #[test]
    fn floats_print_with_a_decimal_point_so_they_reparse_as_floats() {
        assert_eq!(format_float(20.0), "20.0");
        assert_eq!(format_float(0.3), "0.3");
        let mut config = Config::default();
        config.set_key("font_size", &format_float(20.0)).unwrap();
        assert_eq!(config.font_size, 20.0);
    }

    #[test]
    fn text_values_accept_quoted_toml_strings() {
        let mut config = Config::default();
        config.set_key("separator", "\"·\"").unwrap();
        assert_eq!(config.separator, "·");
        config.set_key("separator", "·").unwrap();
        assert_eq!(config.separator, "·");
    }
}
