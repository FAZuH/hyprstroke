use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;

use rune::Align;
use rune::AppSpec;
use rune::Color;
use rune::Cursor;
use rune::Cx;
use rune::Drag;
use rune::El;
use rune::Icon;
use rune::Phase;
use rune::ScrollSpec;
use rune::TextEdit;
use rune::TextStyle;
use rune::Tx;
use rune::WindowSpec;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;
use rune_kit::Button;
use rune_kit::ButtonVariant;
use rune_kit::ControlSize;
use rune_kit::Kit;
use rune_kit::Select;
use rune_kit::SelectAppearance;
use rune_kit::Switch;
use rune_kit::TextInput;
use rune_theme_opencode::icons as ic;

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
use crate::config::WorkspaceMode;
use crate::presets;

pub const SETTINGS_SIZE: (f32, f32) = (980.0, 760.0);
pub const MIN_SETTINGS_SIZE: (f32, f32) = (860.0, 560.0);

const GUTTER: f32 = 32.0;
const SECTION_GAP: f32 = 24.0;
const LABEL_GAP: f32 = 8.0;
const ROW_PX: f32 = 16.0;
const ROW_H: f32 = 48.0;
const ROW_H_DESCRIBED: f32 = 60.0;
const PANE_BOTTOM_PAD: f32 = 32.0;
const PRESET_ROW_H: f32 = 50.0;
const VALUE_COL_W: f32 = 88.0;
const UNIT_COL_W: f32 = 32.0;
const VALUE_CONTROL_H: f32 = 28.0;
const NAV_WIDTH: f32 = 220.0;
const NAV_ROW_H: f32 = 28.0;
const PANE_HEADER_H: f32 = 52.0;
const ICON_LEAD: f32 = 28.0;
const DESCRIPTION: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);
const FALLOFF_TICK: TextStyle = TextStyle::new(9.0, 500.0).lh(11.0);
const FALLOFF_PLOT_H: f32 = 150.0;
const FALLOFF_BODY_MAX_H: f32 = 440.0;
const FALLOFF_PLOT_W: f32 = 454.0;
const FALLOFF_SLIDER_W: f32 = 524.0;
const FALLOFF_Y_COL: f32 = 30.0;
const FALLOFF_CHART_GAP: f32 = 8.0;
const FALLOFF_CAP_W: f32 = 36.0;
const FALLOFF_CAP_H: f32 = 20.0;
const FALLOFF_SAMPLES: usize = 129;
const STATUS_INTERVAL: Duration = Duration::from_secs(2);
const SIM_CYCLE_SECS: f64 = 4.0;
const SIM_CADENCE: f64 = 10.0;
const SIM_PHRASE: &str = "lorem ipsum dolor sit amet";
const SIM_WIDGET_WINDOW: usize = 3;
const SIM_WINDOW_WINDOW: usize = 6;
const SIM_WIDTH: f32 = NAV_WIDTH - 16.0;
const SIM_HEIGHT: f32 = 100.0;
const SIM_HEADER_H: f32 = 26.0;
const SIM_EDGE_FADE_PX: f32 = 24.0;
const SIM_WIDGET_SURFACE: (f32, f32) = (SIM_WIDTH, SIM_HEIGHT - SIM_HEADER_H);
const SIM_WIDGET_SCALE: f32 = 0.4;
const SIM_WINDOW_SIZE: (f32, f32) = (360.0, 170.0);
const SIM_WINDOW_SURFACE: (f32, f32) = (SIM_WINDOW_SIZE.0 - 24.0, SIM_WINDOW_SIZE.1 - 48.0);
const SIM_WINDOW_SCALE: f32 = 1.0;
const SIM_WINDOW_MIN_SIZE: (f32, f32) = (340.0, 150.0);
const SIM_WINDOW_KEY: &str = "hyprstroke-simulation";
const SIM_CONFIG_INTERVAL: f64 = 0.25;
const SIM_ZOOM_MIN: f32 = 0.5;
const SIM_ZOOM_MAX: f32 = 2.5;
const SIM_ZOOM_STEP: f32 = 0.1;

const SYSTEMCTL: &str = "/usr/bin/systemctl";

/// User-local tool paths, resolved at runtime so the build is not tied to one
/// home directory. Each lookup can be overridden for non-standard installs.
fn user_bin(relative: &str, override_var: &str) -> String {
    if let Ok(path) = std::env::var(override_var) {
        return path;
    }
    dirs::home_dir()
        .unwrap_or_default()
        .join(relative)
        .display()
        .to_string()
}

fn bgrun_binary() -> String {
    user_bin(".cargo/bin/bgrun", "HYPRSTROKE_BGRUN")
}

fn client_binary() -> String {
    user_bin(".local/bin/hyprstroke", "HYPRSTROKE_CLIENT_BIN")
}

const ROOT_STATUS_ARGS: &[&str] = &["is-active", "hyprstroked"];
const CLIENT_STATUS_ARGS: &[&str] = &["--user", "is-active", "bgrun-hyprstroke.service"];
const START_ARGS: &[&str] = &["--user", "start", "bgrun-hyprstroke.service"];
const STOP_ARGS: &[&str] = &["--user", "stop", "bgrun-hyprstroke.service"];
const RESTART_ARGS: &[&str] = &["--user", "restart", "bgrun-hyprstroke.service"];

const TOP_BOTTOM: &[&str] = &["Top", "Bottom"];
const LEFT_CENTER_RIGHT: &[&str] = &["Left", "Center", "Right"];
const HORIZONTAL_VERTICAL: &[&str] = &["Horizontal", "Vertical"];
const SCREEN_CURSOR: &[&str] = &["Screen", "Cursor"];
const CURSOR_CORNERS: &[&str] = &["Top left", "Top right", "Bottom left", "Bottom right"];
const OPACITY_MODES: &[&str] = &["Static", "By length", "By time", "Both"];
const FONT_FAMILIES: &[&str] = &["Sans", "Mono"];
const SEPARATORS: &[&str] = &["Space", "Middle dot", "Bar", "None"];
const COMBO_ORDERS: &[&str] = &["Right", "Left"];
const MOTIONS: &[&str] = &["Anchored", "Free float"];
const DIRECTIONS: &[&str] = &["Up", "Down", "Left", "Right"];
const SPACE_SEPARATION_OPTIONS: &[&str] = &["Off", "Split, show ␣", "Split, hide ␣"];
const ENTER_SEPARATION_OPTIONS: &[&str] = &["Off", "Split, show ↵", "Split, hide ↵"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    General,
    Placement,
    Appearance,
    Behavior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    Motion,
    ConfigureFreeFloat,
    Numeric(&'static str),
    ChoiceSeparator,
    ChoiceComboOrder,
    Separation,
    CombineOptions,
    DedupOptions,
    Falloff,
    Colours,
}

#[derive(Debug, Clone, Copy)]
pub struct Simulation {
    pub playing: bool,
    pub reduced_motion: bool,
    pub elapsed: f64,
    pub cycle: u32,
    pub zoom: f32,
    pub last_config_check: Option<f64>,
    pub config_mtime: Option<SystemTime>,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            playing: true,
            reduced_motion: false,
            elapsed: 0.0,
            cycle: 0,
            zoom: 1.0,
            last_config_check: None,
            config_mtime: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAction {
    Start,
    Stop,
    Restart,
}

const PANES: [(Pane, &str); 4] = [
    (Pane::General, "General"),
    (Pane::Placement, "Placement"),
    (Pane::Appearance, "Appearance"),
    (Pane::Behavior, "Behavior"),
];

const SEARCH_ENTRIES: &[(Pane, &str, &str)] = &[
    (Pane::Placement, "vertical-edge", "Vertical edge"),
    (Pane::Placement, "horizontal-edge", "Horizontal alignment"),
    (Pane::Placement, "key-orientation", "Key orientation"),
    (Pane::Placement, "anchor-source", "Follow"),
    (Pane::Placement, "cursor-corner", "Cursor corner"),
    (Pane::Placement, "width", "Width"),
    (Pane::Placement, "height", "Height"),
    (Pane::Placement, "workspace-mode", "Show on"),
    (Pane::Placement, "workspace-id", "Workspace id"),
    (Pane::Appearance, "opacity", "Opacity"),
    (Pane::Appearance, "text-align", "Text alignment"),
    (Pane::Appearance, "font-size", "Font size"),
    (Pane::Appearance, "font-weight", "Font weight"),
    (Pane::Appearance, "font-family", "Font family"),
    (Pane::Appearance, "opacity-mode", "Opacity mode"),
    (Pane::Appearance, "opacity-min", "Minimum opacity"),
    (Pane::Appearance, "opacity-falloff", "Falloff"),
    (Pane::Appearance, "opacity-fade-ms", "Fade duration"),
    (Pane::Appearance, "min-bubble-width", "Minimum bubble width"),
    (Pane::Appearance, "radius", "Corner radius"),
    (Pane::Appearance, "gap", "Bubble gap"),
    (Pane::Appearance, "padding", "Bubble padding"),
    (Pane::Appearance, "colours", "Colours"),
    (Pane::Behavior, "show-modifiers", "Show modifiers"),
    (Pane::Behavior, "color-modifiers", "Color modifiers"),
    (Pane::Behavior, "key-lifetime", "Key lifetime"),
    (Pane::Behavior, "max-keys", "Maximum bubbles"),
    (Pane::Behavior, "descriptive-key-names", "Descriptive names"),
    (
        Pane::Behavior,
        "translate-shifted-keys",
        "Translate shifted keys",
    ),
    (
        Pane::Behavior,
        "lowercase-unshifted-letters",
        "Lowercase unshifted letters",
    ),
    (
        Pane::Behavior,
        "separate-by-max-keys",
        "Separate by key count",
    ),
    (Pane::Behavior, "separate-by-space", "Separate by Space"),
    (Pane::Behavior, "separate-by-time", "Separate by time gap"),
    (Pane::Behavior, "separate-by-enter", "Separate by Enter"),
    (Pane::Behavior, "combine-chords", "Combine chords"),
    (
        Pane::Behavior,
        "combine-require-modifier",
        "Begin with modifier",
    ),
    (Pane::Behavior, "chord-hold-ms", "Chord hold time"),
    (
        Pane::Behavior,
        "deduplicate-repeated-bubbles",
        "Deduplicate repeats",
    ),
    (Pane::Behavior, "dedupe-between-bubbles", "Between bubbles"),
    (Pane::Behavior, "dedupe-letters", "Letters"),
    (Pane::Behavior, "separation", "Separate by"),
    (Pane::Behavior, "separation-gap-ms", "Time gap"),
    (Pane::Behavior, "separation-size", "Keys per separation"),
    (Pane::Behavior, "separator", "Separator"),
    (Pane::Behavior, "combo-order", "Combo order"),
    (Pane::Behavior, "motion", "Mode"),
    (Pane::Behavior, "float-velocity", "Drift velocity"),
    (Pane::Behavior, "float-direction", "Drift direction"),
    (
        Pane::General,
        "simulation-reset-on-update",
        "Reset preview on config change",
    ),
];

#[derive(Clone, Copy)]
enum Preview {
    CornerRadius,
    Padding,
    FontSize,
    FontWeight,
    Alpha,
    Dimension,
    BubbleGap,
    KeyRow,
    Timeline,
    FloatOffset,
}

#[derive(Clone, Copy)]
struct NumericSpec {
    key: &'static str,
    label: &'static str,
    unit: &'static str,
    min: f32,
    max: f32,
    step: f32,
    decimals: usize,
    preview: Preview,
    get: fn(&Config) -> f32,
    set: fn(&mut Settings, f32),
    reset: fn(&mut Settings),
}

const NUMERIC_SPECS: &[NumericSpec] = &[
    NumericSpec {
        key: "width",
        label: "Width",
        unit: "px",
        min: 0.0,
        max: 1200.0,
        step: 10.0,
        decimals: 0,
        preview: Preview::Dimension,
        get: |c| c.width.unwrap_or(0.0),
        set: Settings::set_width,
        reset: |s| s.set_width(Config::default().width.unwrap_or(0.0)),
    },
    NumericSpec {
        key: "height",
        label: "Height",
        unit: "px",
        min: 0.0,
        max: 400.0,
        step: 2.0,
        decimals: 0,
        preview: Preview::Dimension,
        get: |c| c.height.unwrap_or(0.0),
        set: Settings::set_height,
        reset: |s| s.set_height(Config::default().height.unwrap_or(0.0)),
    },
    NumericSpec {
        key: "opacity",
        label: "Opacity",
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        preview: Preview::Alpha,
        get: |c| c.opacity * 100.0,
        set: |s, v| s.set_opacity(v / 100.0),
        reset: |s| s.set_opacity(Config::default().opacity),
    },
    NumericSpec {
        key: "font-size",
        label: "Font size",
        unit: "px",
        min: 10.0,
        max: 40.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::FontSize,
        get: |c| c.font_size,
        set: Settings::set_font_size,
        reset: |s| s.set_font_size(Config::default().font_size),
    },
    NumericSpec {
        key: "font-weight",
        label: "Font weight",
        unit: "",
        min: 300.0,
        max: 800.0,
        step: 50.0,
        decimals: 0,
        preview: Preview::FontWeight,
        get: |c| c.font_weight,
        set: Settings::set_font_weight,
        reset: |s| s.set_font_weight(Config::default().font_weight),
    },
    NumericSpec {
        key: "opacity-min",
        label: "Minimum opacity",
        unit: "%",
        min: 0.0,
        max: 100.0,
        step: 5.0,
        decimals: 0,
        preview: Preview::Alpha,
        get: |c| c.opacity_min * 100.0,
        set: |s, v| s.set_opacity_min(v / 100.0),
        reset: |s| s.set_opacity_min(Config::default().opacity_min),
    },
    NumericSpec {
        key: "opacity-falloff",
        label: "Falloff",
        unit: "",
        min: 0.0,
        max: 3.0,
        step: 0.1,
        decimals: 1,
        preview: Preview::Timeline,
        get: |c| c.opacity_falloff,
        set: Settings::set_opacity_falloff,
        reset: |s| s.set_opacity_falloff(Config::default().opacity_falloff),
    },
    NumericSpec {
        key: "opacity-fade-ms",
        label: "Fade duration",
        unit: "ms",
        min: 0.0,
        max: 5000.0,
        step: 100.0,
        decimals: 0,
        preview: Preview::Timeline,
        get: |c| c.opacity_fade_ms.unwrap_or(0) as f32,
        set: Settings::set_opacity_fade_ms,
        reset: |s| s.set_opacity_fade_ms(Config::default().opacity_fade_ms.unwrap_or(0) as f32),
    },
    NumericSpec {
        key: "min-bubble-width",
        label: "Minimum bubble width",
        unit: "px",
        min: 0.0,
        max: 400.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::Dimension,
        get: |c| c.min_bubble_width.unwrap_or(0.0),
        set: Settings::set_min_bubble_width,
        reset: |s| s.set_min_bubble_width(Config::default().min_bubble_width.unwrap_or(0.0)),
    },
    NumericSpec {
        key: "radius",
        label: "Corner radius",
        unit: "px",
        min: 0.0,
        max: 20.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::CornerRadius,
        get: |c| c.radius,
        set: Settings::set_radius,
        reset: |s| s.set_radius(Config::default().radius),
    },
    NumericSpec {
        key: "gap",
        label: "Bubble gap",
        unit: "px",
        min: 0.0,
        max: 32.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::BubbleGap,
        get: |c| c.gap(),
        set: Settings::set_gap,
        reset: |s| s.set_gap(Config::default().gap()),
    },
    NumericSpec {
        key: "padding",
        label: "Bubble padding",
        unit: "px",
        min: 0.0,
        max: 32.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::Padding,
        get: |c| c.padding,
        set: Settings::set_padding,
        reset: |s| s.set_padding(Config::default().padding),
    },
    NumericSpec {
        key: "key-lifetime",
        label: "Key lifetime",
        unit: "ms",
        min: 200.0,
        max: 5000.0,
        step: 100.0,
        decimals: 0,
        preview: Preview::Timeline,
        get: |c| c.key_lifetime_ms as f32,
        set: Settings::set_key_lifetime,
        reset: |s| s.set_key_lifetime(Config::default().key_lifetime_ms as f32),
    },
    NumericSpec {
        key: "max-keys",
        label: "Maximum bubbles",
        unit: "keys",
        min: 1.0,
        max: 24.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::KeyRow,
        get: |c| c.max_keys as f32,
        set: Settings::set_max_keys,
        reset: |s| s.set_max_keys(Config::default().max_keys as f32),
    },
    NumericSpec {
        key: "separation-gap-ms",
        label: "Time gap",
        unit: "ms",
        min: 0.0,
        max: 2000.0,
        step: 50.0,
        decimals: 0,
        preview: Preview::Timeline,
        get: |c| c.separation_gap_ms as f32,
        set: Settings::set_separation_gap_ms,
        reset: |s| s.set_separation_gap_ms(Config::default().separation_gap_ms as f32),
    },
    NumericSpec {
        key: "chord-hold-ms",
        label: "Chord hold time",
        unit: "ms",
        min: 0.0,
        max: 1000.0,
        step: 10.0,
        decimals: 0,
        preview: Preview::Timeline,
        get: |c| c.chord_hold_ms as f32,
        set: Settings::set_chord_hold_ms,
        reset: |s| s.set_chord_hold_ms(Config::default().chord_hold_ms as f32),
    },
    NumericSpec {
        key: "separation-size",
        label: "Keys per separation",
        unit: "keys",
        min: 1.0,
        max: 12.0,
        step: 1.0,
        decimals: 0,
        preview: Preview::KeyRow,
        get: |c| c.separation_size as f32,
        set: Settings::set_separation_size,
        reset: |s| s.set_separation_size(Config::default().separation_size as f32),
    },
    NumericSpec {
        key: "float-velocity",
        label: "Drift velocity",
        unit: "px/s",
        min: 0.0,
        max: 800.0,
        step: 20.0,
        decimals: 0,
        preview: Preview::FloatOffset,
        get: |c| c.free_float_velocity,
        set: Settings::set_float_velocity,
        reset: |s| s.set_float_velocity(Config::default().free_float_velocity),
    },
];

fn numeric_spec(key: &str) -> Option<&'static NumericSpec> {
    NUMERIC_SPECS.iter().find(|spec| spec.key == key)
}

fn format_numeric(value: f32, decimals: usize) -> String {
    if decimals == 0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn proto_state_from_str(value: &str) -> Option<(Pane, Option<DialogKind>)> {
    match value {
        "rows" => Some((Pane::Behavior, None)),
        "motion" => Some((Pane::Behavior, Some(DialogKind::Motion))),
        "separation" => Some((Pane::Behavior, None)),
        "freefloat" => Some((Pane::Behavior, Some(DialogKind::ConfigureFreeFloat))),
        "fontsize" | "numeric-fontsize" => {
            Some((Pane::Appearance, Some(DialogKind::Numeric("font-size"))))
        }
        "numeric-radius" => Some((Pane::Appearance, Some(DialogKind::Numeric("radius")))),
        "numeric-gap" => Some((Pane::Appearance, Some(DialogKind::Numeric("gap")))),
        "choice-combo" => Some((Pane::Behavior, Some(DialogKind::ChoiceComboOrder))),
        "simulation" | "simulation-dialog" | "simulation-widget" => Some((Pane::General, None)),
        "separate" | "separation-dialog" => Some((Pane::Behavior, Some(DialogKind::Separation))),
        "combine-options" => Some((Pane::Behavior, Some(DialogKind::CombineOptions))),
        "dedup-options" => Some((Pane::Behavior, Some(DialogKind::DedupOptions))),
        "dropdowns" | "show-on" => Some((Pane::Placement, None)),
        "falloff" => Some((Pane::Appearance, Some(DialogKind::Falloff))),
        "colours" => Some((Pane::Appearance, Some(DialogKind::Colours))),
        _ => None,
    }
}

fn config_matches_preset(config: &Config, preset: &presets::Preset) -> bool {
    match (
        toml::to_string_pretty(config),
        toml::to_string_pretty(&preset.config),
    ) {
        (Ok(current), Ok(candidate)) => current == candidate,
        _ => false,
    }
}

#[derive(Clone)]
struct WorkspaceOption {
    label: String,
    workspace_mode: WorkspaceMode,
    id: Option<i32>,
    custom: bool,
}

pub struct Settings {
    pub config: Config,
    pub pane: Pane,
    pub status: Option<String>,
    pub daemon_status: Option<String>,
    pub overlay_status: Option<String>,
    pub workspace_id_edit: TextEdit,
    workspace_options: Vec<WorkspaceOption>,
    pub search: TextEdit,
    pub numeric_edit: TextEdit,
    numeric_edits: HashMap<&'static str, TextEdit>,
    pub open_select: Option<&'static str>,
    pub simulation: Simulation,
    pub selected_builtin: usize,
    pub preset_name_edit: TextEdit,
    pub user_presets: Vec<String>,
    pub active_preset: Option<String>,
    pub highlighted_row: Option<String>,
    pub dialog: Option<DialogKind>,
    pub dialog_stack: Vec<DialogKind>,
    /// Dialog-local clock for the Falloff preview, restarted when it opens.
    pub falloff_elapsed: f64,
    /// Falloff plot samples, resampled only when the curve inputs change.
    falloff_plot: std::cell::RefCell<FalloffPlot>,
    /// The system motion preference as last seen by `view`, which the `poll`
    /// callback cannot read.
    falloff_motion: std::cell::Cell<bool>,
    last_status: Option<Instant>,
    pending_action: Option<ClientAction>,
}

impl Settings {
    pub fn new() -> Self {
        Self::from_config(Config::load_or_default())
    }

    pub fn from_config(config: Config) -> Self {
        let workspace_id = config
            .workspace_id
            .map(|id| id.to_string())
            .unwrap_or_default();
        let active_preset = presets::builtin()
            .iter()
            .find(|preset| config_matches_preset(&config, preset))
            .map(|preset| preset.name.to_owned());
        let mut state = Self {
            config,
            pane: Pane::General,
            status: None,
            daemon_status: None,
            overlay_status: None,
            workspace_id_edit: TextEdit::new(workspace_id),
            workspace_options: Vec::new(),
            search: TextEdit::new(String::new()),
            numeric_edit: TextEdit::new(String::new()),
            numeric_edits: HashMap::new(),
            open_select: None,
            simulation: Simulation::default(),
            selected_builtin: 0,
            preset_name_edit: TextEdit::new(String::new()),
            user_presets: presets::user_preset_names(),
            active_preset,
            highlighted_row: None,
            dialog: None,
            dialog_stack: Vec::new(),
            falloff_elapsed: 0.0,
            falloff_plot: std::cell::RefCell::new(FalloffPlot::new()),
            falloff_motion: std::cell::Cell::new(false),
            last_status: None,
            pending_action: None,
        };
        state.sync_numeric_edits();
        state.refresh_workspace_options();
        if let Ok(value) = std::env::var("HYPRSTROKE_PROTO")
            && value == "simulation-detached"
        {
            rune::open_window(WindowSpec::new(SIM_WINDOW_KEY, simulation_window_spec()));
        }
        if let Ok(value) = std::env::var("HYPRSTROKE_PROTO")
            && let Some((pane, dialog)) = proto_state_from_str(&value)
        {
            state.pane = pane;
            state.dialog = dialog;
            state.config.motion = Motion::FreeFloat;
            state.config.separate_by_max_keys = true;
            state.config.free_float_velocity = 120.0;
            state.config.font_size = 20.0;
            if value == "freefloat" {
                state.dialog_stack.push(DialogKind::Motion);
            }
            if value == "separation" {
                state.highlighted_row = Some("separation-section".to_owned());
            }
            if let Some(DialogKind::Numeric(key)) = state.dialog
                && let Some(spec) = numeric_spec(key)
            {
                state.numeric_edit =
                    TextEdit::new(format_numeric((spec.get)(&state.config), spec.decimals));
            }
        }
        state
    }

    pub fn set_vertical_edge(&mut self, top: bool) {
        self.config.anchor = anchor(top, horizontal_index(self.config.anchor));
    }

    pub fn set_horizontal_edge(&mut self, index: usize) {
        self.config.anchor = anchor(is_top(self.config.anchor), index.min(2));
    }

    pub fn set_min_bubble_width(&mut self, value: f32) {
        self.config.min_bubble_width = (value > 0.0).then_some(value);
    }

    pub fn set_width(&mut self, value: f32) {
        self.config.width = (value > 0.0).then_some(value);
    }

    pub fn set_height(&mut self, value: f32) {
        self.config.height = (value > 0.0).then_some(value);
    }

    pub fn set_key_orientation(&mut self, index: usize) {
        self.config.key_orientation = if index == 1 {
            KeyOrientation::Vertical
        } else {
            KeyOrientation::Horizontal
        };
    }

    pub fn set_opacity(&mut self, value: f32) {
        self.config.opacity = value;
    }

    pub fn set_opacity_mode(&mut self, index: usize) {
        self.config.opacity_mode = match index {
            1 => OpacityMode::ByLength,
            2 => OpacityMode::ByTime,
            3 => OpacityMode::Both,
            _ => OpacityMode::Static,
        };
    }

    pub fn set_opacity_min(&mut self, value: f32) {
        self.config.opacity_min = value;
    }

    pub fn set_opacity_falloff(&mut self, value: f32) {
        self.config.opacity_falloff = value;
    }

    /// Samples of the single-key curve for `cfg` at `size`, resampling only when the exponent,
    /// the mode or the plot size changed.
    fn falloff_samples(&self, cfg: &Config, size: (f32, f32)) -> std::cell::Ref<'_, FalloffPlot> {
        let key = FalloffPlotKey {
            falloff: cfg.opacity_falloff,
            mode: cfg.opacity_mode,
            size,
        };
        if self.falloff_plot.borrow().key != Some(key) {
            let life = falloff_life(cfg);
            let mut plot = self.falloff_plot.borrow_mut();
            plot.samples = (0..FALLOFF_SAMPLES)
                .map(|i| {
                    let age = life * i as f64 / (FALLOFF_SAMPLES - 1) as f64;
                    crate::view::bubble_alpha(cfg, 1, 0, age)
                })
                .collect();
            plot.key = Some(key);
            plot.builds += 1;
        }
        self.falloff_plot.borrow()
    }

    pub fn set_opacity_fade_ms(&mut self, value: f32) {
        self.config.opacity_fade_ms = (value > 0.0).then_some(value as u64);
    }

    pub fn set_font_size(&mut self, value: f32) {
        self.config.font_size = value;
    }

    pub fn set_font_weight(&mut self, value: f32) {
        self.config.font_weight = value;
    }

    pub fn set_font_family(&mut self, index: usize) {
        self.config.font_family = if index == 1 {
            FontFamily::Mono
        } else {
            FontFamily::Sans
        };
    }

    pub fn set_radius(&mut self, value: f32) {
        self.config.radius = value;
    }

    pub fn set_gap(&mut self, value: f32) {
        self.config.gap = value;
        self.config.spacing = None;
    }

    pub fn set_padding(&mut self, value: f32) {
        self.config.padding = value;
    }

    pub fn set_show_modifiers(&mut self, value: bool) {
        self.config.show_modifiers = value;
    }

    pub fn set_color_modifiers(&mut self, value: bool) {
        self.config.color_modifiers = value;
    }

    pub fn set_combine_require_modifier(&mut self, value: bool) {
        self.config.combine_require_modifier = value;
    }

    pub fn set_dedupe_between_bubbles(&mut self, value: bool) {
        self.config.dedupe_between_bubbles = value;
    }

    pub fn set_dedupe_letters(&mut self, value: bool) {
        self.config.dedupe_letters = value;
    }

    pub fn set_key_lifetime(&mut self, value: f32) {
        self.config.key_lifetime_ms = value as u64;
    }

    pub fn set_max_keys(&mut self, value: f32) {
        self.config.max_keys = value as usize;
    }

    pub fn set_descriptive_key_names(&mut self, value: bool) {
        self.config.descriptive_key_names = value;
    }

    pub fn set_translate_shifted_keys(&mut self, value: bool) {
        self.config.translate_shifted_keys = value;
    }

    pub fn set_lowercase_unshifted_letters(&mut self, value: bool) {
        self.config.lowercase_unshifted_letters = value;
    }

    pub fn set_separate_by_max_keys(&mut self, value: bool) {
        self.config.separate_by_max_keys = value;
    }

    pub fn set_space_separation(&mut self, index: usize) {
        self.config.separate_by_space = index > 0;
        self.config.space_hide_marker = index == 2;
    }

    pub fn set_separate_by_time(&mut self, value: bool) {
        self.config.separate_by_time = value;
    }

    pub fn set_enter_separation(&mut self, index: usize) {
        self.config.separate_by_enter = index > 0;
        self.config.enter_hide_marker = index == 2;
    }

    pub fn set_combine_chords(&mut self, value: bool) {
        self.config.combine_chords = value;
    }

    pub fn set_deduplicate_repeated_bubbles(&mut self, value: bool) {
        self.config.deduplicate_repeated_bubbles = value;
    }

    pub fn set_separation_gap_ms(&mut self, value: f32) {
        self.config.separation_gap_ms = value.max(0.0) as u64;
    }

    pub fn set_chord_hold_ms(&mut self, value: f32) {
        self.config.chord_hold_ms = value.max(0.0) as u64;
    }

    pub fn set_separation_size(&mut self, value: f32) {
        self.config.separation_size = value.max(1.0) as usize;
    }

    pub fn set_separator(&mut self, index: usize) {
        self.config.separator = match index {
            1 => "·",
            2 => " | ",
            3 => "",
            _ => " ",
        }
        .to_owned();
    }

    pub fn set_text_align(&mut self, index: usize) {
        self.config.text_align = match index {
            1 => TextAlign::Center,
            2 => TextAlign::Right,
            _ => TextAlign::Left,
        };
    }

    pub fn set_combo_order(&mut self, index: usize) {
        self.config.combo_order = if index == 1 {
            ComboOrder::Left
        } else {
            ComboOrder::Right
        };
    }

    pub fn set_simulation_reset_on_update(&mut self, value: bool) {
        self.config.simulation_reset_on_update = value;
    }

    pub fn set_motion(&mut self, index: usize) {
        self.config.motion = if index == 1 {
            Motion::FreeFloat
        } else {
            Motion::Anchored
        };
    }

    pub fn set_float_velocity(&mut self, value: f32) {
        self.config.free_float_velocity = value;
    }

    pub fn set_float_direction(&mut self, index: usize) {
        self.config.free_float_direction = match index {
            1 => FloatDirection::Down,
            2 => FloatDirection::Left,
            3 => FloatDirection::Right,
            _ => FloatDirection::Up,
        };
    }

    pub fn set_anchor_source(&mut self, index: usize) {
        self.config.anchor_source = if index == 1 {
            AnchorSource::Cursor
        } else {
            AnchorSource::Screen
        };
    }

    pub fn set_cursor_corner(&mut self, index: usize) {
        self.config.cursor_anchor_corner = match index {
            0 => CursorCorner::TopLeft,
            1 => CursorCorner::TopRight,
            2 => CursorCorner::BottomLeft,
            _ => CursorCorner::BottomRight,
        };
    }

    pub fn set_workspace_mode(&mut self, index: usize) {
        self.config.workspace_mode = match index {
            1 => WorkspaceMode::FollowCurrent,
            2 => WorkspaceMode::Specific,
            _ => WorkspaceMode::All,
        };
    }

    pub fn set_workspace_id(&mut self, value: Option<i32>) {
        self.config.workspace_id = value;
    }

    fn sync_numeric_edits(&mut self) {
        self.numeric_edits = NUMERIC_SPECS
            .iter()
            .map(|spec| {
                (
                    spec.key,
                    TextEdit::new(format_numeric((spec.get)(&self.config), spec.decimals)),
                )
            })
            .collect();
    }

    fn refresh_workspace_options(&mut self) {
        let mut options = vec![
            WorkspaceOption {
                label: "All".to_owned(),
                workspace_mode: WorkspaceMode::All,
                id: None,
                custom: false,
            },
            WorkspaceOption {
                label: "Follow current".to_owned(),
                workspace_mode: WorkspaceMode::FollowCurrent,
                id: None,
                custom: false,
            },
        ];
        for ws in hyprctl_workspaces() {
            let label = if ws.name.is_empty() {
                format!("Desktop: {}", ws.id)
            } else {
                format!("Desktop: {} · {}", ws.id, ws.name)
            };
            options.push(WorkspaceOption {
                label,
                workspace_mode: WorkspaceMode::Specific,
                id: Some(ws.id),
                custom: false,
            });
        }
        if self.config.workspace_mode == WorkspaceMode::Specific {
            let configured = self.config.workspace_id;
            if !options
                .iter()
                .any(|o| o.workspace_mode == WorkspaceMode::Specific && o.id == configured)
            {
                let label = configured
                    .map_or_else(|| "Custom ID".to_owned(), |id| format!("Desktop: {id}"));
                options.push(WorkspaceOption {
                    label,
                    workspace_mode: WorkspaceMode::Specific,
                    id: configured,
                    custom: false,
                });
            }
        }
        options.push(WorkspaceOption {
            label: "Custom ID".to_owned(),
            workspace_mode: WorkspaceMode::Specific,
            id: None,
            custom: true,
        });
        self.workspace_options = options;
    }

    fn workspace_value_label(&self) -> Option<String> {
        match self.config.workspace_mode {
            WorkspaceMode::All => Some("All".to_owned()),
            WorkspaceMode::FollowCurrent => Some("Follow current".to_owned()),
            WorkspaceMode::Specific => self
                .workspace_options
                .iter()
                .find(|o| {
                    !o.custom
                        && o.workspace_mode == WorkspaceMode::Specific
                        && o.id == self.config.workspace_id
                })
                .map(|o| o.label.clone()),
        }
    }

    fn apply_workspace_option(&mut self, index: usize) {
        let Some(option) = self.workspace_options.get(index).cloned() else {
            return;
        };
        self.config.workspace_mode = option.workspace_mode;
        if !option.custom {
            self.config.workspace_id = option.id;
            sync_workspace_id_edit(self);
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

struct NamedWorkspace {
    id: i32,
    name: String,
}

fn hyprctl_workspaces() -> Vec<NamedWorkspace> {
    let Ok(output) = Command::new("/usr/bin/hyprctl")
        .args(["workspaces", "-j"])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut result = Vec::new();
    for chunk in text.split('{').skip(1) {
        let id = chunk.split_once("\"id\":").and_then(|(_, rest)| {
            let value = rest.trim_start();
            let end = value
                .find(|c: char| !c.is_ascii_digit() && c != '-')
                .unwrap_or(value.len());
            value[..end].parse::<i32>().ok()
        });
        let name = chunk
            .split_once("\"name\":")
            .and_then(|(_, rest)| {
                let value = rest.trim_start().strip_prefix('"')?;
                let end = value.find('"')?;
                Some(value[..end].to_owned())
            })
            .unwrap_or_default();
        if let Some(id) = id {
            result.push(NamedWorkspace { id, name });
        }
    }
    result
}

fn set_vertical_edge_index(s: &mut Settings, index: usize) {
    s.set_vertical_edge(index == 0);
}

#[cfg(test)]
fn workspace_mode_index(ws_mode: WorkspaceMode) -> usize {
    match ws_mode {
        WorkspaceMode::All => 0,
        WorkspaceMode::FollowCurrent => 1,
        WorkspaceMode::Specific => 2,
    }
}

fn parse_workspace_id(text: &str) -> Option<i32> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse::<i32>().ok()
    }
}

pub fn save(settings: &mut Settings) {
    #[cfg(test)]
    {
        settings.status = Some("Saved".to_owned());
    }
    #[cfg(not(test))]
    {
        settings.status = match Config::save(&Config::path(), &settings.config) {
            Ok(()) => Some("Saved".to_owned()),
            Err(err) => Some(err.to_string()),
        };
    }
}

fn is_top(anchor: crate::config::Anchor) -> bool {
    use crate::config::Anchor::*;
    matches!(anchor, TopLeft | TopCenter | TopRight)
}

fn horizontal_index(anchor: crate::config::Anchor) -> usize {
    use crate::config::Anchor::*;
    match anchor {
        TopLeft | BottomLeft => 0,
        TopCenter | BottomCenter => 1,
        TopRight | BottomRight => 2,
    }
}

fn separator_index(separator: &str) -> usize {
    match separator {
        "·" => 1,
        " | " => 2,
        "" => 3,
        _ => 0,
    }
}

fn anchor(top: bool, horizontal: usize) -> crate::config::Anchor {
    use crate::config::Anchor::*;
    match (top, horizontal) {
        (true, 0) => TopLeft,
        (true, 1) => TopCenter,
        (true, 2) => TopRight,
        (false, 0) => BottomLeft,
        (false, 1) => BottomCenter,
        _ => BottomRight,
    }
}

fn needs_confirmation(action: ClientAction, pending: Option<ClientAction>) -> bool {
    action != ClientAction::Start && pending != Some(action)
}

fn action_label(action: ClientAction) -> &'static str {
    match action {
        ClientAction::Start => "start",
        ClientAction::Stop => "stop",
        ClientAction::Restart => "restart",
    }
}

fn client_action_spec(action: ClientAction) -> (&'static str, &'static [&'static str]) {
    match action {
        ClientAction::Start => (SYSTEMCTL, START_ARGS),
        ClientAction::Stop => (SYSTEMCTL, STOP_ARGS),
        ClientAction::Restart => (SYSTEMCTL, RESTART_ARGS),
    }
}

fn status_text(program: &str, args: &[&str]) -> String {
    match std::process::Command::new(program).args(args).output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            if text.is_empty() {
                "unknown".to_owned()
            } else {
                text
            }
        }
        Err(err) => err.to_string(),
    }
}

fn run_action(program: &str, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|err| err.to_string())?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        Ok(if text.is_empty() {
            "ok".to_owned()
        } else {
            text
        })
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if err.is_empty() {
            format!("exit {}", out.status)
        } else {
            err
        })
    }
}

pub fn poll(s: &mut Settings, _now: f64, tx: &mut Tx) -> bool {
    const SIM_FRAME: Duration = Duration::from_millis(16);
    let mut changed = false;
    if s.simulation.playing && !s.simulation.reduced_motion {
        s.simulation.elapsed += SIM_FRAME.as_secs_f64();
        if s.simulation.elapsed >= SIM_CYCLE_SECS {
            s.simulation.elapsed -= SIM_CYCLE_SECS;
            s.simulation.cycle = s.simulation.cycle.wrapping_add(1);
        }
        changed = true;
        tx.wake_after(SIM_FRAME);
    }
    if s.falloff_motion.get() {
        let life = falloff_life(&s.config);
        s.falloff_elapsed = (s.falloff_elapsed + SIM_FRAME.as_secs_f64()) % life;
        changed = true;
        tx.wake_after(SIM_FRAME);
    }
    let due = s
        .last_status
        .is_none_or(|at| at.elapsed() >= STATUS_INTERVAL);
    if !due {
        return changed;
    }
    s.last_status = Some(Instant::now());
    let root = status_text(SYSTEMCTL, ROOT_STATUS_ARGS);
    let client = status_text(SYSTEMCTL, CLIENT_STATUS_ARGS);
    let names = presets::user_preset_names();
    let presets_changed = names != s.user_presets;
    s.user_presets = names;
    let status_changed = s.daemon_status.as_deref() != Some(root.as_str())
        || s.overlay_status.as_deref() != Some(client.as_str())
        || presets_changed;
    s.daemon_status = Some(root);
    s.overlay_status = Some(client);
    if !s.simulation.playing || s.simulation.reduced_motion {
        tx.wake_after(STATUS_INTERVAL);
    }
    changed || status_changed
}

pub fn client_action(s: &mut Settings, action: ClientAction) {
    if needs_confirmation(action, s.pending_action) {
        s.pending_action = Some(action);
        s.status = Some(format!("Press {} again to confirm", action_label(action)));
        return;
    }
    s.pending_action = None;
    let (program, args) = client_action_spec(action);
    let result = run_action(program, args);
    let result = if action == ClientAction::Start && result.is_err() {
        let client = client_binary();
        let bgrun = bgrun_binary();
        run_action(&bgrun, &["add", "hyprstroke", "-r", "--", client.as_str()])
            .map(|_| "overlay re-added".to_owned())
    } else {
        result
    };
    s.status = Some(match result {
        Ok(detail) => format!("Overlay {} done: {detail}", action_label(action)),
        Err(err) => format!("Overlay {} failed: {err}", action_label(action)),
    });
}

#[derive(Clone, Copy)]
struct Paint<'a> {
    k: &'a Kit,
    hair: f32,
}

fn pane_title(pane: Pane) -> &'static str {
    match pane {
        Pane::General => "General",
        Pane::Placement => "Placement",
        Pane::Appearance => "Appearance",
        Pane::Behavior => "Behavior",
    }
}

pub fn view(s: &Settings, cx: &mut Cx<Settings>) -> El {
    let k = rune_theme_opencode::kit(cx.system_dark());
    let p = Paint {
        k,
        hair: 1.0 / cx.env().scale,
    };
    let reduced_motion = cx.system_reduced_motion();

    let mut nav = col()
        .key("nav")
        .w(NAV_WIDTH)
        .h_full()
        .gap(4.0)
        .pt(10.0)
        .pb(12.0)
        .pl(10.0)
        .pr(6.0)
        .fill(k.c.bg_deep);

    nav = nav.child(
        TextInput::new(&s.search)
            .placeholder("Search")
            .leading_icon(&ic::MAGNIFYING_GLASS)
            .width(Some(NAV_WIDTH - 16.0))
            .clear_button()
            .on_edit(|s: &mut Settings| &mut s.search)
            .on_change(|s: &mut Settings, _| {
                if s.search.text.is_empty() {
                    s.highlighted_row = None;
                }
            })
            .build(p.k)
            .key("settings-search"),
    );

    let query = s.search.text.trim().to_lowercase();
    if query.is_empty() {
        for (pane, label) in PANES {
            nav = nav.child(nav_item(p, pane, s.pane, label));
        }
    } else {
        let mut found = 0;
        for &(pane, key, label) in SEARCH_ENTRIES {
            if label.to_lowercase().contains(&query) {
                nav = nav.child(search_result(p, pane, key, label, found));
                found += 1;
            }
        }
        if found == 0 {
            nav = nav.child(
                text("No results")
                    .key("search-no-results")
                    .font(p.k.ty.ui)
                    .color(p.k.c.text_muted)
                    .px(6.0),
            );
        }
    }
    nav = nav.child(el().grow(1.0));
    nav = nav.child(simulation_widget(p, s, reduced_motion));

    let header = row()
        .key("pane-header")
        .h(PANE_HEADER_H)
        .px(GUTTER)
        .gap(8.0)
        .center_y()
        .child(
            text(pane_title(s.pane))
                .key("pane-title")
                .role("heading")
                .level(1)
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .shrink()
                .truncate(),
        );

    let (falloff_plot, falloff_slider) = if s.dialog == Some(DialogKind::Falloff) {
        (
            cx.layout_size("falloff-plot")
                .unwrap_or([FALLOFF_PLOT_W, FALLOFF_PLOT_H]),
            cx.layout_size("falloff-slider")
                .map_or(FALLOFF_SLIDER_W, |size| size[0]),
        )
    } else {
        ([FALLOFF_PLOT_W, FALLOFF_PLOT_H], FALLOFF_SLIDER_W)
    };
    let mut layers = dialog_overlays(p, s, reduced_motion, falloff_plot, falloff_slider);
    s.falloff_motion.set(
        s.dialog == Some(DialogKind::Falloff)
            && !reduced_motion
            && matches!(
                s.config.opacity_mode,
                OpacityMode::ByTime | OpacityMode::Both
            )
            && falloff_life(&s.config) > 0.0,
    );
    let content = match s.pane {
        Pane::General => general(p, s),
        Pane::Placement => placement(p, s, &mut layers),
        Pane::Appearance => appearance(p, s, &mut layers),
        Pane::Behavior => behavior(p, s, &mut layers),
    };

    rune_kit::root(
        col()
            .key("settings")
            .role("window")
            .w_full()
            .h_full()
            .fill(k.c.page)
            .child(
                row().key("body").grow(1.0).min_h(0.0).child(nav).child(
                    col()
                        .key("content-column")
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .mt(8.0)
                        .mr(8.0)
                        .mb(8.0)
                        .radius(k.radius.lg)
                        .fill(k.c.bg_base)
                        .border(p.hair, k.c.border_weak)
                        .padding(p.hair)
                        .clip_soft(0.0)
                        .child(header)
                        .child(
                            col()
                                .key("pane-scroll")
                                .grow(1.0)
                                .min_h(0.0)
                                .scroll(ScrollSpec {
                                    stick_bottom: false,
                                })
                                .px(GUTTER - ROW_PX)
                                .pb(0.0)
                                .gap(SECTION_GAP)
                                .child(
                                    col()
                                        .key("pane-content")
                                        .gap(0.0)
                                        .child(content)
                                        .child(el().key("pane-scroll-tail").h(PANE_BOTTOM_PAD)),
                                ),
                        ),
                ),
            ),
        layers,
    )
}

fn nav_item(p: Paint, pane: Pane, current: Pane, label: &'static str) -> El {
    let active = pane == current;
    row()
        .key(format!("nav-{label}"))
        .role("listitem")
        .label(label)
        .checked(active)
        .focusable(true)
        .h(NAV_ROW_H)
        .px(6.0)
        .gap(8.0)
        .center_y()
        .radius(p.k.radius.sm)
        .fill(if active {
            p.k.c.layer_02
        } else {
            Color::TRANSPARENT
        })
        .hover(p.k.c.hover)
        .on_press_tx(move |s: &mut Settings, tx: &mut Tx| {
            s.pane = pane;
            s.highlighted_row = None;
            tx.instant();
        })
        .child(
            icon(nav_icon(pane), 16.0)
                .key(format!("nav-icon-{label}"))
                .color(if active {
                    p.k.c.text_base
                } else {
                    p.k.c.text_muted
                }),
        )
        .child(
            text(label)
                .font(p.k.ty.ui)
                .color(if active {
                    p.k.c.text_base
                } else {
                    p.k.c.text_muted
                })
                .truncate(),
        )
}

fn nav_icon(pane: Pane) -> &'static Icon {
    match pane {
        Pane::General => &ic::SETTINGS_GEAR,
        Pane::Placement => &ic::MONITOR,
        Pane::Appearance => &ic::OUTLINE_SLIDERS,
        Pane::Behavior => &ic::KEYBOARD,
    }
}

fn search_result(
    p: Paint,
    pane: Pane,
    row_key: &'static str,
    label: &'static str,
    ordinal: usize,
) -> El {
    row()
        .key(format!("search-result-{ordinal}"))
        .role("listitem")
        .label(label)
        .focusable(true)
        .h(NAV_ROW_H)
        .px(6.0)
        .gap(8.0)
        .center_y()
        .radius(p.k.radius.sm)
        .hover(p.k.c.hover)
        .on_press_tx(move |s: &mut Settings, tx: &mut Tx| {
            s.pane = pane;
            s.search.clear();
            s.highlighted_row = Some(row_key.to_string());
            tx.scroll_into_view_in("pane-scroll", row_key);
            tx.focus(row_key, true);
        })
        .child(
            text(label)
                .font(p.k.ty.ui)
                .color(p.k.c.text_base)
                .truncate(),
        )
        .child(
            text(pane_title(pane))
                .font(p.k.ty.small)
                .color(p.k.c.text_faint)
                .shrink(),
        )
}

fn placement(p: Paint, s: &Settings, layers: &mut Vec<El>) -> El {
    let cfg = &s.config;
    let workspace_labels: Vec<String> = s
        .workspace_options
        .iter()
        .map(|option| option.label.clone())
        .collect();
    let workspace_value = s.workspace_value_label();
    let workspace_control = Select::new("workspace-mode", &workspace_labels)
        .appearance(SelectAppearance::Inline)
        .current(workspace_value.as_deref())
        .label("Show on")
        .open(s.open_select == Some("workspace-mode"))
        .on_toggle(|st: &mut Settings| {
            st.refresh_workspace_options();
            st.open_select = if st.open_select == Some("workspace-mode") {
                None
            } else {
                Some("workspace-mode")
            };
        })
        .on_close(|st: &mut Settings| st.open_select = None)
        .on_choose(|st: &mut Settings, chosen: &str, _: &mut Tx| {
            if let Some(index) = st
                .workspace_options
                .iter()
                .position(|option| option.label == chosen)
            {
                st.apply_workspace_option(index);
                save(st);
            }
            st.open_select = None;
        })
        .build(p.k, layers);
    col()
        .key("placement")
        .gap(SECTION_GAP)
        .child(section(
            p,
            "anchor",
            "Screen anchor",
            vec![
                select_row(
                    p,
                    s,
                    &ic::MONITOR,
                    "vertical-edge",
                    "Vertical edge",
                    Some("Which screen edge the overlay sits on"),
                    TOP_BOTTOM,
                    usize::from(!is_top(cfg.anchor)),
                    set_vertical_edge_index,
                    layers,
                ),
                select_row(
                    p,
                    s,
                    &ic::MONITOR,
                    "horizontal-edge",
                    "Horizontal alignment",
                    Some("Where the overlay sits along that edge"),
                    LEFT_CENTER_RIGHT,
                    horizontal_index(cfg.anchor),
                    Settings::set_horizontal_edge,
                    layers,
                ),
                select_row(
                    p,
                    s,
                    &ic::MONITOR,
                    "key-orientation",
                    "Key orientation",
                    Some("How keys are arranged in a bubble"),
                    HORIZONTAL_VERTICAL,
                    usize::from(cfg.key_orientation == KeyOrientation::Vertical),
                    Settings::set_key_orientation,
                    layers,
                ),
            ],
        ))
        .child(section(
            p,
            "anchor-source",
            "Anchor source",
            vec![
                select_row(
                    p,
                    s,
                    &ic::OUTLINE_GLOBE,
                    "anchor-source",
                    "Follow",
                    Some("What the overlay position is relative to"),
                    SCREEN_CURSOR,
                    usize::from(cfg.anchor_source == AnchorSource::Cursor),
                    Settings::set_anchor_source,
                    layers,
                ),
                select_row(
                    p,
                    s,
                    &ic::OUTLINE_GLOBE,
                    "cursor-corner",
                    "Cursor corner",
                    Some("Corner the overlay follows near the pointer"),
                    CURSOR_CORNERS,
                    match cfg.cursor_anchor_corner {
                        CursorCorner::TopLeft => 0,
                        CursorCorner::TopRight => 1,
                        CursorCorner::BottomLeft => 2,
                        CursorCorner::BottomRight => 3,
                    },
                    Settings::set_cursor_corner,
                    layers,
                ),
            ],
        ))
        .child(section(
            p,
            "surface-size",
            "Surface size",
            vec![
                numeric_row(p, s, &ic::OUTLINE_EXPAND, "width", None),
                numeric_row(p, s, &ic::OUTLINE_EXPAND, "height", None),
            ],
        ))
        .child(section(
            p,
            "workspace",
            "Workspace",
            vec![
                setting_row(
                    p,
                    s,
                    &ic::WORKSPACE,
                    "workspace-mode",
                    "Show on",
                    Some("Workspace visibility"),
                    workspace_control,
                ),
                setting_row(
                    p,
                    s,
                    &ic::WORKSPACE,
                    "workspace-id",
                    "Workspace id",
                    Some("Hyprland workspace number"),
                    TextInput::new(&s.workspace_id_edit)
                        .placeholder("none")
                        .width(Some(150.0))
                        .on_edit(|st: &mut Settings| &mut st.workspace_id_edit)
                        .on_change(|st: &mut Settings, _| {
                            st.set_workspace_id(parse_workspace_id(&st.workspace_id_edit.text));
                            save(st);
                        })
                        .build(p.k)
                        .key("workspace-id"),
                ),
            ],
        ))
}

fn appearance(p: Paint, s: &Settings, layers: &mut Vec<El>) -> El {
    let cfg = &s.config;
    col()
        .key("appearance")
        .gap(SECTION_GAP)
        .child(section(
            p,
            "bubbles",
            "Bubbles",
            vec![
                numeric_row(p, s, &ic::BUBBLE_5, "opacity", None),
                select_row(
                    p,
                    s,
                    &ic::BUBBLE_5,
                    "text-align",
                    "Text alignment",
                    Some("Where text sits inside a bubble"),
                    LEFT_CENTER_RIGHT,
                    match cfg.text_align {
                        TextAlign::Left => 0,
                        TextAlign::Center => 1,
                        TextAlign::Right => 2,
                    },
                    Settings::set_text_align,
                    layers,
                ),
                numeric_row(p, s, &ic::BUBBLE_5, "font-size", None),
                numeric_row(p, s, &ic::BUBBLE_5, "font-weight", None),
                select_row(
                    p,
                    s,
                    &ic::BUBBLE_5,
                    "font-family",
                    "Font family",
                    Some("Proportional or monospaced font"),
                    FONT_FAMILIES,
                    usize::from(cfg.font_family == FontFamily::Mono),
                    Settings::set_font_family,
                    layers,
                ),
            ],
        ))
        .child(section(
            p,
            "fade",
            "Fade",
            vec![
                select_row(
                    p,
                    s,
                    &ic::WAVEFORM,
                    "opacity-mode",
                    "Opacity mode",
                    Some("How bubble opacity is chosen"),
                    OPACITY_MODES,
                    match cfg.opacity_mode {
                        OpacityMode::Static => 0,
                        OpacityMode::ByLength => 1,
                        OpacityMode::ByTime => 2,
                        OpacityMode::Both => 3,
                    },
                    Settings::set_opacity_mode,
                    layers,
                ),
                numeric_row(
                    p,
                    s,
                    &ic::WAVEFORM,
                    "opacity-min",
                    Some("Lowest opacity a fading bubble reaches"),
                ),
                dialog_row(
                    p,
                    s,
                    &ic::WAVEFORM,
                    "opacity-falloff",
                    "Falloff",
                    Some("Curve shape of the opacity fade"),
                    (cfg.opacity_mode == OpacityMode::Static)
                        .then_some("Requires \"Opacity mode\" to follow time or length"),
                    format_numeric(cfg.opacity_falloff, 1),
                    DialogKind::Falloff,
                ),
                numeric_row(
                    p,
                    s,
                    &ic::WAVEFORM,
                    "opacity-fade-ms",
                    Some("Time a bubble takes to fade"),
                ),
            ],
        ))
        .child(section(
            p,
            "spacing",
            "Spacing",
            vec![
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_SLIDERS,
                    "min-bubble-width",
                    Some("Smallest width for a bubble"),
                ),
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_SLIDERS,
                    "radius",
                    Some("Roundness of bubble corners"),
                ),
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_SLIDERS,
                    "gap",
                    Some("Space between bubbles"),
                ),
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_SLIDERS,
                    "padding",
                    Some("Space inside a bubble"),
                ),
            ],
        ))
        .child(section(
            p,
            "palette",
            "Palette",
            vec![dialog_row(
                p,
                s,
                &ic::APPEARANCE,
                "colours",
                "Colours",
                Some("Bubble and key colours"),
                None,
                "6 colours".to_owned(),
                DialogKind::Colours,
            )],
        ))
}

fn behavior(p: Paint, s: &Settings, layers: &mut Vec<El>) -> El {
    let cfg = &s.config;
    let separations = [
        cfg.separate_by_max_keys,
        cfg.separate_by_space,
        cfg.separate_by_time,
        cfg.separate_by_enter,
    ]
    .iter()
    .filter(|active| **active)
    .count();
    let separation_summary = if separations == 0 {
        "None".to_owned()
    } else {
        format!("{separations} active")
    };
    col()
        .key("behavior")
        .gap(SECTION_GAP)
        .child(section(
            p,
            "display",
            "Display",
            vec![
                switch_row(
                    p,
                    s,
                    &ic::EYE,
                    "show-modifiers",
                    "Show modifiers",
                    Some("Modifier keys"),
                    |_| true,
                    None,
                    |s| s.config.show_modifiers,
                    Settings::set_show_modifiers,
                ),
                switch_row(
                    p,
                    s,
                    &ic::EYE,
                    "color-modifiers",
                    "Color modifiers",
                    Some("Modifier key colors"),
                    |s| s.config.show_modifiers,
                    Some("Show modifiers"),
                    |s| s.config.color_modifiers,
                    Settings::set_color_modifiers,
                ),
            ],
        ))
        .child(section(
            p,
            "timing",
            "Timing",
            vec![
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_ROTATE_CLOCKWISE,
                    "key-lifetime",
                    Some("How long a bubble stays on screen"),
                ),
                numeric_row(p, s, &ic::OUTLINE_ROTATE_CLOCKWISE, "max-keys", None),
            ],
        ))
        .child(section(
            p,
            "key-labels",
            "Key labels",
            vec![
                switch_row(
                    p,
                    s,
                    &ic::KEYBOARD,
                    "descriptive-key-names",
                    "Descriptive names",
                    Some("Key label style"),
                    |_| true,
                    None,
                    |s| s.config.descriptive_key_names,
                    Settings::set_descriptive_key_names,
                ),
                switch_row(
                    p,
                    s,
                    &ic::KEYBOARD,
                    "translate-shifted-keys",
                    "Translate shifted keys",
                    Some("Show symbols typed with Shift"),
                    |_| true,
                    None,
                    |s| s.config.translate_shifted_keys,
                    Settings::set_translate_shifted_keys,
                ),
                switch_row(
                    p,
                    s,
                    &ic::KEYBOARD,
                    "lowercase-unshifted-letters",
                    "Lowercase unshifted letters",
                    Some("Lowercase letters without Shift"),
                    |s| s.config.combine_chords,
                    Some("Combine chords"),
                    |s| s.config.lowercase_unshifted_letters,
                    Settings::set_lowercase_unshifted_letters,
                ),
            ],
        ))
        .child(section(
            p,
            "separation-section",
            "Separation",
            vec![
                switch_configure_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "combine-chords",
                    "Combine chords",
                    Some("Merge overlapping keys into one bubble"),
                    |s| s.config.combine_chords,
                    Settings::set_combine_chords,
                    DialogKind::CombineOptions,
                ),
                switch_configure_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "deduplicate-repeated-bubbles",
                    "Deduplicate repeats",
                    Some("Collapse repeated bubbles into a count"),
                    |s| s.config.deduplicate_repeated_bubbles,
                    Settings::set_deduplicate_repeated_bubbles,
                    DialogKind::DedupOptions,
                ),
                dialog_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separation",
                    "Separate by",
                    Some("Rules that start a new bubble"),
                    None,
                    separation_summary,
                    DialogKind::Separation,
                ),
            ],
        ))
        .child(section(
            p,
            "combos-section",
            "Combos",
            vec![
                select_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "combo-order",
                    "Combo order",
                    Some("Where new characters go in a chord"),
                    COMBO_ORDERS,
                    usize::from(cfg.combo_order == ComboOrder::Left),
                    Settings::set_combo_order,
                    layers,
                ),
                select_row_state(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separator",
                    "Separator",
                    Some("Character between keys in a bubble"),
                    SEPARATORS,
                    separator_index(&cfg.separator),
                    Settings::set_separator,
                    layers,
                    cfg.any_separation(),
                    Some("Separate by"),
                ),
                numeric_row_state(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separation-gap-ms",
                    Some("Idle time before a new bubble"),
                    |s| s.config.separate_by_time,
                    Some("Separate by time gap"),
                ),
                numeric_row_state(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separation-size",
                    Some("Keys before a new bubble"),
                    |s| s.config.separate_by_max_keys,
                    Some("Separate by key count"),
                ),
            ],
        ))
        .child(section(
            p,
            "motion",
            "Motion",
            vec![
                select_row(
                    p,
                    s,
                    &ic::OUTLINE_STEER,
                    "motion",
                    "Motion",
                    Some("How keys move on screen"),
                    MOTIONS,
                    usize::from(cfg.motion == Motion::FreeFloat),
                    Settings::set_motion,
                    layers,
                ),
                numeric_row(
                    p,
                    s,
                    &ic::OUTLINE_STEER,
                    "float-velocity",
                    Some("How fast free-floating keys move"),
                ),
                select_row(
                    p,
                    s,
                    &ic::OUTLINE_STEER,
                    "float-direction",
                    "Drift direction",
                    Some("Direction free-floating keys drift"),
                    DIRECTIONS,
                    match cfg.free_float_direction {
                        FloatDirection::Up => 0,
                        FloatDirection::Down => 1,
                        FloatDirection::Left => 2,
                        FloatDirection::Right => 3,
                    },
                    Settings::set_float_direction,
                    layers,
                ),
            ],
        ))
}

fn client_button(p: Paint, s: &Settings, action: ClientAction, label: &'static str) -> El {
    let pending = s.pending_action == Some(action);
    let caption = if pending {
        format!("Confirm {label}")
    } else {
        label.to_owned()
    };
    Button::new(caption)
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Regular)
        .on_press(move |s: &mut Settings| client_action(s, action))
        .build(p.k)
        .key(format!("overlay-{}", action_label(action)))
}

fn status_row(
    p: Paint,
    key: &str,
    label: &'static str,
    status: Option<&str>,
    action: Option<El>,
) -> El {
    let active = status == Some("active");
    let hint = match status {
        Some("active") => "Running",
        Some(_) => "Not running",
        None => "Checking",
    };
    let mut out = row()
        .key(key)
        .min_h(ROW_H_DESCRIBED)
        .px(ROW_PX)
        .py(8.0)
        .gap(12.0)
        .center_y()
        .child(
            el().key(format!("{key}-dot"))
                .size(8.0, 8.0)
                .radius(4.0)
                .fill(if active {
                    p.k.c.success.fg
                } else {
                    p.k.c.text_muted
                })
                .a11y_hidden(),
        )
        .child(
            col()
                .key("copy")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(label)
                        .key(format!("{key}-title"))
                        .font(p.k.ty.ui_medium)
                        .color(p.k.c.text_base),
                )
                .child(
                    text(hint)
                        .key(format!("{key}-hint"))
                        .font(DESCRIPTION)
                        .color(p.k.c.text_muted)
                        .wrap(),
                ),
        );
    if let Some(action) = action {
        out = out.child(action);
    }
    out
}

fn overlay_actions(p: Paint, s: &Settings) -> El {
    let active = s.overlay_status.as_deref() == Some("active");
    row()
        .key("overlay-actions")
        .gap(8.0)
        .center_y()
        .shrink()
        .child(if active {
            client_button(p, s, ClientAction::Stop, "Stop")
        } else {
            client_button(p, s, ClientAction::Start, "Start")
        })
        .child(client_button(p, s, ClientAction::Restart, "Restart"))
}

fn status_notes(p: Paint, s: &Settings) -> Option<El> {
    let note = s.status.as_deref().filter(|note| !note.is_empty())?;
    Some(
        text(note)
            .key("status-note")
            .font(p.k.ty.small)
            .color(p.k.c.text_faint)
            .px(ROW_PX)
            .py(6.0)
            .truncate(),
    )
}

fn sync_workspace_id_edit(s: &mut Settings) {
    s.workspace_id_edit = TextEdit::new(
        s.config
            .workspace_id
            .map(|id| id.to_string())
            .unwrap_or_default(),
    );
}

fn install_config(s: &mut Settings, config: Config) {
    s.config = config;
    sync_workspace_id_edit(s);
    s.sync_numeric_edits();
    s.refresh_workspace_options();
}

fn apply_builtin_to_settings(s: &mut Settings) -> &'static str {
    let preset = &presets::builtin()[s.selected_builtin];
    install_config(s, preset.config.clone());
    s.active_preset = Some(preset.name.to_owned());
    preset.name
}

fn apply_builtin_preset(s: &mut Settings) {
    let name = apply_builtin_to_settings(s);
    save(s);
    let saved = s.status.take().unwrap_or_default();
    s.status = Some(format!("Applied {name} preset. {saved}"));
}

fn save_user_preset_action(s: &mut Settings) {
    let name = s.preset_name_edit.text.trim().to_owned();
    s.status = Some(match presets::save_user_preset(&name, &s.config) {
        Ok(()) => {
            s.user_presets = presets::user_preset_names();
            format!("Saved preset {name}")
        }
        Err(err) => err.to_string(),
    });
}

fn apply_user_preset(s: &mut Settings, name: &str) {
    match presets::load_user_preset(name) {
        Ok(config) => {
            install_config(s, config);
            s.active_preset = Some(name.to_owned());
            save(s);
            let saved = s.status.take().unwrap_or_default();
            s.status = Some(format!("Applied preset {name}. {saved}"));
        }
        Err(err) => s.status = Some(err.to_string()),
    }
}

fn preset_pill(p: Paint, key: &str, label: &'static str, accent: bool) -> El {
    let (fill, border, ink) = if accent {
        (p.k.c.info.bg, p.k.c.info.border, p.k.c.info.fg)
    } else {
        (p.k.c.layer_02, p.k.c.border_base, p.k.c.text_muted)
    };
    row()
        .key(key)
        .role("status")
        .label(label)
        .h(18.0)
        .px(6.0)
        .gap(4.0)
        .center()
        .radius(p.k.radius.xs)
        .fill(fill)
        .border(0.5, border)
        .child(
            text(label)
                .key("label")
                .font(p.k.ty.small_medium.lh(12.0))
                .color(ink),
        )
}

#[allow(clippy::too_many_arguments)] // declarative row builder; a params struct would only relocate the list
fn preset_row(
    p: Paint,
    key: String,
    index: usize,
    title: &str,
    detail: &str,
    active_pill: Option<El>,
    pill: El,
    delete: Option<El>,
    press: impl Fn(&mut Settings) + 'static,
) -> El {
    let badge = row()
        .key("number")
        .size(20.0, 20.0)
        .center()
        .radius(10.0)
        .fill(p.k.c.layer_02)
        .child(
            text((index + 1).to_string())
                .key("digit")
                .font(p.k.ty.small_medium)
                .color(p.k.c.text_muted),
        );
    let row = row()
        .key(key)
        .h(PRESET_ROW_H)
        .px(ROW_PX)
        .gap(12.0)
        .center_y()
        .label(title.to_owned())
        .hover(p.k.alpha(p.k.c.text_base, 0.05))
        .cursor(Cursor::Pointer)
        .hover_group()
        .on_press(press)
        .child(badge)
        .child(
            col()
                .key("copy")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(title.to_owned())
                        .key("title")
                        .font(p.k.ty.ui)
                        .color(p.k.c.text_base)
                        .group_color(p.k.c.text_strong),
                )
                .child(
                    text(detail.to_owned())
                        .key("detail")
                        .font(DESCRIPTION)
                        .color(p.k.c.text_muted)
                        .truncate(),
                ),
        );
    let row = match active_pill {
        Some(active) => row.child(active).child(pill),
        None => row.child(pill),
    };
    match delete {
        Some(delete) => row.child(delete),
        None => row,
    }
}

fn active_pill(p: Paint, name: &str, s: &Settings) -> Option<El> {
    (s.active_preset.as_deref() == Some(name))
        .then(|| preset_pill(p, &format!("preset-active-{name}"), "Active", true))
}

fn preset_delete_button(p: Paint, name: &str) -> El {
    let owned = name.to_owned();
    el().key(format!("preset-delete-{name}"))
        .role("button")
        .label(format!("Delete preset {name}"))
        .size(24.0, 24.0)
        .center()
        .radius(p.k.radius.sm)
        .hover(p.k.c.hover)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut Settings| delete_preset(s, &owned))
        .child(icon(&ic::TRASH, 16.0).color(p.k.c.icon_muted))
}

fn delete_preset(s: &mut Settings, name: &str) {
    match presets::delete_user_preset(name) {
        Ok(()) => {
            s.user_presets = presets::user_preset_names();
            if s.active_preset.as_deref() == Some(name) {
                s.active_preset = None;
            }
            s.status = Some(format!("Deleted preset {name}."));
        }
        Err(err) => s.status = Some(err.to_string()),
    }
}

fn preset_list(p: Paint, s: &Settings) -> El {
    let mut list = col().key("preset-list").gap(0.0);
    let mut rows: Vec<El> = presets::builtin()
        .iter()
        .enumerate()
        .map(|(i, preset)| {
            let key = format!("preset-builtin-{}", preset.name);
            let active = active_pill(p, preset.name, s);
            let pill = preset_pill(p, &format!("{key}-pill"), "Built in", false);
            preset_row(
                p,
                key.clone(),
                i,
                preset.name,
                preset.description,
                active,
                pill,
                None,
                move |s| {
                    s.selected_builtin = i;
                    apply_builtin_preset(s);
                },
            )
        })
        .collect();
    let user_start = presets::builtin().len();
    for (offset, name) in s.user_presets.iter().enumerate() {
        let key = format!("preset-user-{name}");
        let active = active_pill(p, name, s);
        let pill = preset_pill(p, &format!("{key}-pill"), "Custom", true);
        let delete = preset_delete_button(p, name);
        let name = name.clone();
        let loaded_name = name.clone();
        rows.push(preset_row(
            p,
            key,
            user_start + offset,
            &name,
            "Saved preset",
            active,
            pill,
            Some(delete),
            move |s| apply_user_preset(s, &loaded_name),
        ));
    }
    let count = rows.len();
    for (i, row) in rows.into_iter().enumerate() {
        list = list.child(row);
        if i + 1 < count {
            list = list.child(el().h(p.hair).px(ROW_PX).fill(p.k.c.border_muted));
        }
    }
    list
}

fn status_rows(p: Paint, s: &Settings) -> Vec<El> {
    let mut rows = vec![
        status_row(p, "daemon-row", "Daemon", s.daemon_status.as_deref(), None),
        status_row(
            p,
            "overlay-row",
            "Overlay",
            s.overlay_status.as_deref(),
            Some(overlay_actions(p, s)),
        ),
    ];
    rows.extend(status_notes(p, s));
    rows
}

fn general(p: Paint, s: &Settings) -> El {
    col()
        .key("general")
        .gap(SECTION_GAP)
        .child(section(p, "status", "Status", status_rows(p, s)))
        .child(section(
            p,
            "presets",
            "Presets",
            vec![
                preset_list(p, s),
                row()
                    .key("preset-save-row")
                    .gap(8.0)
                    .center_y()
                    .child(
                        TextInput::new(&s.preset_name_edit)
                            .placeholder("Preset name")
                            .width(Some(220.0))
                            .on_edit(|s: &mut Settings| &mut s.preset_name_edit)
                            .build(p.k)
                            .key("preset-name"),
                    )
                    .child(
                        Button::new("Save")
                            .variant(ButtonVariant::Outline)
                            .control_size(ControlSize::Regular)
                            .on_press(save_user_preset_action)
                            .build(p.k)
                            .key("preset-save"),
                    ),
            ],
        ))
        .child(section(
            p,
            "simulation-options",
            "Simulation",
            vec![switch_row(
                p,
                s,
                &ic::OUTLINE_ROTATE_CLOCKWISE,
                "simulation-reset-on-update",
                "Reset preview on config change",
                Some("Restart the preview when the config changes"),
                |_| true,
                None,
                |s| s.config.simulation_reset_on_update,
                Settings::set_simulation_reset_on_update,
            )],
        ))
}

fn card_rows(p: Paint, rows: Vec<El>) -> El {
    let mut card = col().key("card").fill(p.k.c.bg_base).radius(p.k.radius.lg);
    for shadow in &p.k.elevation.raised {
        card = card.box_shadow(*shadow);
    }
    let count = rows.len();
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(r);
        if i + 1 < count {
            card = card.child(el().h(p.hair).px(ROW_PX).fill(p.k.c.border_muted));
        }
    }
    card
}

fn section(p: Paint, key: &str, title: &str, rows: Vec<El>) -> El {
    col()
        .key(key)
        .gap(LABEL_GAP)
        .child(
            text(title)
                .key("header")
                .role("heading")
                .level(2)
                .font(p.k.ty.ui_medium.lh(16.0))
                .color(p.k.c.text_muted)
                .px(ROW_PX),
        )
        .child(card_rows(p, rows))
}

fn setting_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &str,
    label: &str,
    description: Option<&str>,
    control: El,
) -> El {
    setting_row_state(p, s, glyph, key, label, description, None, true, control)
}

#[allow(clippy::too_many_arguments)]
fn setting_row_state(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &str,
    label: &str,
    description: Option<&str>,
    note: Option<&str>,
    enabled: bool,
    control: El,
) -> El {
    let highlighted = enabled && s.highlighted_row.as_deref() == Some(key);
    let title_ink = if enabled {
        p.k.c.text_base
    } else {
        p.k.c.text_muted
    };
    let body_ink = if enabled {
        p.k.c.text_muted
    } else {
        p.k.c.text_faint
    };
    let icon_ink = if enabled {
        p.k.c.icon_base
    } else {
        p.k.c.icon_muted
    };
    let line = if enabled {
        description
    } else {
        note.or(description)
    };
    let mut text_col = col()
        .key("text")
        .gap(4.0)
        .shrink()
        .min_w(0.0)
        .child(text(label).font(p.k.ty.ui).color(title_ink).truncate());
    if let Some(line) = line {
        let mut body = text(line).font(DESCRIPTION).color(body_ink).wrap();
        if !enabled {
            body = body.key("requires");
        }
        text_col = text_col.child(body);
    }
    let mut out = row()
        .key(key)
        .label(label)
        .min_h(if description.is_some() || note.is_some() {
            ROW_H_DESCRIBED
        } else {
            ROW_H
        })
        .px(ROW_PX)
        .center_y()
        .justify_between()
        .gap(16.0);
    if enabled {
        out = out.on_press(|s: &mut Settings| s.highlighted_row = None);
    }
    if highlighted {
        out = out
            .fill(p.k.c.info.bg)
            .border_sides([0.0, 0.0, 0.0, 2.0], p.k.c.info.border);
    }
    out.child(
        row()
            .gap(LABEL_GAP)
            .center_y()
            .shrink()
            .min_w(0.0)
            .child(
                el().w(ICON_LEAD).center_y().child(
                    icon(glyph, 16.0)
                        .key(format!("row-icon-{key}"))
                        .color(icon_ink),
                ),
            )
            .child(text_col),
    )
    .child(control)
}

fn requires_note(label: &'static str) -> String {
    format!("Requires \"{label}\" to be on")
}

#[allow(clippy::too_many_arguments)]
fn select_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    label: &str,
    description: Option<&'static str>,
    options: &'static [&'static str],
    current: usize,
    set: fn(&mut Settings, usize),
    layers: &mut Vec<El>,
) -> El {
    select_row_state(
        p,
        s,
        glyph,
        key,
        label,
        description,
        options,
        current,
        set,
        layers,
        true,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn select_row_state(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    label: &str,
    description: Option<&'static str>,
    options: &'static [&'static str],
    current: usize,
    set: fn(&mut Settings, usize),
    layers: &mut Vec<El>,
    enabled: bool,
    requires: Option<&'static str>,
) -> El {
    let is_open = s.open_select == Some(key);
    let control = Select::new(key, options)
        .appearance(SelectAppearance::Inline)
        .current(options.get(current).copied())
        .label(label)
        .open(is_open)
        .on_toggle(move |st: &mut Settings| {
            st.open_select = if st.open_select == Some(key) {
                None
            } else {
                Some(key)
            };
        })
        .on_close(|st: &mut Settings| st.open_select = None)
        .on_choose(move |st: &mut Settings, chosen: &str, _: &mut Tx| {
            if let Some(index) = options.iter().position(|option| *option == chosen) {
                set(st, index);
                save(st);
            }
            st.open_select = None;
        })
        .build(p.k, layers);
    let note = (!enabled).then(|| requires.map(requires_note)).flatten();
    setting_row_state(
        p,
        s,
        glyph,
        key,
        label,
        description,
        note.as_deref(),
        enabled,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
fn dialog_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    label: &str,
    description: Option<&str>,
    note: Option<&'static str>,
    summary: String,
    kind: DialogKind,
) -> El {
    let enabled = note.is_none();
    let highlighted = s.highlighted_row.as_deref() == Some(key);
    let title_ink = if enabled {
        p.k.c.text_base
    } else {
        p.k.c.text_muted
    };
    let line = if enabled {
        description
    } else {
        note.or(description)
    };
    let mut text_col = col()
        .key("text")
        .gap(2.0)
        .shrink()
        .min_w(0.0)
        .child(text(label).font(p.k.ty.ui).color(title_ink).truncate());
    if let Some(line) = line {
        let mut body = text(line).font(DESCRIPTION).wrap();
        body = if enabled {
            body.color(p.k.c.text_muted)
        } else {
            body.key("requires").color(p.k.c.text_faint)
        };
        text_col = text_col.child(body);
    }
    let mut out = row()
        .key(key)
        .label(label)
        .role("button")
        .min_h(if description.is_some() || note.is_some() {
            ROW_H_DESCRIBED
        } else {
            ROW_H
        })
        .px(ROW_PX)
        .center_y()
        .justify_between()
        .gap(16.0)
        .on_press(move |st: &mut Settings| {
            st.highlighted_row = None;
            open_dialog(st, kind);
        });
    if highlighted {
        out = out
            .fill(p.k.c.info.bg)
            .border_sides([0.0, 0.0, 0.0, 2.0], p.k.c.info.border);
    }
    out.child(
        row()
            .gap(LABEL_GAP)
            .center_y()
            .shrink()
            .min_w(0.0)
            .child(
                el().w(ICON_LEAD).center_y().child(
                    icon(glyph, 16.0)
                        .key(format!("row-icon-{key}"))
                        .color(if enabled {
                            p.k.c.icon_base
                        } else {
                            p.k.c.icon_muted
                        }),
                ),
            )
            .child(text_col),
    )
    .child(
        row()
            .gap(8.0)
            .center_y()
            .shrink()
            .child(
                text(summary)
                    .font(DESCRIPTION)
                    .color(if enabled {
                        p.k.c.text_muted
                    } else {
                        p.k.c.text_faint
                    })
                    .truncate(),
            )
            .child(icon(&ic::CHEVRON_RIGHT, 14.0).color(p.k.c.text_faint)),
    )
}

#[allow(clippy::too_many_arguments)] // declarative row builder; a params struct would only relocate the list
fn switch_configure_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    label: &str,
    description: Option<&'static str>,
    get: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
    kind: DialogKind,
) -> El {
    let control = row()
        .key(format!("{key}-control"))
        .gap(8.0)
        .center_y()
        .shrink()
        .child(
            Switch::new(get(s))
                .label(label)
                .hide_label()
                .on_toggle(move |st: &mut Settings| {
                    set(st, !get(st));
                    save(st);
                })
                .build(p.k)
                .key(format!("{key}-switch")),
        )
        .child(
            Button::new("Configure")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(move |st: &mut Settings| open_dialog(st, kind))
                .build(p.k)
                .key(format!("{key}-configure")),
        );
    setting_row(p, s, glyph, key, label, description, control)
}

fn value_unit_input(edit: &TextEdit, key: &'static str, unit: &'static str, p: Paint) -> TextInput {
    TextInput::new(edit)
        .dir(rune::Direction::Rtl)
        .width(Some(VALUE_COL_W))
        .height(VALUE_CONTROL_H)
        .trailing(
            text(unit)
                .key(format!("{key}-unit"))
                .w(UNIT_COL_W)
                .align(rune::Align::Start)
                .font(p.k.ty.small)
                .color(p.k.c.text_muted),
        )
}

fn numeric_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    description: Option<&str>,
) -> El {
    numeric_row_state(p, s, glyph, key, description, |_| true, None)
}

fn numeric_row_state(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    description: Option<&str>,
    enabled: fn(&Settings) -> bool,
    requires: Option<&'static str>,
) -> El {
    let spec = numeric_spec(key).expect("missing numeric spec");
    let edit = &s.numeric_edits[key];
    let active = enabled(s);
    let control = value_unit_input(edit, key, spec.unit, p)
        .label(spec.label)
        .on_edit(move |st: &mut Settings| {
            st.numeric_edits
                .get_mut(key)
                .expect("numeric edit is initialized")
        })
        .on_change(move |st: &mut Settings, _: &mut Tx| {
            let typed = st.numeric_edits[key].text.trim().to_owned();
            if let Ok(value) = typed.parse::<f32>()
                && value.is_finite()
                && value >= spec.min
                && value <= spec.max
            {
                (spec.set)(st, value);
                save(st);
            }
        })
        .build(p.k)
        .key(format!("{key}-value"));
    let note = (!active).then(|| requires.map(requires_note)).flatten();
    setting_row_state(
        p,
        s,
        glyph,
        key,
        spec.label,
        description,
        note.as_deref(),
        active,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
fn switch_row(
    p: Paint,
    s: &Settings,
    glyph: &'static Icon,
    key: &'static str,
    label: &str,
    description: Option<&'static str>,
    enabled: fn(&Settings) -> bool,
    requires: Option<&'static str>,
    get: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
) -> El {
    let active = enabled(s);
    let control = Switch::new(get(s))
        .label(label)
        .hide_label()
        .on_toggle(move |st: &mut Settings| {
            set(st, !get(st));
            save(st);
        })
        .build(p.k)
        .key(format!("{key}-switch"));
    let note = (!active).then(|| requires.map(requires_note)).flatten();
    setting_row_state(
        p,
        s,
        glyph,
        key,
        label,
        description,
        note.as_deref(),
        active,
        control,
    )
}

fn open_dialog(s: &mut Settings, kind: DialogKind) {
    if let DialogKind::Numeric(key) = kind
        && let Some(spec) = numeric_spec(key)
    {
        s.numeric_edit = TextEdit::new(format_numeric((spec.get)(&s.config), spec.decimals));
    }
    if kind == DialogKind::Falloff {
        s.falloff_elapsed = 0.0;
    }
    s.dialog = Some(kind);
}

fn close_dialog(s: &mut Settings) {
    s.dialog = None;
    s.dialog_stack.clear();
}

fn back_dialog(s: &mut Settings) {
    match s.dialog_stack.pop() {
        Some(parent) => s.dialog = Some(parent),
        None => close_dialog(s),
    }
}

fn dismiss_dialog(s: &mut Settings) {
    back_dialog(s);
}

fn open_configure_free_float(s: &mut Settings) {
    s.dialog_stack.push(DialogKind::Motion);
    s.dialog = Some(DialogKind::ConfigureFreeFloat);
}

fn choice_option(
    p: Paint,
    key: &'static str,
    title: &str,
    description: Option<&str>,
    glyph: &'static Icon,
    selected: bool,
    apply: impl Fn(&mut Settings) + 'static,
) -> El {
    let mut copy = col().key("copy").gap(2.0).shrink().min_w(0.0).child(
        text(title)
            .key("name")
            .font(p.k.ty.ui)
            .color(p.k.c.text_base),
    );
    if let Some(description) = description {
        copy = copy.child(
            text(description)
                .font(DESCRIPTION)
                .color(p.k.c.text_muted)
                .wrap(),
        );
    }
    let mut out = row()
        .key(key)
        .role("radio")
        .label(title)
        .checked(selected)
        .gap(10.0)
        .center_y()
        .px(12.0)
        .py(8.0)
        .radius(p.k.radius.lg)
        .border(
            p.hair,
            if selected {
                p.k.c.border_focus
            } else {
                p.k.c.border_weak
            },
        )
        .fill(if selected {
            p.k.c.info.bg
        } else {
            Color::TRANSPARENT
        })
        .on_press(move |s: &mut Settings| {
            apply(s);
            save(s);
            close_dialog(s);
        })
        .child(icon(glyph, 16.0).color(if selected {
            p.k.c.info.fg
        } else {
            p.k.c.icon_base
        }))
        .child(copy)
        .child(el().grow(1.0));
    if selected {
        out = out.child(
            icon(&ic::CHECK, 16.0)
                .key(format!("{key}-check"))
                .color(p.k.c.info.fg),
        );
    }
    out
}

#[allow(clippy::too_many_arguments)] // declarative row builder; a params struct would only relocate the list
fn editable_stepper_row(
    p: Paint,
    key: &'static str,
    label: &str,
    value: f32,
    unit: &'static str,
    min: f32,
    max: f32,
    step: f32,
    decimals: usize,
    edit: &TextEdit,
    edit_ref: fn(&Settings) -> &TextEdit,
    edit_mut: fn(&mut Settings) -> &mut TextEdit,
    set: fn(&mut Settings, f32),
) -> El {
    let minus = (value - step).max(min);
    let plus = (value + step).min(max);
    row()
        .key(key)
        .label(label)
        .min_h(ROW_H)
        .px(ROW_PX)
        .center_y()
        .justify_between()
        .gap(12.0)
        .child(text(label).font(p.k.ty.ui).color(p.k.c.text_base).shrink())
        .child(
            row()
                .gap(8.0)
                .center_y()
                .shrink()
                .child(
                    Button::new("-")
                        .variant(ButtonVariant::Neutral)
                        .on_press(move |s: &mut Settings| {
                            set(s, minus);
                            edit_mut(s).replace_text(format_numeric(minus, decimals));
                            save(s);
                        })
                        .build(p.k)
                        .key(format!("{key}-minus")),
                )
                .child({
                    value_unit_input(edit, key, unit, p)
                        .on_edit(edit_mut)
                        .on_change(move |s: &mut Settings, _tx: &mut Tx| {
                            let typed = edit_ref(s).text.trim().to_owned();
                            if let Ok(parsed) = typed.parse::<f32>()
                                && parsed.is_finite()
                                && parsed >= min
                                && parsed <= max
                            {
                                set(s, parsed);
                                save(s);
                            }
                        })
                        .build(p.k)
                        .key(format!("{key}-value"))
                })
                .child(
                    Button::new("+")
                        .variant(ButtonVariant::Neutral)
                        .on_press(move |s: &mut Settings| {
                            set(s, plus);
                            edit_mut(s).replace_text(format_numeric(plus, decimals));
                            save(s);
                        })
                        .build(p.k)
                        .key(format!("{key}-plus")),
                ),
        )
}

#[allow(clippy::too_many_arguments)] // declarative row builder; a params struct would only relocate the list
fn configure_launcher(
    p: Paint,
    key: &'static str,
    label: &str,
    glyph: &'static Icon,
    summary: &str,
    enabled: bool,
    note: &str,
    open: fn(&mut Settings),
) -> El {
    let mut copy =
        col()
            .key("copy")
            .gap(2.0)
            .shrink()
            .min_w(0.0)
            .child(text(label).font(p.k.ty.ui).color(if enabled {
                p.k.c.text_base
            } else {
                p.k.c.text_muted
            }));
    if !enabled {
        copy = copy.child(text(note).font(DESCRIPTION).color(p.k.c.text_faint));
    }
    let mut out = row()
        .key(key)
        .role("button")
        .label(label)
        .disabled(!enabled)
        .min_h(0.0)
        .px(12.0)
        .py(8.0)
        .gap(10.0)
        .center_y()
        .radius(p.k.radius.lg)
        .fill(p.k.c.layer_02)
        .child(icon(glyph, 16.0).color(if enabled {
            p.k.c.icon_base
        } else {
            p.k.c.text_faint
        }))
        .child(copy);
    if enabled {
        out = out
            .on_press(open)
            .child(el().grow(1.0))
            .child(text(summary).font(DESCRIPTION).color(p.k.c.text_muted))
            .child(
                icon(&ic::CHEVRON_RIGHT, 14.0)
                    .key(format!("{key}-chevron"))
                    .color(p.k.c.text_faint),
            );
    }
    out
}

fn motion_dialog_body(p: Paint, s: &Settings) -> El {
    let free_float = s.config.motion == Motion::FreeFloat;
    col()
        .key("dialog-body")
        .gap(8.0)
        .child(
            text("Choose how keys move, then configure the mode")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(choice_option(
            p,
            "motion-anchored",
            "Anchored",
            Some("Keys gather around the anchor point"),
            &ic::BUBBLE_5,
            !free_float,
            |st| st.set_motion(0),
        ))
        .child(choice_option(
            p,
            "motion-free-float",
            "Free float",
            Some("Keys drift away from the anchor"),
            &ic::OUTLINE_STEER,
            free_float,
            |st| st.set_motion(1),
        ))
        .child(configure_launcher(
            p,
            "configure-free-float-launcher",
            "Configure free float",
            &ic::OUTLINE_STEER,
            "",
            free_float,
            "Select Free float to configure",
            open_configure_free_float,
        ))
}

fn separator_dialog_body(p: Paint, s: &Settings) -> El {
    let cfg = &s.config;
    col()
        .key("dialog-body")
        .gap(8.0)
        .child(
            text("Choose the text placed between separated groups")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(choice_option(
            p,
            "separator-space",
            "Space",
            None,
            &ic::BULLET_LIST,
            cfg.separator == " ",
            |st| st.set_separator(0),
        ))
        .child(choice_option(
            p,
            "separator-dot",
            "Middle dot",
            None,
            &ic::BULLET_LIST,
            cfg.separator == "·",
            |st| st.set_separator(1),
        ))
        .child(choice_option(
            p,
            "separator-bar",
            "Bar",
            None,
            &ic::BULLET_LIST,
            cfg.separator == " | ",
            |st| st.set_separator(2),
        ))
        .child(choice_option(
            p,
            "separator-none",
            "None",
            None,
            &ic::BULLET_LIST,
            cfg.separator.is_empty(),
            |st| st.set_separator(3),
        ))
}

fn combo_order_dialog_body(p: Paint, s: &Settings) -> El {
    let cfg = &s.config;
    col()
        .key("dialog-body")
        .gap(8.0)
        .child(
            text("Choose where new characters go in a chord")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(choice_option(
            p,
            "combo-order-right",
            "Right",
            Some("New characters go on the right"),
            &ic::BULLET_LIST,
            cfg.combo_order == ComboOrder::Right,
            |st| st.set_combo_order(0),
        ))
        .child(choice_option(
            p,
            "combo-order-left",
            "Left",
            Some("New characters go on the left"),
            &ic::BULLET_LIST,
            cfg.combo_order == ComboOrder::Left,
            |st| st.set_combo_order(1),
        ))
}

fn space_separation_index(cfg: &Config) -> usize {
    if !cfg.separate_by_space {
        0
    } else if cfg.space_hide_marker {
        2
    } else {
        1
    }
}

fn enter_separation_index(cfg: &Config) -> usize {
    if !cfg.separate_by_enter {
        0
    } else if cfg.enter_hide_marker {
        2
    } else {
        1
    }
}

fn separation_dialog_body(p: Paint, s: &Settings, layers: &mut Vec<El>) -> El {
    col()
        .key("separation-body")
        .gap(SECTION_GAP)
        .child(card_rows(
            p,
            vec![
                switch_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separate-by-max-keys",
                    "Separate by key count",
                    Some("Close a bubble after a set number of keys"),
                    |_| true,
                    None,
                    |s| s.config.separate_by_max_keys,
                    Settings::set_separate_by_max_keys,
                ),
                select_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separate-by-space",
                    "Separate by Space",
                    Some("Start a new bubble on Space"),
                    SPACE_SEPARATION_OPTIONS,
                    space_separation_index(&s.config),
                    Settings::set_space_separation,
                    layers,
                ),
                switch_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separate-by-time",
                    "Separate by time gap",
                    Some("Start a new bubble after an idle gap"),
                    |_| true,
                    None,
                    |s| s.config.separate_by_time,
                    Settings::set_separate_by_time,
                ),
                select_row(
                    p,
                    s,
                    &ic::BULLET_LIST,
                    "separate-by-enter",
                    "Separate by Enter",
                    Some("Start a new bubble on Enter"),
                    ENTER_SEPARATION_OPTIONS,
                    enter_separation_index(&s.config),
                    Settings::set_enter_separation,
                    layers,
                ),
            ],
        ))
}

fn combine_options_body(p: Paint, s: &Settings) -> El {
    section(
        p,
        "combine-options",
        "When keys merge",
        vec![
            switch_row(
                p,
                s,
                &ic::BULLET_LIST,
                "combine-require-modifier",
                "Begin with modifier",
                Some("Only combine chords starting with a modifier"),
                |s| s.config.combine_chords,
                Some("Combine chords"),
                |s| s.config.combine_require_modifier,
                Settings::set_combine_require_modifier,
            ),
            numeric_row_state(
                p,
                s,
                &ic::OUTLINE_SLIDERS,
                "chord-hold-ms",
                Some("How long a held key waits for the next before it is its own bubble"),
                |s| s.config.combine_chords,
                Some("Combine chords"),
            ),
        ],
    )
}

fn falloff_life(cfg: &Config) -> f64 {
    cfg.opacity_fade_ms.unwrap_or(cfg.key_lifetime_ms) as f64 / 1000.0
}

/// What changes the Falloff curve: the exponent, the mode and the plot size.
#[derive(Clone, Copy, PartialEq)]
struct FalloffPlotKey {
    falloff: f32,
    mode: OpacityMode,
    size: (f32, f32),
}

/// Single-key curve samples, resampled only when [`FalloffPlotKey`] changes.
struct FalloffPlot {
    key: Option<FalloffPlotKey>,
    samples: Vec<f32>,
    builds: u64,
}

impl FalloffPlot {
    fn new() -> Self {
        Self {
            key: None,
            samples: Vec::new(),
            builds: 0,
        }
    }
}

fn falloff_notes(cfg: &Config) -> String {
    let base = cfg.opacity.clamp(0.0, 1.0);
    let min = cfg.opacity_min.clamp(0.0, base);
    let mut notes = Vec::new();
    match cfg.opacity_mode {
        OpacityMode::Static => notes.push("Static mode ignores falloff"),
        OpacityMode::ByLength => {
            notes.push("One key stays at configured opacity · Falloff affects longer stacks");
        }
        OpacityMode::ByTime | OpacityMode::Both => {}
    }
    if base == min {
        notes.push("Opacity limits hide falloff");
    }
    notes.join(" · ")
}

fn falloff_tick(value: f64) -> String {
    format!("{value:.2}")
}

fn falloff_plot_el(p: Paint, samples: &[f32], width: f32, age: f64, life: f64) -> El {
    let w = width.max(8.0);
    let h = FALLOFF_PLOT_H;
    let inner_w = (w - 6.0).max(1.0);
    let inner_h = (h - 6.0).max(1.0);
    let mut plot = el()
        .key("falloff-plot")
        .grow(1.0)
        .h(h)
        .child(el().absolute(0.0, 0.0).w(1.0).h(h).fill(p.k.c.border_weak))
        .child(
            el().absolute(0.0, h - 1.0)
                .w(w)
                .h(1.0)
                .fill(p.k.c.border_weak),
        );
    let last = (FALLOFF_SAMPLES - 1) as f32;
    for (i, alpha) in samples.iter().enumerate() {
        let x = (1.0 + inner_w * i as f32 / last).round();
        let y = (1.0 + (1.0 - alpha) * inner_h).round();
        plot = plot.child(
            el().key(format!("falloff-plot-{i}"))
                .absolute(x, y)
                .size(2.0, 2.0)
                .fill(p.k.c.text_accent),
        );
    }
    let fraction = if life > 0.0 {
        (age / life).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    plot.child(
        el().key("falloff-tracer")
            .absolute((1.0 + inner_w * fraction).round(), 0.0)
            .w(1.0)
            .h(h)
            .fill(p.k.c.text_muted),
    )
}

fn falloff_chart(p: Paint, samples: &[f32], width: f32, life: f64, age: f64) -> El {
    let mut ticks = row().grow(1.0).justify_between();
    for label in ["0".to_owned(), falloff_tick(life / 2.0), falloff_tick(life)] {
        ticks = ticks.child(text(label).font(FALLOFF_TICK).color(p.k.c.text_faint));
    }
    let indent = el().w(FALLOFF_Y_COL).shrink();
    col()
        .child(
            row()
                .h(FALLOFF_PLOT_H)
                .gap(FALLOFF_CHART_GAP)
                .child(
                    col()
                        .w(FALLOFF_Y_COL)
                        .shrink()
                        .h(FALLOFF_PLOT_H)
                        .justify_between()
                        .child(text("1.0").font(FALLOFF_TICK).color(p.k.c.text_faint))
                        .child(text("0.5").font(FALLOFF_TICK).color(p.k.c.text_faint))
                        .child(text("0.0").font(FALLOFF_TICK).color(p.k.c.text_faint)),
                )
                .child(falloff_plot_el(p, samples, width, age, life)),
        )
        .child(
            row().gap(FALLOFF_CHART_GAP).child(indent).child(
                col().grow(1.0).child(ticks).child(
                    text("Time · s")
                        .align(Align::Center)
                        .font(FALLOFF_TICK)
                        .color(p.k.c.text_faint),
                ),
            ),
        )
}

fn falloff_slider(p: Paint, s: &Settings, spec: &'static NumericSpec, width: f32) -> El {
    let min = f64::from(spec.min);
    let max = f64::from(spec.max);
    let step = f64::from(spec.step);
    let value = f64::from((spec.get)(&s.config));
    let set = spec.set;
    let fraction = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let w = width.max(80.0);
    let knob = 14.0;
    let travel = w - knob;
    let commit = move |s: &mut Settings, v: f64| {
        let snapped = (((v - min) / step).round() * step + min).clamp(min, max);
        set(s, snapped as f32);
        save(s);
    };
    el().key("falloff-slider")
        .role("slider")
        .label(spec.label)
        .range_value(value, min, max)
        .range_step(step)
        .size(w, 20.0)
        .on_step(move |s: &mut Settings, steps: i32, _: &mut Tx| {
            commit(
                s,
                f64::from(s.config.opacity_falloff) + step * f64::from(steps),
            );
        })
        .on_step_limit(move |s: &mut Settings, end: bool, _: &mut Tx| {
            commit(s, if end { max } else { min });
        })
        .on_drag(
            move |s: &mut Settings, d: &mut Drag, _: &mut Tx| match d.phase {
                Phase::Down | Phase::Move => {
                    let at = ((d.x - knob / 2.0) / travel).clamp(0.0, 1.0);
                    commit(s, min + (max - min) * f64::from(at));
                }
                Phase::Up => {}
            },
        )
        .child(
            el().size(w, 4.0)
                .absolute(0.0, 8.0)
                .radius(2.0)
                .fill(p.k.c.layer_03)
                .a11y_hidden(),
        )
        .child(
            el().size(knob / 2.0 + fraction * travel, 4.0)
                .absolute(0.0, 8.0)
                .radius(2.0)
                .fill(p.k.c.info.border)
                .a11y_hidden(),
        )
        .child(
            el().size(knob, knob)
                .absolute(fraction * travel, 3.0)
                .radius(knob / 2.0)
                .fill(p.k.c.text_base)
                .a11y_hidden(),
        )
}

fn falloff_dialog_body(
    p: Paint,
    s: &Settings,
    reduced_motion: bool,
    plot_size: [f32; 2],
    slider_w: f32,
) -> El {
    let spec = numeric_spec("opacity-falloff").expect("missing opacity-falloff spec");
    let cfg = &s.config;
    let value = (spec.get)(cfg);
    let life = falloff_life(cfg);
    let age = if reduced_motion {
        life / 2.0
    } else if life > 0.0 {
        s.falloff_elapsed.clamp(0.0, life)
    } else {
        0.0
    };
    let plot_w = plot_size[0].round();
    let samples = s.falloff_samples(cfg, (plot_w, plot_size[1].round()));
    let fill = rune::color::hex(&cfg.colors.key_background).unwrap_or(p.k.c.layer_02);
    let ink = rune::color::hex(&cfg.colors.key_foreground).unwrap_or(p.k.c.text_base);
    let alpha = crate::view::bubble_alpha(cfg, 1, 0, age);

    let stage = col()
        .key("falloff-stage")
        .px(16.0)
        .py(8.0)
        .gap(2.0)
        .radius(p.k.radius.lg)
        .border(1.0, p.k.c.border_weak)
        .fill(p.k.c.bg_deep)
        .child(
            row()
                .key("falloff-current")
                .h(FALLOFF_CAP_H)
                .justify_between()
                .center_y()
                .child(
                    text("Current opacity · One key")
                        .font(DESCRIPTION)
                        .color(p.k.c.text_muted),
                )
                .child(
                    el().key("falloff-key")
                        .size(FALLOFF_CAP_W, FALLOFF_CAP_H)
                        .radius(p.k.radius.sm)
                        .border(1.0, p.k.c.border_muted)
                        .fill(fill)
                        .opacity(alpha)
                        .center()
                        .child(text("A").font(p.k.ty.small).color(ink)),
                ),
        )
        .child(text("Opacity").font(FALLOFF_TICK).color(p.k.c.text_faint))
        .child(falloff_chart(p, &samples.samples, plot_w, life, age));

    let range = format!(
        "{}{} to {}{}",
        format_numeric(spec.min, spec.decimals),
        spec.unit,
        format_numeric(spec.max, spec.decimals),
        spec.unit,
    );
    col()
        .key("falloff-body")
        .gap(12.0)
        .child(
            text("Controls how sharply opacity drops")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(stage)
        .child(
            col()
                .gap(6.0)
                .child(
                    row()
                        .justify_between()
                        .center_y()
                        .child(text(spec.label).font(p.k.ty.ui).color(p.k.c.text_base))
                        .child(
                            text(format_numeric(value, spec.decimals))
                                .key("falloff-value")
                                .font(p.k.ty.ui)
                                .color(p.k.c.text_base),
                        ),
                )
                .child(falloff_slider(p, s, spec, slider_w))
                .child(
                    text(range)
                        .key("falloff-range")
                        .font(DESCRIPTION)
                        .color(p.k.c.text_faint),
                ),
        )
        .child(
            text(falloff_notes(cfg))
                .key("falloff-note")
                .font(DESCRIPTION)
                .color(p.k.c.text_faint),
        )
}

type ColourField = (&'static str, &'static str, fn(&Config) -> &str);

const COLOUR_FIELDS: [ColourField; 6] = [
    ("background", "Background", |c| &c.colors.background),
    ("foreground", "Foreground", |c| &c.colors.foreground),
    ("key_background", "Key background", |c| {
        &c.colors.key_background
    }),
    ("key_foreground", "Key foreground", |c| {
        &c.colors.key_foreground
    }),
    ("modifier_background", "Modifier background", |c| {
        &c.colors.modifier_background
    }),
    ("modifier_foreground", "Modifier foreground", |c| {
        &c.colors.modifier_foreground
    }),
];

fn colours_dialog_body(p: Paint, s: &Settings) -> El {
    let mut rows = col().key("colours-rows").gap(0.0);
    for (i, (field, label, get)) in COLOUR_FIELDS.into_iter().enumerate() {
        let value = get(&s.config).to_owned();
        let swatch = rune::color::hex(&value).unwrap_or(p.k.c.text_muted);
        if i > 0 {
            rows = rows.child(el().h(p.hair).px(ROW_PX).fill(p.k.c.border_muted));
        }
        rows = rows.child(
            row()
                .key(format!("colours-{field}"))
                .min_h(ROW_H)
                .px(ROW_PX)
                .center_y()
                .justify_between()
                .gap(16.0)
                .child(text(label).font(p.k.ty.ui).color(p.k.c.text_base))
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .shrink()
                        .child(
                            el().key(format!("colours-{field}-swatch"))
                                .size(12.0, 12.0)
                                .radius(3.0)
                                .fill(swatch)
                                .border(p.hair, p.k.c.border_weak)
                                .a11y_hidden(),
                        )
                        .child(
                            text(value)
                                .key(format!("colours-{field}-value"))
                                .font(p.k.ty.mono)
                                .color(p.k.c.text_muted),
                        ),
                ),
        );
    }
    col()
        .key("colours-body")
        .gap(12.0)
        .child(
            text("Edit config.toml to override")
                .key("colours-intro")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(rows)
}

fn falloff_reset_button(p: Paint) -> El {
    let spec = numeric_spec("opacity-falloff").expect("missing opacity-falloff spec");
    let reset = spec.reset;
    Button::new("Reset")
        .variant(ButtonVariant::Neutral)
        .on_press(move |s: &mut Settings| {
            reset(s);
            save(s);
        })
        .build(p.k)
        .key("falloff-reset")
}

fn dedup_options_body(p: Paint, s: &Settings) -> El {
    section(
        p,
        "dedup-options",
        "What gets deduplicated",
        vec![
            switch_row(
                p,
                s,
                &ic::BULLET_LIST,
                "dedupe-between-bubbles",
                "Between bubbles",
                Some("Dedupe across separate bubbles"),
                |s| s.config.deduplicate_repeated_bubbles,
                Some("Deduplicate repeats"),
                |s| s.config.dedupe_between_bubbles,
                Settings::set_dedupe_between_bubbles,
            ),
            switch_row(
                p,
                s,
                &ic::BULLET_LIST,
                "dedupe-letters",
                "Letters",
                Some("Dedupe repeated letters (default off)"),
                |s| s.config.deduplicate_repeated_bubbles,
                Some("Deduplicate repeats"),
                |s| s.config.dedupe_letters,
                Settings::set_dedupe_letters,
            ),
        ],
    )
}

#[cfg(test)]
fn sim_alpha(phase: f64, start: f64) -> f32 {
    let t = phase - start;
    if t <= 0.0 {
        return 0.0;
    }
    if t < 0.5 {
        return (t / 0.5) as f32;
    }
    if t < 3.0 {
        return 1.0;
    }
    (1.0 - (t - 3.0)).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
fn sim_letters() -> Vec<char> {
    SIM_PHRASE.chars().filter(|c| !c.is_whitespace()).collect()
}

fn sim_time(s: &Settings, reduced_motion: bool) -> f64 {
    if reduced_motion {
        SIM_CYCLE_SECS * 2.0
    } else {
        s.simulation.cycle as f64 * SIM_CYCLE_SECS + s.simulation.elapsed
    }
}

fn sim_stream() -> Vec<String> {
    SIM_PHRASE
        .chars()
        .map(|c| {
            if c.is_whitespace() {
                "Space".to_owned()
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn sim_state(config: &Config, typed: usize, now: f64) -> crate::state::State {
    let stream = sim_stream();
    let len = stream.len().max(1);
    let start = (typed / len).saturating_sub(1) * len;
    let mut state = crate::state::State::new(config.clone());
    for k in start..typed {
        state.set_fixed_elapsed(k as f64 / SIM_CADENCE);
        let code = &stream[k % len];
        state.apply_event(crate::proto::Event::KeyPress { code: code.clone() });
        state.apply_event(crate::proto::Event::KeyRelease { code: code.clone() });
    }
    state.set_fixed_elapsed(now);
    state
}

fn step_sim_zoom(s: &mut Settings, delta: f32) {
    let zoom = (s.simulation.zoom + delta).clamp(SIM_ZOOM_MIN, SIM_ZOOM_MAX);
    s.simulation.zoom = zoom;
}

pub fn sim_zoom_key(s: &mut Settings, event: &rune::KeyEvent, _tx: &mut Tx) -> bool {
    let step = match &event.key {
        rune::Key::Command('=') | rune::Key::Command('+') => Some(SIM_ZOOM_STEP),
        rune::Key::Command('-') | rune::Key::Command('_') => Some(-SIM_ZOOM_STEP),
        rune::Key::Text(value) if event.mods.primary() || event.mods.ctrl => match value.as_str() {
            "=" | "+" => Some(SIM_ZOOM_STEP),
            "-" | "_" => Some(-SIM_ZOOM_STEP),
            _ => None,
        },
        _ => None,
    };
    if let Some(delta) = step {
        step_sim_zoom(s, delta);
        true
    } else {
        false
    }
}

/// The state a simulation preview draws: the keystroke stream trimmed to the
/// last `window` separations, laid out for `box_size` at `scale` × the shared
/// `Simulation.zoom`. Both the inline widget and the detached window build
/// against it, so their bubbles differ only by scale.
fn sim_window_state(
    s: &Settings,
    window: usize,
    phase: f64,
    box_size: (f32, f32),
    scale: f32,
) -> crate::state::State {
    let scale = scale * s.simulation.zoom;
    let virtual_surface = (box_size.0 / scale, box_size.1 / scale);
    let typed = ((phase * SIM_CADENCE) as usize).max(window);
    let now = phase;
    let mut state = sim_state(&s.config, typed, now);
    state.expire(now);
    state.set_surface(virtual_surface);
    let drop = state.separation_count().saturating_sub(window);
    if drop > 0 {
        let first = state.separation_members(drop).first().copied().unwrap_or(0);
        state.keys.drain(0..first);
    }
    state
}

fn sim_bubble_row(
    s: &Settings,
    row_key: &str,
    window: usize,
    phase: f64,
    box_size: (f32, f32),
    scale: f32,
) -> El {
    let state = sim_window_state(s, window, phase, box_size, scale);
    let scale = scale * s.simulation.zoom;
    let virtual_surface = (box_size.0 / scale, box_size.1 / scale);
    el().key(row_key)
        .w_full()
        .h_full()
        .justify_end()
        .items_end()
        .on_wheel(|s: &mut Settings, ev: rune::WheelEvent, _tx: &mut Tx| {
            if ev.dy > 0.0 {
                step_sim_zoom(s, SIM_ZOOM_STEP);
            } else if ev.dy < 0.0 {
                step_sim_zoom(s, -SIM_ZOOM_STEP);
            }
            true
        })
        .child(
            el().w(box_size.0).h(box_size.1).child(
                el().w(virtual_surface.0)
                    .h(virtual_surface.1)
                    .absolute(0.0, 0.0)
                    .scale(scale)
                    .origin(0.0, 0.0)
                    .instant_changes()
                    .child(crate::view::view_el(&state)),
            ),
        )
}

fn simulation_widget(p: Paint, s: &Settings, reduced_motion: bool) -> El {
    let phase = sim_time(s, reduced_motion);
    let play_label = if s.simulation.playing {
        "Pause"
    } else {
        "Play"
    };
    col()
        .key("simulation-widget")
        .w(SIM_WIDTH)
        .h(SIM_HEIGHT)
        .radius(p.k.radius.lg)
        .fill(p.k.c.bg_base)
        .border(p.hair, p.k.c.border_weak)
        .child(
            row()
                .key("simulation-header")
                .h(26.0)
                .px(8.0)
                .gap(4.0)
                .center_y()
                .child(
                    text("Simulation")
                        .font(p.k.ty.small)
                        .color(p.k.c.text_muted)
                        .grow(1.0)
                        .shrink(),
                )
                .child(
                    Button::new(play_label)
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Mini)
                        .on_press(|st: &mut Settings| {
                            st.simulation.playing = !st.simulation.playing
                        })
                        .build(p.k)
                        .key("simulation-toggle"),
                )
                .child(
                    Button::new("Detach")
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Mini)
                        .on_press(|_: &mut Settings| {
                            rune::open_window(WindowSpec::new(
                                SIM_WINDOW_KEY,
                                simulation_window_spec(),
                            ));
                        })
                        .build(p.k)
                        .key("simulation-detach"),
                ),
        )
        .child(
            el().key("simulation-bubbles-mask")
                .clip_fade(SIM_EDGE_FADE_PX, 0.0, SIM_EDGE_FADE_PX, 0.0)
                .grow(1.0)
                .child(sim_bubble_row(
                    s,
                    "simulation-bubbles",
                    SIM_WIDGET_WINDOW,
                    phase,
                    SIM_WIDGET_SURFACE,
                    SIM_WIDGET_SCALE,
                )),
        )
}

fn sim_window_poll(s: &mut Settings, now: f64, tx: &mut Tx) -> bool {
    sim_window_poll_at(s, now, tx, &Config::path())
}

fn sim_window_poll_at(s: &mut Settings, now: f64, tx: &mut Tx, path: &Path) -> bool {
    let config_due = s
        .simulation
        .last_config_check
        .is_none_or(|at| now - at >= SIM_CONFIG_INTERVAL);
    let mut changed = false;
    if config_due {
        s.simulation.last_config_check = Some(now);
        let mtime = std::fs::metadata(path)
            .ok()
            .and_then(|meta| meta.modified().ok());
        let should_load = match (s.simulation.config_mtime, mtime) {
            (Some(previous), Some(current)) if previous != current => {
                s.simulation.config_mtime = Some(current);
                true
            }
            (None, current) => {
                s.simulation.config_mtime = current;
                true
            }
            _ => false,
        };
        if should_load && let Ok(cfg) = Config::load(path) {
            let reset = s.config.simulation_reset_on_update;
            s.config = cfg;
            if reset {
                s.simulation.elapsed = 0.0;
                s.simulation.cycle = 0;
            }
            changed = true;
        }
    }
    if s.simulation.playing && !s.simulation.reduced_motion {
        const SIM_FRAME: Duration = Duration::from_millis(16);
        s.simulation.elapsed += SIM_FRAME.as_secs_f64();
        if s.simulation.elapsed >= SIM_CYCLE_SECS {
            s.simulation.elapsed -= SIM_CYCLE_SECS;
            s.simulation.cycle = s.simulation.cycle.wrapping_add(1);
        }
        changed = true;
        tx.wake_after(SIM_FRAME);
    } else {
        tx.wake_after(Duration::from_millis(250));
    }
    changed
}

fn sim_view(s: &Settings, cx: &mut Cx<Settings>) -> El {
    let k = rune_theme_opencode::kit(cx.system_dark());
    let p = Paint {
        k,
        hair: 1.0 / cx.env().scale,
    };
    let reduced_motion = cx.system_reduced_motion();
    col()
        .key("simulation-window")
        .w_full()
        .h_full()
        .gap(8.0)
        .padding(12.0)
        .center()
        .fill(p.k.c.bg_base)
        .child(
            text("Live keystroke preview")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(sim_bubble_row(
            s,
            "simulation-window-bubbles",
            SIM_WINDOW_WINDOW,
            sim_time(s, reduced_motion),
            SIM_WINDOW_SURFACE,
            SIM_WINDOW_SCALE,
        ))
}

pub fn simulation_window_spec() -> AppSpec<Settings> {
    AppSpec {
        min_size: Some(SIM_WINDOW_MIN_SIZE),
        poll: Some(sim_window_poll),
        on_key: Some(sim_zoom_key),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new(
            "hyprstroke simulation",
            SIM_WINDOW_SIZE,
            Settings::new,
            sim_view,
        )
    }
}

fn configure_free_float_body(p: Paint, s: &Settings) -> El {
    let cfg = &s.config;
    col()
        .key("dialog-body")
        .gap(8.0)
        .child(
            text("Choose which way keys drift. Set the speed in Drift velocity")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(choice_option(
            p,
            "float-direction-up",
            "Up",
            None,
            &ic::ARROW_UP,
            cfg.free_float_direction == FloatDirection::Up,
            |st| st.set_float_direction(0),
        ))
        .child(choice_option(
            p,
            "float-direction-down",
            "Down",
            None,
            &ic::CHEVRON_DOWN,
            cfg.free_float_direction == FloatDirection::Down,
            |st| st.set_float_direction(1),
        ))
}

fn preview_stage(p: Paint, spec: &NumericSpec, value: f32) -> El {
    let (art, caption) = match spec.preview {
        Preview::CornerRadius => {
            let radius = value.clamp(0.0, 20.0);
            (
                el().key("preview-art")
                    .w(140.0)
                    .h(64.0)
                    .radius(radius)
                    .fill(p.k.c.bg_accent)
                    .center()
                    .child(text("Aa").font(p.k.ty.ui).color(p.k.c.text_base)),
                format!("Corner radius {radius:.0} px"),
            )
        }
        Preview::Padding => {
            let padding = value.clamp(0.0, 32.0);
            (
                el().key("preview-art")
                    .w(180.0)
                    .h(64.0)
                    .radius(8.0)
                    .fill(p.k.c.bg_deep)
                    .padding(padding)
                    .child(
                        el().w_full()
                            .h_full()
                            .radius(6.0)
                            .fill(p.k.c.bg_accent)
                            .center()
                            .child(text("Aa").font(p.k.ty.ui).color(p.k.c.text_base)),
                    ),
                format!("Inner padding {padding:.0} px"),
            )
        }
        Preview::FontSize => {
            let size = value.clamp(10.0, 40.0);
            (
                el().key("preview-art").center().child(
                    text("Aa")
                        .font(TextStyle::new(size, 600.0))
                        .color(p.k.c.text_base),
                ),
                format!("Font size {size:.0} px"),
            )
        }
        Preview::FontWeight => {
            let weight = value.clamp(300.0, 800.0);
            (
                el().key("preview-art").center().child(
                    text("Aa")
                        .font(TextStyle::new(28.0, weight))
                        .color(p.k.c.text_base),
                ),
                format!("Font weight {weight:.0}"),
            )
        }
        Preview::Alpha => {
            let alpha = (value / 100.0).clamp(0.0, 1.0);
            (
                el().key("preview-art")
                    .w(140.0)
                    .h(56.0)
                    .radius(8.0)
                    .fill(p.k.c.bg_accent.alpha(alpha))
                    .center()
                    .child(text("Aa").font(p.k.ty.ui).color(p.k.c.text_base)),
                format!("Alpha {value:.0}%"),
            )
        }
        Preview::Dimension => {
            let fraction = (value / spec.max).clamp(0.0, 1.0);
            let scaled = 16.0 + fraction * 184.0;
            (
                el().key("preview-art")
                    .w(220.0)
                    .h(56.0)
                    .radius(8.0)
                    .fill(p.k.c.layer_02)
                    .center()
                    .child(
                        el().w(scaled)
                            .h(40.0)
                            .radius(6.0)
                            .fill(p.k.c.bg_accent)
                            .center()
                            .child(text("Aa").font(p.k.ty.ui).color(p.k.c.text_base)),
                    ),
                "Preview scaled".to_owned(),
            )
        }
        Preview::BubbleGap => {
            let gap = value.clamp(0.0, 32.0);
            let bubble = || {
                el().w(46.0)
                    .h(40.0)
                    .radius(8.0)
                    .fill(p.k.c.bg_accent)
                    .center()
                    .child(text("A").font(p.k.ty.ui).color(p.k.c.text_base))
            };
            (
                row()
                    .key("preview-art")
                    .gap(gap)
                    .center()
                    .child(bubble())
                    .child(bubble()),
                format!("Gap {gap:.0} px"),
            )
        }
        Preview::KeyRow => {
            let count = (value.round() as usize).clamp(1, 12);
            let mut keys = row().key("preview-art").gap(6.0).center();
            for i in 0..count {
                let label = char::from_u32('A' as u32 + i as u32)
                    .unwrap_or('A')
                    .to_string();
                keys = keys.child(
                    el().key(format!("preview-key-{i}"))
                        .w(26.0)
                        .h(34.0)
                        .radius(4.0)
                        .fill(p.k.c.bg_accent)
                        .center()
                        .child(text(label).font(p.k.ty.small).color(p.k.c.text_base)),
                );
            }
            (keys, format!("{value:.0} keys"))
        }
        Preview::Timeline => {
            let fraction = ((value - spec.min) / (spec.max - spec.min)).clamp(0.0, 1.0);
            let marker = fraction * 200.0;
            (
                col()
                    .key("preview-art")
                    .gap(10.0)
                    .center()
                    .child(
                        el().w(220.0).h(6.0).radius(3.0).fill(p.k.c.layer_02).child(
                            el().w(marker.max(4.0))
                                .h(6.0)
                                .radius(3.0)
                                .fill(p.k.c.bg_accent),
                        ),
                    )
                    .child(
                        row()
                            .gap(10.0)
                            .center()
                            .child(
                                text(format_numeric(spec.min, spec.decimals))
                                    .font(DESCRIPTION)
                                    .color(p.k.c.text_faint),
                            )
                            .child(
                                text(format_numeric(value, spec.decimals))
                                    .font(p.k.ty.ui)
                                    .color(p.k.c.text_base),
                            )
                            .child(
                                text(format_numeric(spec.max, spec.decimals))
                                    .font(DESCRIPTION)
                                    .color(p.k.c.text_faint),
                            ),
                    ),
                format!(
                    "{} {}{}",
                    spec.label,
                    format_numeric(value, spec.decimals),
                    spec.unit
                ),
            )
        }
        Preview::FloatOffset => {
            let offset = (value / spec.max * 140.0).clamp(0.0, 140.0);
            (
                el().key("preview-art")
                    .w(230.0)
                    .h(56.0)
                    .radius(8.0)
                    .fill(p.k.c.layer_02)
                    .child(
                        el().w(40.0)
                            .h(36.0)
                            .radius(6.0)
                            .fill(p.k.c.bg_accent)
                            .absolute(12.0, 10.0),
                    )
                    .child(
                        el().w(40.0)
                            .h(36.0)
                            .radius(6.0)
                            .fill(p.k.c.bg_accent.alpha(0.55))
                            .absolute(12.0 + offset, 10.0),
                    ),
                format!("Offset {value:.0} pt"),
            )
        }
    };
    col()
        .key("numeric-preview")
        .role("group")
        .w_full()
        .h(132.0)
        .radius(p.k.radius.lg)
        .fill(p.k.c.layer_01)
        .border(p.hair, p.k.c.border_weak)
        .px(12.0)
        .py(8.0)
        .gap(8.0)
        .center()
        .child(art.instant_changes())
        .child(
            text(caption)
                .key("preview-caption")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
}

fn numeric_dialog_body(p: Paint, s: &Settings, spec: &NumericSpec) -> El {
    let value = (spec.get)(&s.config);
    let range = format!(
        "{}{} to {}{}",
        format_numeric(spec.min, spec.decimals),
        spec.unit,
        format_numeric(spec.max, spec.decimals),
        spec.unit,
    );
    col()
        .key("dialog-body")
        .gap(8.0)
        .child(
            text("The preview follows the value as you edit it")
                .font(DESCRIPTION)
                .color(p.k.c.text_muted),
        )
        .child(preview_stage(p, spec, value))
        .child(editable_stepper_row(
            p,
            spec.key,
            spec.label,
            value,
            spec.unit,
            spec.min,
            spec.max,
            spec.step,
            spec.decimals,
            &s.numeric_edit,
            |s| &s.numeric_edit,
            |s| &mut s.numeric_edit,
            spec.set,
        ))
        .child(
            text(range)
                .key("numeric-range")
                .font(DESCRIPTION)
                .color(p.k.c.text_faint),
        )
        .child({
            let reset = spec.reset;
            let get = spec.get;
            let decimals = spec.decimals;
            Button::new("Reset to default")
                .variant(ButtonVariant::Neutral)
                .on_press(move |s: &mut Settings| {
                    reset(s);
                    s.numeric_edit
                        .replace_text(format_numeric(get(&s.config), decimals));
                    save(s);
                })
                .build(p.k)
                .key("numeric-reset")
        })
}

fn dialog_panel(
    p: Paint,
    key: &'static str,
    title: &str,
    body: El,
    footer: El,
    width: f32,
    max_body_h: f32,
) -> El {
    let mut panel = col()
        .key(key)
        .role("dialog")
        .label(title)
        .w(width)
        .pt(18.0)
        .px(18.0)
        .pb(14.0)
        .gap(12.0)
        .radius(p.k.radius.xl)
        .fill(p.k.c.bg_base)
        .border(p.hair, p.k.c.border_weak)
        .on_press(|_: &mut Settings| {})
        .child(
            text(title)
                .key("dialog-title")
                .font(p.k.ty.body_medium)
                .color(p.k.c.text_base),
        )
        .child(
            col()
                .key("dialog-scroll")
                .max_h(max_body_h)
                .min_h(0.0)
                .gap(4.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(body),
        )
        .child(footer);
    for shadow in &p.k.elevation.overlay {
        panel = panel.box_shadow(*shadow);
    }
    panel
}

fn dialog_overlays(
    p: Paint,
    s: &Settings,
    reduced_motion: bool,
    falloff_plot: [f32; 2],
    falloff_slider: f32,
) -> Vec<El> {
    let Some(kind) = s.dialog else {
        return Vec::new();
    };
    let mut layers = Vec::new();
    let (key, title, body, width) = match kind {
        DialogKind::Motion => ("motion-dialog", "Motion", motion_dialog_body(p, s), 520.0),
        DialogKind::ConfigureFreeFloat => (
            "configure-free-float-dialog",
            "Configure free float",
            configure_free_float_body(p, s),
            520.0,
        ),
        DialogKind::Numeric(target) => {
            let spec = numeric_spec(target).expect("missing numeric spec");
            (
                "numeric-dialog",
                spec.label,
                numeric_dialog_body(p, s, spec),
                640.0,
            )
        }
        DialogKind::ChoiceSeparator => (
            "separator-dialog",
            "Separator",
            separator_dialog_body(p, s),
            520.0,
        ),
        DialogKind::ChoiceComboOrder => (
            "combo-order-dialog",
            "Combo order",
            combo_order_dialog_body(p, s),
            520.0,
        ),
        DialogKind::Separation => (
            "separation-dialog",
            "Separation",
            separation_dialog_body(p, s, &mut layers),
            520.0,
        ),
        DialogKind::CombineOptions => (
            "combine-options-dialog",
            "Combine chords",
            combine_options_body(p, s),
            440.0,
        ),
        DialogKind::DedupOptions => (
            "dedup-options-dialog",
            "Deduplicate repeats",
            dedup_options_body(p, s),
            440.0,
        ),
        DialogKind::Falloff => (
            "falloff-dialog",
            "Falloff",
            falloff_dialog_body(p, s, reduced_motion, falloff_plot, falloff_slider),
            560.0,
        ),
        DialogKind::Colours => (
            "colours-dialog",
            "Colours",
            colours_dialog_body(p, s),
            520.0,
        ),
    };
    let child = !s.dialog_stack.is_empty();
    let footer_label = if child { "Back" } else { "Done" };
    let footer_action: fn(&mut Settings) = if child { back_dialog } else { close_dialog };
    let footer_key = if kind == DialogKind::Falloff {
        "falloff-done"
    } else {
        "dialog-done"
    };
    let done = Button::new(footer_label)
        .variant(ButtonVariant::Neutral)
        .on_press(footer_action)
        .build(p.k)
        .key(footer_key)
        .default_button();
    let footer = if kind == DialogKind::Falloff {
        row()
            .key("dialog-footer")
            .justify_between()
            .child(falloff_reset_button(p))
            .child(done)
    } else {
        row().key("dialog-footer").justify_end().child(done)
    };
    let max_body_h = if kind == DialogKind::Falloff {
        FALLOFF_BODY_MAX_H
    } else {
        360.0
    };
    let panel = dialog_panel(p, key, title, body, footer, width, max_body_h);
    let layer = |key: &'static str| {
        el().key(key)
            .role("none")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
    };
    let mut out = vec![
        layer("dialog-scrim")
            .fill(p.k.c.scrim)
            .on_press(dismiss_dialog),
        layer("dialog-layer")
            .center()
            .child(panel.modal(true, dismiss_dialog)),
    ];
    out.append(&mut layers);
    out
}

#[cfg(test)]
mod tests {
    use rune::Env;
    use rune::Key;
    use rune::KeyEvent;
    use rune::Mods;
    use rune::Runtime;

    use super::*;
    use crate::config::Anchor;

    fn sim_bubbles<S>(rt: &Runtime<S>) -> Vec<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .filter(|e| {
                e.key.as_deref().is_some_and(|key| {
                    key.strip_prefix("combo-")
                        .or_else(|| key.strip_prefix("key-"))
                        .is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
                })
            })
            .collect()
    }

    #[test]
    fn each_pane_builds_with_the_hex_theme() {
        for pane in [
            Pane::General,
            Pane::Placement,
            Pane::Appearance,
            Pane::Behavior,
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            assert!(rt.find("settings").is_some(), "pane {pane:?} did not build");
            assert!(
                rt.find("pane-header").is_some(),
                "pane {pane:?} has no header"
            );
            assert!(rt.find("Save").is_none(), "the Save button was not removed");
            assert!(rt.find("brand").is_none(), "the title was not removed");
        }
    }

    #[test]
    fn general_pane_has_status_and_presets_cards() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::General;
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            for key in [
                "general",
                "status",
                "presets",
                "preset-builtin-Balanced",
                "preset-builtin-Minimal",
                "preset-builtin-Presentation",
                "preset-builtin-Trail",
                "preset-name",
                "preset-save",
            ] {
                assert!(
                    rt.find(key).is_some(),
                    "General pane is missing {key} at {size:?}"
                );
            }
        }
    }

    #[test]
    fn builtin_preset_rows_have_numbered_layout_and_built_in_pills() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::General;
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            let elements = rt.elements();

            let mut built_in_pills = 0;
            for (index, preset) in presets::builtin().iter().enumerate() {
                let row_key = format!("preset-builtin-{}", preset.name);
                let row = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(&row_key))
                    .unwrap_or_else(|| panic!("{row_key} missing at {size:?}"));
                assert_eq!(row.role, "button", "{row_key} is not clickable");
                assert_eq!(row.label.as_deref(), Some(preset.name));

                let pill = elements
                    .iter()
                    .find(|e| {
                        e.path.starts_with(&row.path)
                            && e.role == "status"
                            && e.label.as_deref() == Some("Built in")
                    })
                    .unwrap_or_else(|| panic!("{row_key} has no Built in pill at {size:?}"));
                built_in_pills += 1;
                assert_eq!(
                    pill.text.as_deref(),
                    None,
                    "pill label lives on its child text"
                );

                let digit = elements
                    .iter()
                    .find(|e| e.path.starts_with(&row.path) && e.key.as_deref() == Some("digit"))
                    .unwrap_or_else(|| panic!("{row_key} has no number badge"));
                assert_eq!(
                    digit.text.as_deref(),
                    Some((index + 1).to_string().as_str())
                );
            }
            assert_eq!(
                built_in_pills, 4,
                "expected four Built in pills at {size:?}"
            );
        }
    }

    #[test]
    fn active_preset_is_derived_from_config_at_startup() {
        let balanced = Settings::from_config(presets::builtin()[0].config.clone());
        assert_eq!(
            balanced.active_preset.as_deref(),
            Some("Balanced"),
            "startup did not detect the Balanced preset"
        );
        let presentation = Settings::from_config(presets::builtin()[2].config.clone());
        assert_eq!(
            presentation.active_preset.as_deref(),
            Some("Presentation"),
            "startup did not detect the Presentation preset"
        );
        let default = Settings::from_config(Config::default());
        assert_eq!(
            default.active_preset, None,
            "the default config must not match any built-in preset"
        );
    }

    #[test]
    fn active_preset_indicator_marks_only_the_applied_row() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::General;
            s.selected_builtin = 3;
            apply_builtin_to_settings(&mut s);
            assert_eq!(s.active_preset.as_deref(), Some("Trail"));

            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            let elements = rt.elements();

            let active: Vec<_> = elements
                .iter()
                .filter(|e| {
                    e.key
                        .as_deref()
                        .is_some_and(|k| k.starts_with("preset-active-"))
                })
                .collect();
            assert_eq!(
                active.len(),
                1,
                "expected exactly one Active pill at {size:?}, got {}",
                active.len()
            );
            let pill = active[0];
            assert_eq!(pill.key.as_deref(), Some("preset-active-Trail"));
            assert_eq!(pill.role, "status");
            assert_eq!(pill.label.as_deref(), Some("Active"));

            let trail_row = elements
                .iter()
                .find(|e| e.key.as_deref() == Some("preset-builtin-Trail"))
                .expect("Trail row missing");
            assert!(
                pill.path.starts_with(&trail_row.path),
                "Active pill is not on the Trail row"
            );
            for preset in presets::builtin() {
                let row_key = format!("preset-builtin-{}", preset.name);
                let row = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(&row_key))
                    .unwrap_or_else(|| panic!("{row_key} missing"));
                let marked = elements
                    .iter()
                    .any(|e| e.path.starts_with(&row.path) && e.label.as_deref() == Some("Active"));
                assert_eq!(
                    marked,
                    preset.name == "Trail",
                    "{row_key} Active marker wrong at {size:?}"
                );
            }
        }
    }

    #[test]
    fn active_preset_indicator_works_on_user_rows() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets = vec!["my-preset".to_owned()];
        s.active_preset = Some("my-preset".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();

        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("preset-user-my-preset"))
            .expect("user row missing");
        let states: Vec<_> = elements
            .iter()
            .filter(|e| e.path.starts_with(&row.path) && e.role == "status")
            .collect();
        assert_eq!(states.len(), 2, "expected Active and Custom pills");
        assert!(
            states
                .iter()
                .any(|e| e.key.as_deref() == Some("preset-active-my-preset")
                    && e.label.as_deref() == Some("Active"))
        );
        assert!(states.iter().any(|e| e.label.as_deref() == Some("Custom")));
    }

    #[test]
    fn user_preset_rows_are_differentiated_from_builtins() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets = vec!["my-preset".to_owned()];
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();

        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("preset-user-my-preset"))
            .expect("user preset row missing");
        let pill = elements
            .iter()
            .find(|e| e.path.starts_with(&row.path) && e.role == "status")
            .expect("user preset row has no pill");
        assert_ne!(
            pill.label.as_deref(),
            Some("Built in"),
            "user preset is mislabelled built-in"
        );
        assert_eq!(pill.label.as_deref(), Some("Custom"));
    }

    #[test]
    fn preset_rows_share_one_height() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::General;
            s.user_presets = vec!["my-preset".to_owned()];
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);

            let heights: Vec<f32> = rt
                .elements()
                .into_iter()
                .filter(|e| e.role == "button")
                .filter(|e| {
                    e.key.as_deref().is_some_and(|key| {
                        key.starts_with("preset-builtin-") || key.starts_with("preset-user-")
                    })
                })
                .map(|e| e.rect[3])
                .collect();

            assert!(
                heights.len() >= 5,
                "expected builtin and user preset rows at {size:?}, got {heights:?}"
            );
            let min = heights.iter().copied().fold(f32::INFINITY, f32::min);
            let max = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            assert!(
                (max - min).abs() < 1.0,
                "preset rows must share one height at {size:?}: {heights:?}"
            );
            assert!(
                (min - PRESET_ROW_H).abs() < 1.0,
                "preset row height must be {PRESET_ROW_H}: {heights:?}"
            );
        }
    }

    fn unique_preset_name(tag: &str) -> String {
        format!(
            "zz-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    }

    #[test]
    fn only_user_preset_rows_render_a_delete_button() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets = vec!["my-preset".to_owned()];
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(
            rt.find("preset-delete-my-preset").is_some(),
            "user preset row needs a delete button"
        );
        for preset in presets::builtin() {
            assert!(
                rt.find(&format!("preset-delete-{}", preset.name)).is_none(),
                "builtin preset {} must not be deletable",
                preset.name
            );
        }
    }

    #[test]
    fn pressing_delete_does_not_apply_the_preset() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets = vec!["ghost-preset".to_owned()];
        s.active_preset = Some("ghost-preset".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let before = toml::to_string_pretty(&rt.state.config).unwrap();

        let (x, y) = rt
            .find("preset-delete-ghost-preset")
            .expect("delete button missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(
            rt.state.status.as_deref(),
            Some("preset not found: ghost-preset"),
            "the delete control must handle the press, not the row's apply handler"
        );
        assert_eq!(
            toml::to_string_pretty(&rt.state.config).unwrap(),
            before,
            "the row's apply handler must not run when delete is pressed"
        );
        assert_eq!(rt.state.active_preset.as_deref(), Some("ghost-preset"));
    }

    #[test]
    fn deleting_a_user_preset_removes_it_and_keeps_config() {
        let name = unique_preset_name("delete");
        let preset_cfg = Config {
            max_keys: 11,
            ..Default::default()
        };
        presets::save_user_preset(&name, &preset_cfg).unwrap();

        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets = vec![name.clone()];
        s.active_preset = Some(name.clone());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let before = toml::to_string_pretty(&rt.state.config).unwrap();

        let (x, y) = rt
            .find(&format!("preset-delete-{name}"))
            .expect("delete button missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert!(
            !rt.state.user_presets.iter().any(|n| n == &name),
            "deleted preset still listed: {:?}",
            rt.state.user_presets
        );
        assert!(
            rt.state.active_preset.is_none(),
            "active preset not cleared"
        );
        assert_eq!(
            rt.state.status.as_deref(),
            Some(format!("Deleted preset {name}.").as_str())
        );
        assert_eq!(
            toml::to_string_pretty(&rt.state.config).unwrap(),
            before,
            "deleting a preset must not apply its config"
        );
        assert!(matches!(
            presets::load_user_preset(&name),
            Err(presets::PresetError::NotFound(_))
        ));
    }

    #[test]
    fn preset_save_row_fits_inside_the_card_at_minimum_width() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets.clear();
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let section = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("presets"))
            .expect("presets section missing");
        let card = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("card") && e.path.starts_with(&section.path))
            .expect("presets card missing");
        for key in ["preset-name", "preset-save"] {
            let el = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("{key} missing"));
            assert!(
                el.rect[0] >= card.rect[0] - 1.0
                    && el.rect[0] + el.rect[2] <= card.rect[0] + card.rect[2] + 1.0,
                "{key} {:?} escapes card {:?}",
                el.rect,
                card.rect
            );
        }
    }

    #[test]
    fn preset_save_row_is_inside_scroll_viewport_at_minimum_width() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.user_presets.clear();
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let viewport = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("pane-scroll"))
            .expect("pane-scroll missing");
        let save = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("preset-save"))
            .expect("preset-save missing");
        let viewport_bottom = viewport.rect[1] + viewport.rect[3];
        let save_bottom = save.rect[1] + save.rect[3];
        assert!(
            save.rect[1] >= viewport.rect[1] - 1.0 && save_bottom <= viewport_bottom + 1.0,
            "preset-save {:?} is outside the scroll viewport {:?}",
            save.rect,
            viewport.rect
        );
        assert_eq!(
            save.visible, save.rect,
            "preset-save is clipped by the viewport"
        );
    }

    #[test]
    fn preset_rows_have_hover_feedback_without_changing_detail() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let before = rt.elements();
        let row_before = before
            .iter()
            .find(|e| e.key.as_deref() == Some("preset-builtin-Balanced"))
            .expect("row missing");
        let title_before = before
            .iter()
            .find(|e| e.path.starts_with(&row_before.path) && e.key.as_deref() == Some("title"))
            .expect("title missing");
        let detail_before = before
            .iter()
            .find(|e| e.path.starts_with(&row_before.path) && e.key.as_deref() == Some("detail"))
            .expect("detail missing");
        assert_eq!(row_before.hover, 0.0, "row starts hovered");

        let (x, y) = rt.find("preset-builtin-Balanced").expect("row not found");
        rt.pointer_move(x, y);
        rt.frame(0.016);
        let after = rt.elements();
        let row_after = after
            .iter()
            .find(|e| e.key.as_deref() == Some("preset-builtin-Balanced"))
            .expect("row missing after hover");
        let title_after = after
            .iter()
            .find(|e| e.path.starts_with(&row_after.path) && e.key.as_deref() == Some("title"))
            .expect("title missing after hover");
        let detail_after = after
            .iter()
            .find(|e| e.path.starts_with(&row_after.path) && e.key.as_deref() == Some("detail"))
            .expect("detail missing after hover");

        assert!(row_after.hover > 0.5, "preset row does not report hover");
        assert_ne!(
            title_after.text_color, title_before.text_color,
            "title does not brighten on hover"
        );
        assert_eq!(
            detail_after.text_color, detail_before.text_color,
            "detail should stay muted on hover"
        );
    }

    #[test]
    fn preset_name_field_is_about_220_points() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let input = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("preset-name"))
            .expect("preset-name missing");
        assert!(
            (215.0..=225.0).contains(&input.rect[2]),
            "preset name field is {}pt wide, expected ~220",
            input.rect[2]
        );
    }

    fn status_runtime(
        size: (f32, f32),
        daemon: Option<&str>,
        overlay: Option<&str>,
        note: Option<&str>,
    ) -> Runtime<Settings> {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        s.daemon_status = daemon.map(str::to_owned);
        s.overlay_status = overlay.map(str::to_owned);
        s.status = note.map(str::to_owned);
        let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
        rt.frame(0.0);
        rt
    }

    fn status_text(rt: &Runtime<Settings>, key: &str) -> String {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .and_then(|e| e.text)
            .unwrap_or_else(|| panic!("{key} missing"))
    }

    fn status_buttons_in(rt: &Runtime<Settings>, row_key: &str) -> Vec<rune::ElementInfo> {
        let row = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(row_key))
            .unwrap_or_else(|| panic!("{row_key} missing"));
        rt.elements()
            .into_iter()
            .filter(|e| {
                !e.exiting && e.role == "button" && e.path.starts_with(&row.path) && e.key.is_some()
            })
            .collect()
    }

    #[test]
    fn general_rows_sit_on_the_pane_gutter() {
        for size in [MIN_SETTINGS_SIZE, SETTINGS_SIZE] {
            let rt = status_runtime(size, Some("active"), Some("active"), None);
            let elements = rt.elements();
            let column = elements
                .iter()
                .find(|e| e.key.as_deref() == Some("content-column"))
                .expect("content-column missing");
            let gutter = column.rect[0] + GUTTER;

            let mut general_lefts = Vec::new();
            for key in ["daemon-row", "overlay-row"] {
                let row = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
                    .unwrap_or_else(|| panic!("{key} missing at {size:?}"));
                let content_left = row.rect[0] + ROW_PX;
                assert!(
                    (content_left - gutter).abs() <= 1.0,
                    "{key} at {size:?} starts its content at {content_left:.1}, expected {gutter:.1}"
                );
                general_lefts.push(row.rect[0]);
            }
            assert!(
                (general_lefts[0] - general_lefts[1]).abs() < 1.0,
                "both status rows share a left edge: {general_lefts:?}"
            );

            let status_card = elements
                .iter()
                .find(|e| {
                    e.key.as_deref() == Some("card")
                        && e.path.starts_with(
                            &elements
                                .iter()
                                .find(|sec| sec.key.as_deref() == Some("status"))
                                .expect("status section missing")
                                .path,
                        )
                })
                .expect("status card missing");
            let restart = elements
                .iter()
                .find(|e| e.key.as_deref() == Some("overlay-restart") && !e.exiting)
                .expect("overlay-restart missing");
            let trailing =
                status_card.rect[0] + status_card.rect[2] - (restart.rect[0] + restart.rect[2]);
            assert!(
                (trailing - ROW_PX).abs() <= 1.0,
                "the overlay actions end {trailing:.1} from the card edge, expected {ROW_PX}"
            );

            let mut behavior_lefts = Vec::new();
            let mut behavior = Settings::from_config(Config::default());
            behavior.pane = Pane::Behavior;
            let mut rt = Runtime::new(behavior, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            let behavior_elements = rt.elements();
            let behavior_column = behavior_elements
                .iter()
                .find(|e| e.key.as_deref() == Some("content-column"))
                .expect("content-column missing");
            for key in ["show-modifiers", "key-lifetime"] {
                let row = behavior_elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
                    .unwrap_or_else(|| panic!("{key} missing at {size:?}"));
                let content_left = row.rect[0] + ROW_PX;
                assert!(
                    (content_left - (behavior_column.rect[0] + GUTTER)).abs() <= 1.0,
                    "{key} at {size:?} starts its content at {content_left:.1}"
                );
                behavior_lefts.push(row.rect[0]);
            }
            assert!(
                (general_lefts[0] - behavior_lefts[0]).abs() < 1.0,
                "General and Behavior cards must start at the same x: {general_lefts:?} {behavior_lefts:?}"
            );
        }
    }

    #[test]
    fn daemon_and_overlay_status_are_stacked_rows() {
        let rt = status_runtime(MIN_SETTINGS_SIZE, Some("active"), Some("active"), None);
        let elements = rt.elements();
        let card = elements
            .iter()
            .find(|e| {
                e.key.as_deref() == Some("card")
                    && e.path.starts_with(
                        &elements
                            .iter()
                            .find(|s| s.key.as_deref() == Some("status"))
                            .expect("status section missing")
                            .path,
                    )
            })
            .expect("status card missing");
        let daemon = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("daemon-row") && !e.exiting)
            .expect("daemon-row missing");
        let overlay = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("overlay-row") && !e.exiting)
            .expect("overlay-row missing");

        assert!(
            (daemon.rect[0] - overlay.rect[0]).abs() < 1.0,
            "the rows start at the same x: {:?} vs {:?}",
            daemon.rect,
            overlay.rect
        );
        assert!(
            overlay.rect[1] >= daemon.rect[1] + daemon.rect[3],
            "Overlay must sit below Daemon, not beside it: {:?} vs {:?}",
            daemon.rect,
            overlay.rect
        );
        for row in [daemon, overlay] {
            assert!(
                (row.rect[2] - card.rect[2]).abs() < 1.0,
                "the rows span the card: {:?} in {:?}",
                row.rect,
                card.rect
            );
            assert!(
                (row.rect[3] - ROW_H_DESCRIBED).abs() < 0.5,
                "a described row is {ROW_H_DESCRIBED} tall, got {}",
                row.rect[3]
            );
        }
    }

    #[test]
    fn builtin_presets_differ_from_current_config() {
        let defaults = Config::default();
        for preset in presets::builtin() {
            assert_ne!(
                preset.config.max_keys, defaults.max_keys,
                "{} matches the current default",
                preset.name
            );
        }
    }

    #[test]
    fn applying_a_builtin_preset_installs_it_without_a_disk_write() {
        let mut s = Settings::from_config(Config::default());
        s.selected_builtin = 3;
        let name = apply_builtin_to_settings(&mut s);
        let preset = &presets::builtin()[3];
        assert_eq!(name, preset.name);
        assert_eq!(s.config.max_keys, preset.config.max_keys);
        assert_eq!(s.config.motion, preset.config.motion);
        assert_eq!(s.config.font_size, preset.config.font_size);
        assert_eq!(
            s.workspace_id_edit.text,
            s.config
                .workspace_id
                .map(|id| id.to_string())
                .unwrap_or_default()
        );
    }

    #[test]
    fn daemon_controls_live_in_the_general_pane_not_the_nav() {
        let rt = status_runtime(SETTINGS_SIZE, Some("active"), Some("inactive"), None);

        assert!(rt.find("nav/footer").is_none(), "nav still has a footer");
        assert!(
            rt.find("daemon-row").is_some(),
            "the daemon row is not in the General pane"
        );
        assert!(
            rt.find("overlay-actions").is_some(),
            "the overlay buttons are not in the General pane"
        );
        assert!(
            rt.find("nav/overlay-actions").is_none(),
            "the overlay buttons are still in nav"
        );
    }

    #[test]
    fn status_card_shows_both_dots_and_the_overlay_actions() {
        let rt = status_runtime(
            SETTINGS_SIZE,
            Some("active"),
            Some("inactive"),
            Some("Applied preset test. Saved"),
        );

        for key in [
            "daemon-row",
            "daemon-row-dot",
            "overlay-row",
            "overlay-row-dot",
            "overlay-actions",
            "overlay-start",
            "overlay-restart",
            "status-note",
        ] {
            assert!(rt.find(key).is_some(), "General pane is missing {key}");
        }
        assert!(
            rt.find("daemon-actions").is_none(),
            "the old button row is gone"
        );
        assert!(
            rt.find("overlay-stop").is_none(),
            "an inactive overlay offers Start, not Stop"
        );
    }

    #[test]
    fn status_dot_fill_matches_hex_success_fg() {
        let kit = rune_theme_opencode::kit(true);
        let expected_active = kit.c.success.fg;
        let expected_inactive = kit.c.text_muted;

        let rt = status_runtime(SETTINGS_SIZE, Some("active"), Some("inactive"), None);
        let dots: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| {
                !e.exiting
                    && (e.key.as_deref() == Some("daemon-row-dot")
                        || e.key.as_deref() == Some("overlay-row-dot"))
            })
            .collect();
        let active = dots
            .iter()
            .find(|e| e.key.as_deref() == Some("daemon-row-dot"))
            .expect("daemon dot missing");
        let inactive = dots
            .iter()
            .find(|e| e.key.as_deref() == Some("overlay-row-dot"))
            .expect("overlay dot missing");
        assert_eq!(
            active.fill, expected_active,
            "active dot must use success.fg"
        );
        assert_eq!(
            inactive.fill, expected_inactive,
            "inactive dot must use text_muted"
        );
        assert_eq!(active.rect[2], 8.0, "the dot is 8 wide");
        assert_eq!(active.rect[3], 8.0, "the dot is 8 tall");
    }

    #[test]
    fn overlay_buttons_fit_inside_the_general_card() {
        fn assert_fit(rt: &Runtime<Settings>, keys: &[&str]) {
            let elements = rt.elements();
            let card = elements
                .iter()
                .find(|e| {
                    e.key.as_deref() == Some("card")
                        && e.path.starts_with(
                            &elements
                                .iter()
                                .find(|s| s.key.as_deref() == Some("status"))
                                .expect("status section missing")
                                .path,
                        )
                })
                .expect("status card missing");
            for key in keys {
                let button = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(*key) && !e.exiting)
                    .unwrap_or_else(|| panic!("{key} missing"));
                assert!(
                    button.rect[0] >= card.rect[0] - 1.0
                        && button.rect[0] + button.rect[2] <= card.rect[0] + card.rect[2] + 1.0,
                    "{key} button {:?} escapes card {:?}",
                    button.rect,
                    card.rect
                );
                assert!(
                    button.rect[1] >= card.rect[1] - 1.0
                        && button.rect[1] + button.rect[3] <= card.rect[1] + card.rect[3] + 1.0,
                    "{key} button {:?} escapes card {:?}",
                    button.rect,
                    card.rect
                );
            }
        }

        for size in [MIN_SETTINGS_SIZE, SETTINGS_SIZE] {
            let rt = status_runtime(size, Some("active"), Some("inactive"), None);
            assert_fit(&rt, &["overlay-start", "overlay-restart"]);

            let rt = status_runtime(size, Some("active"), Some("active"), None);
            assert_fit(&rt, &["overlay-stop", "overlay-restart"]);

            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::General;
            s.overlay_status = Some("active".to_owned());
            s.pending_action = Some(ClientAction::Restart);
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            assert_fit(&rt, &["overlay-stop", "overlay-restart"]);
        }
    }

    #[test]
    fn daemon_row_offers_no_action() {
        for status in [Some("active"), Some("inactive"), None] {
            let rt = status_runtime(MIN_SETTINGS_SIZE, status, Some("inactive"), None);
            let buttons = status_buttons_in(&rt, "daemon-row");
            assert!(
                buttons.is_empty(),
                "the daemon is read-only: {:?}",
                buttons.iter().map(|b| b.key.clone()).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn overlay_row_offers_only_the_toggle_and_restart() {
        let rt = status_runtime(MIN_SETTINGS_SIZE, Some("active"), Some("inactive"), None);
        let keys: Vec<String> = status_buttons_in(&rt, "overlay-row")
            .iter()
            .map(|e| e.key.clone().unwrap_or_default())
            .collect();
        assert_eq!(keys, vec!["overlay-start", "overlay-restart"], "{keys:?}");
        let labels: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| {
                !e.exiting
                    && e.path.starts_with(
                        &rt.elements()
                            .into_iter()
                            .find(|r| r.key.as_deref() == Some("overlay-row"))
                            .expect("overlay-row missing")
                            .path,
                    )
                    && e.text.is_some()
            })
            .filter_map(|e| e.text)
            .collect();
        assert_eq!(labels, vec!["Overlay", "Not running", "Start", "Restart"]);

        let rt = status_runtime(MIN_SETTINGS_SIZE, Some("active"), Some("active"), None);
        let keys: Vec<String> = status_buttons_in(&rt, "overlay-row")
            .iter()
            .map(|e| e.key.clone().unwrap_or_default())
            .collect();
        assert_eq!(keys, vec!["overlay-stop", "overlay-restart"], "{keys:?}");
    }

    #[test]
    fn status_row_hints_follow_the_three_state_vocabulary() {
        for (daemon, overlay, running, not_running) in [
            (Some("active"), Some("inactive"), "Running", "Not running"),
            (Some("active"), Some("failed"), "Running", "Not running"),
            (None, None, "Checking", "Checking"),
        ] {
            let rt = status_runtime(MIN_SETTINGS_SIZE, daemon, overlay, None);
            assert_eq!(
                status_text(&rt, "daemon-row-title"),
                "Daemon",
                "daemon title"
            );
            assert_eq!(
                status_text(&rt, "overlay-row-title"),
                "Overlay",
                "overlay title"
            );
            assert_eq!(
                status_text(&rt, "daemon-row-hint"),
                running,
                "daemon hint for {daemon:?}"
            );
            assert_eq!(
                status_text(&rt, "overlay-row-hint"),
                not_running,
                "overlay hint for {overlay:?}"
            );
        }
    }

    #[test]
    fn status_note_gets_its_own_line_only_when_set() {
        let rt = status_runtime(MIN_SETTINGS_SIZE, Some("active"), Some("active"), None);
        assert!(
            rt.find("status-note").is_none(),
            "no notice, no line: the card must not reserve an empty row"
        );

        let note = "Applied preset test. Saved";
        let rt = status_runtime(
            MIN_SETTINGS_SIZE,
            Some("active"),
            Some("inactive"),
            Some(note),
        );
        let elements = rt.elements();
        let card = elements
            .iter()
            .find(|e| {
                e.key.as_deref() == Some("card")
                    && e.path.starts_with(
                        &elements
                            .iter()
                            .find(|s| s.key.as_deref() == Some("status"))
                            .expect("status section missing")
                            .path,
                    )
            })
            .expect("status card missing");
        let overlay = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("overlay-row") && !e.exiting)
            .expect("overlay-row missing");
        let line = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("status-note") && !e.exiting)
            .expect("status-note missing");

        assert_eq!(line.text.as_deref(), Some(note), "the notice is shown");
        assert!(
            (line.rect[0] - card.rect[0]).abs() < 1.0 && (line.rect[2] - card.rect[2]).abs() < 1.0,
            "the notice spans the card: {:?} in {:?}",
            line.rect,
            card.rect
        );
        assert!(
            line.rect[1] >= overlay.rect[1] + overlay.rect[3],
            "the notice sits on its own line: {:?} vs {:?}",
            line.rect,
            overlay.rect
        );
    }

    #[test]
    fn overlay_actions_drive_the_bgrun_service_units() {
        assert_eq!(
            client_action_spec(ClientAction::Start),
            (SYSTEMCTL, START_ARGS)
        );
        assert_eq!(
            client_action_spec(ClientAction::Stop),
            (SYSTEMCTL, STOP_ARGS)
        );
        assert_eq!(
            client_action_spec(ClientAction::Restart),
            (SYSTEMCTL, RESTART_ARGS)
        );
        for args in [START_ARGS, STOP_ARGS, RESTART_ARGS] {
            assert_eq!(
                args.last().copied(),
                Some("bgrun-hyprstroke.service"),
                "the overlay unit is bgrun-hyprstroke.service: {args:?}"
            );
            assert!(
                !args.contains(&"hyprstroked"),
                "the overlay buttons must never touch the root daemon: {args:?}"
            );
        }
        assert_eq!(ROOT_STATUS_ARGS.last().copied(), Some("hyprstroked"));
        assert_eq!(
            CLIENT_STATUS_ARGS.last().copied(),
            Some("bgrun-hyprstroke.service")
        );
    }

    #[test]
    fn dedupe_letters_says_it_is_off_by_default() {
        assert!(
            !Config::default().dedupe_letters,
            "the description claims the default is off, so it must be"
        );
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.config.deduplicate_repeated_bubbles = true;
        s.dialog = Some(DialogKind::DedupOptions);
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("dedupe-letters") && !e.exiting)
            .expect("dedupe-letters row missing");
        let texts: Vec<String> = elements
            .iter()
            .filter(|e| !e.exiting && e.text.is_some() && e.path.starts_with(&row.path))
            .filter_map(|e| e.text.clone())
            .collect();
        assert!(
            texts
                .iter()
                .any(|t| t == "Dedupe repeated letters (default off)"),
            "the row must say it is off by default: {texts:?}"
        );
        assert!(texts.iter().any(|t| t == "Letters"), "{texts:?}");
    }

    #[test]
    fn client_actions_use_absolute_paths_and_fixed_args() {
        for action in [
            ClientAction::Start,
            ClientAction::Stop,
            ClientAction::Restart,
        ] {
            let (program, args) = client_action_spec(action);
            assert!(
                program.starts_with('/'),
                "{action:?} uses relative program {program}"
            );
            assert!(
                args.iter().all(|arg| !arg.contains(' ')),
                "{action:?} has a shell-like arg"
            );
        }
        let client = client_binary();
        let (program, args) = (
            bgrun_binary(),
            ["add", "hyprstroke", "-r", "--", client.as_str()],
        );
        assert!(program.starts_with('/'));
        assert!(args.contains(&client.as_str()));
        assert!(SYSTEMCTL.starts_with('/'));
        assert!(ROOT_STATUS_ARGS.contains(&"hyprstroked"));
    }

    #[test]
    fn stop_and_restart_require_confirmation() {
        assert!(needs_confirmation(ClientAction::Stop, None));
        assert!(needs_confirmation(ClientAction::Restart, None));
        assert!(!needs_confirmation(
            ClientAction::Stop,
            Some(ClientAction::Stop)
        ));
        assert!(!needs_confirmation(ClientAction::Start, None));
    }

    #[test]
    fn anchor_edits_rebuild_the_six_variants() {
        let mut s = Settings::from_config(Config::default());
        s.set_vertical_edge(true);
        s.set_horizontal_edge(2);
        assert_eq!(s.config.anchor, Anchor::TopRight);

        s.set_vertical_edge(false);
        assert_eq!(s.config.anchor, Anchor::BottomRight);
    }

    #[test]
    fn editing_gap_clears_the_spacing_alias() {
        let config = Config {
            spacing: Some(9.0),
            ..Default::default()
        };
        let mut s = Settings::from_config(config);
        assert_eq!(
            s.config.gap(),
            9.0,
            "spacing alias masks gap before the edit"
        );

        s.set_gap(14.0);

        assert_eq!(s.config.gap(), 14.0, "gap edit did not take effect");
        assert_eq!(s.config.spacing, None, "spacing alias was not cleared");
    }

    #[test]
    fn slider_zero_means_automatic_surface_size() {
        let mut s = Settings::from_config(Config::default());
        s.set_width(540.0);
        assert_eq!(s.config.width, Some(540.0));
        s.set_width(0.0);
        assert_eq!(s.config.width, None);
    }

    #[test]
    fn opacity_fade_zero_means_default_lifetime() {
        let mut s = Settings::from_config(Config::default());
        s.set_opacity_fade_ms(800.0);
        assert_eq!(s.config.opacity_fade_ms, Some(800));
        s.set_opacity_fade_ms(0.0);
        assert_eq!(s.config.opacity_fade_ms, None);
    }

    #[test]
    fn edits_survive_a_toml_round_trip() {
        let mut s = Settings::from_config(Config::default());
        s.set_horizontal_edge(0);
        s.set_vertical_edge(true);
        s.set_opacity(0.6);
        s.set_max_keys(12.0);
        s.set_color_modifiers(true);
        s.set_font_family(1);
        s.set_min_bubble_width(160.0);
        s.set_key_orientation(1);
        s.set_opacity_mode(2);

        let dir =
            std::env::temp_dir().join(format!("hyprstroke-settings-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        Config::save(&path, &s.config).unwrap();
        let loaded = Config::load(&path).unwrap();

        assert_eq!(loaded.anchor, Anchor::TopLeft);
        assert_eq!(loaded.opacity, 0.6);
        assert_eq!(loaded.max_keys, 12);
        assert!(loaded.color_modifiers);
        assert_eq!(loaded.font_family, FontFamily::Mono);
        assert_eq!(loaded.min_bubble_width, Some(160.0));
        assert_eq!(loaded.key_orientation, KeyOrientation::Vertical);
        assert_eq!(loaded.opacity_mode, OpacityMode::ByTime);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn new_mode_controls_render_in_their_panes() {
        for (pane, keys) in [
            (
                Pane::Placement,
                vec!["cursor-corner", "workspace-mode", "workspace-id"],
            ),
            (Pane::Appearance, vec!["text-align", "min-bubble-width"]),
            (
                Pane::Behavior,
                vec![
                    "descriptive-key-names",
                    "translate-shifted-keys",
                    "lowercase-unshifted-letters",
                    "combo-order",
                    "separation-section",
                    "separation-gap-ms",
                    "separation-size",
                    "separator",
                    "motion",
                    "float-velocity",
                    "float-direction",
                ],
            ),
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            for key in keys {
                assert!(rt.find(key).is_some(), "{pane:?} is missing {key}");
            }
        }
    }

    #[test]
    fn combine_chords_control_and_setter() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("combine-chords").is_some());

        let mut s = Settings::from_config(Config::default());
        assert!(!s.config.combine_chords);
        s.set_combine_chords(true);
        assert!(s.config.combine_chords);
        s.set_combine_chords(false);
        assert!(!s.config.combine_chords);
    }

    #[test]
    fn deduplicate_repeated_bubbles_control_and_setter() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("deduplicate-repeated-bubbles").is_some());

        let mut s = Settings::from_config(Config::default());
        assert!(!s.config.deduplicate_repeated_bubbles);
        s.set_deduplicate_repeated_bubbles(true);
        assert!(s.config.deduplicate_repeated_bubbles);
        s.set_deduplicate_repeated_bubbles(false);
        assert!(!s.config.deduplicate_repeated_bubbles);
    }

    #[test]
    fn search_filters_settings_across_panes() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);

        let (x, y) = rt
            .find("settings-search")
            .expect("settings-search is missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        for ch in "dedup".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }

        assert!(
            rt.find("search-result-0").is_some(),
            "expected a Deduplicate repeats search result"
        );
        assert!(rt.find("nav-Behavior").is_none(), "nav should be replaced");

        let (x, y) = rt.find("search-result-0").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.pane, Pane::Behavior);
        assert!(rt.state.search.text.is_empty(), "search should be cleared");
        assert!(rt.find("nav-Behavior").is_some());
    }

    #[test]
    fn search_shows_no_results_for_unknown_query() {
        let mut s = Settings::from_config(Config::default());
        s.search = TextEdit::new("zzzznope".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("search-no-results").is_some());
        assert!(rt.find("search-result-0").is_none());
    }

    #[test]
    fn selecting_a_search_result_highlights_the_target_row() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);

        let (x, y) = rt
            .find("settings-search")
            .expect("settings-search is missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        for ch in "dedup".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }

        let (x, y) = rt.find("search-result-0").expect("search result missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(rt.state.pane, Pane::Behavior);
        assert_eq!(
            rt.state.highlighted_row.as_deref(),
            Some("deduplicate-repeated-bubbles"),
            "the selected setting must stay highlighted after the search closes"
        );
    }

    #[test]
    fn highlighted_setting_row_uses_the_accent_fill() {
        let expected = rune_theme_opencode::kit(true).c.info.bg;
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.highlighted_row = Some("deduplicate-repeated-bubbles".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let elements = rt.elements();
        let highlighted = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("deduplicate-repeated-bubbles"))
            .expect("highlighted row missing");
        let plain = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("descriptive-key-names"))
            .expect("plain row missing");
        assert_eq!(
            highlighted.fill, expected,
            "highlighted row must use info.bg"
        );
        assert_ne!(
            highlighted.fill, plain.fill,
            "a highlighted row must differ from a normal row"
        );
    }

    #[test]
    fn nav_press_clears_the_highlighted_row() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Appearance;
        s.highlighted_row = Some("font-size".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt.find("nav-Behavior").expect("nav-Behavior missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(
            rt.state.highlighted_row, None,
            "navigating away must clear the search highlight"
        );
    }

    #[test]
    fn pane_switch_is_instant_on_the_first_frame() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let (x, y) = rt
            .find("nav-Behavior")
            .expect("Behavior nav item is missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.pane, Pane::Behavior);

        let (_, opacity) = rt
            .presented("combine-chords")
            .expect("new pane row is missing");
        assert!(
            opacity >= 0.99,
            "new pane row faded in instead of settling on the first frame: {opacity}"
        );
    }

    #[test]
    fn nav_items_have_icons() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        for label in ["General", "Placement", "Appearance", "Behavior"] {
            let key = format!("nav-icon-{label}");
            assert!(rt.find(&key).is_some(), "missing {key}");
        }
    }

    #[test]
    fn nav_items_match_hex_sidebar_rows() {
        // Hex: NAV_ROW_HEIGHT = 28.0, nav_item .h(28.0).px(6.0); sidebar .pl(10.0)
        // (hex/src/rune_ui/sidebar.rs:188, :531, :226).
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let elements = rt.elements();
        for label in ["General", "Placement", "Appearance", "Behavior"] {
            let key = format!("nav-{label}");
            let item = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key.as_str()))
                .unwrap_or_else(|| panic!("{key} missing"));
            assert!(
                (item.rect[3] - NAV_ROW_H).abs() < 1.0,
                "{key} height {} must be {NAV_ROW_H}",
                item.rect[3]
            );
            assert!(
                (item.rect[3] - 28.0).abs() < 1.0,
                "{key} must use Hex's 28pt row height, got {}",
                item.rect[3]
            );
            assert!(
                (item.rect[0] - 10.0).abs() < 1.0,
                "{key} left edge {} must sit at Hex's 10pt sidebar padding",
                item.rect[0]
            );
        }

        let search = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("settings-search"))
            .expect("search field missing");
        assert!(
            (search.rect[0] - 10.0).abs() < 1.0,
            "search must start at 10pt, got {}",
            search.rect[0]
        );
        assert!(
            (search.rect[2] - (NAV_WIDTH - 16.0)).abs() < 1.0,
            "search width {} must fit pl(10)/pr(6) inside {NAV_WIDTH}",
            search.rect[2]
        );
    }

    #[test]
    fn labels_and_controls_do_not_overlap() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::Placement;
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            let elements = rt.elements();

            for (row_key, label) in [
                ("anchor-source", "Follow"),
                ("cursor-corner", "Cursor corner"),
            ] {
                let text_path = format!("/{row_key}/");
                let text = elements
                    .iter()
                    .find(|e| {
                        e.key.as_deref() == Some("text")
                            && e.path.contains(&text_path)
                            && e.path.ends_with("/text")
                    })
                    .unwrap_or_else(|| panic!("text for {row_key} missing"));
                let control = elements
                    .iter()
                    .find(|e| e.role == "combobox" && e.label.as_deref() == Some(label))
                    .unwrap_or_else(|| panic!("{label} combobox missing"));
                let text_right = text.rect[0] + text.rect[2];
                assert!(
                    text_right <= control.rect[0] + 1.0,
                    "{label} at {size:?}: text right {text_right:.1} overlaps control left {:.1}",
                    control.rect[0]
                );
            }
        }
    }

    #[test]
    fn setting_rows_have_section_icons() {
        for (pane, keys) in [
            (
                Pane::Placement,
                ["row-icon-vertical-edge", "row-icon-workspace-mode"].as_slice(),
            ),
            (
                Pane::Appearance,
                ["row-icon-font-size", "row-icon-colours"].as_slice(),
            ),
            (
                Pane::Behavior,
                [
                    "row-icon-combine-chords",
                    "row-icon-deduplicate-repeated-bubbles",
                ]
                .as_slice(),
            ),
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            for key in keys {
                assert!(rt.find(key).is_some(), "missing {key} in {pane:?}");
            }
        }
    }

    #[test]
    fn setting_labels_start_next_to_their_icons() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();

        for key in ["combine-chords", "deduplicate-repeated-bubbles"] {
            let icon_key = format!("row-icon-{key}");
            let icon = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(icon_key.as_str()))
                .unwrap_or_else(|| panic!("missing {icon_key}"));
            let row_path = format!("/{key}/");
            let text = elements
                .iter()
                .find(|e| {
                    e.key.as_deref() == Some("text")
                        && e.path.contains(&row_path)
                        && e.path.ends_with("/text")
                })
                .unwrap_or_else(|| panic!("missing text column for {key}"));

            let gap = text.rect[0] - (icon.rect[0] + icon.rect[2]);
            assert!(
                (0.0..=ICON_LEAD + LABEL_GAP).contains(&gap),
                "{key}: text starts {gap:.1}pt after the icon; label is not left-aligned (icon {:?}, text {:?})",
                icon.rect,
                text.rect
            );
        }
    }

    #[test]
    fn segmented_controls_stay_inside_the_card() {
        for size in [SETTINGS_SIZE, MIN_SETTINGS_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::Placement;
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            let elements = rt.elements();

            for (_row_key, label) in [
                ("workspace-mode", "Show on"),
                ("cursor-corner", "Cursor corner"),
            ] {
                let control = elements
                    .iter()
                    .find(|e| e.role == "combobox" && e.label.as_deref() == Some(label))
                    .unwrap_or_else(|| panic!("{label} combobox missing at {size:?}"));
                let card = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some("card") && control.path.starts_with(&e.path))
                    .unwrap_or_else(|| panic!("card enclosing {label} missing at {size:?}"));

                let control_right = control.rect[0] + control.rect[2];
                let card_right = card.rect[0] + card.rect[2];
                assert!(
                    control_right <= card_right - ROW_PX + 1.0,
                    "{label} at {size:?}: control right {control_right:.1} exceeds card right {card_right:.1} minus ROW_PX {ROW_PX}"
                );
            }

            assert!(
                elements
                    .iter()
                    .any(|e| e.role == "combobox" && e.label.as_deref() == Some("Show on")),
                "Show on dropdown missing at {size:?}"
            );
        }
    }

    #[test]
    fn select_controls_render_the_current_value() {
        for (pane, label, value) in [
            (Pane::Placement, "Horizontal alignment", "Center"),
            (Pane::Placement, "Cursor corner", "Bottom right"),
            (Pane::Appearance, "Opacity mode", "Static"),
            (Pane::Behavior, "Drift direction", "Up"),
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            let elements = rt.elements();
            let control = elements
                .iter()
                .find(|element| {
                    element.role == "combobox" && element.label.as_deref() == Some(label)
                })
                .unwrap_or_else(|| panic!("{label} combobox missing in {pane:?}"));
            assert!(
                elements.iter().any(|element| {
                    element.text.as_deref() == Some(value)
                        && element.path.starts_with(&control.path)
                }),
                "{label} does not show the current value {value}"
            );
        }
    }

    #[test]
    fn key_mode_setters_mutate_config() {
        let mut s = Settings::from_config(Config::default());
        s.set_descriptive_key_names(true);
        s.set_translate_shifted_keys(true);
        s.set_separate_by_max_keys(true);
        s.set_space_separation(1);
        s.set_separate_by_time(false);
        s.set_enter_separation(1);
        s.set_min_bubble_width(140.0);
        s.set_text_align(2);
        s.set_combo_order(1);
        s.set_separation_gap_ms(400.0);
        s.set_separation_size(6.0);
        s.set_separator(1);
        s.set_motion(1);
        s.set_float_velocity(240.0);
        s.set_float_direction(3);
        s.set_anchor_source(1);
        s.set_cursor_corner(2);
        s.set_workspace_mode(2);
        s.set_workspace_id(Some(-7));

        assert!(s.config.descriptive_key_names);
        assert!(s.config.translate_shifted_keys);
        assert!(s.config.separate_by_max_keys);
        assert!(s.config.separate_by_space);
        assert!(!s.config.separate_by_time);
        assert!(s.config.separate_by_enter);
        assert_eq!(s.config.min_bubble_width, Some(140.0));
        assert_eq!(s.config.text_align, TextAlign::Right);
        assert_eq!(s.config.combo_order, ComboOrder::Left);
        assert_eq!(s.config.separation_gap_ms, 400);
        assert_eq!(s.config.separation_size, 6);
        assert_eq!(s.config.separator, "·");
        assert_eq!(s.config.motion, Motion::FreeFloat);
        assert_eq!(s.config.free_float_velocity, 240.0);
        assert_eq!(s.config.free_float_direction, FloatDirection::Right);
        assert_eq!(s.config.anchor_source, AnchorSource::Cursor);
        assert_eq!(s.config.cursor_anchor_corner, CursorCorner::BottomLeft);
        assert_eq!(s.config.workspace_mode, WorkspaceMode::Specific);
        assert_eq!(s.config.workspace_id, Some(-7));
    }

    #[test]
    fn minimum_bubble_width_zero_uses_the_font_floor() {
        let mut s = Settings::from_config(Config::default());
        s.set_min_bubble_width(120.0);
        assert_eq!(s.config.min_bubble_width, Some(120.0));
        s.set_min_bubble_width(0.0);
        assert_eq!(s.config.min_bubble_width, None);
    }

    #[test]
    fn workspace_id_accepts_blank_and_negative_ids() {
        assert_eq!(parse_workspace_id(""), None);
        assert_eq!(parse_workspace_id("   "), None);
        assert_eq!(parse_workspace_id("11"), Some(11));
        assert_eq!(parse_workspace_id(" -7 "), Some(-7));
        assert_eq!(parse_workspace_id("nope"), None);
    }

    #[test]
    fn workspace_mode_index_round_trips() {
        for (index, mode) in [
            (0, WorkspaceMode::All),
            (1, WorkspaceMode::FollowCurrent),
            (2, WorkspaceMode::Specific),
        ] {
            let mut s = Settings::from_config(Config::default());
            s.set_workspace_mode(index);
            assert_eq!(s.config.workspace_mode, mode);
            assert_eq!(workspace_mode_index(mode), index);
        }
    }

    #[test]
    fn removed_offset_controls_do_not_render() {
        for pane in [Pane::Placement, Pane::Appearance, Pane::Behavior] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            for key in ["offset-x", "offset-y", "cursor-offset-x", "cursor-offset-y"] {
                assert!(rt.find(key).is_none(), "{pane:?} still renders {key}");
            }
        }
    }

    #[test]
    fn proto_states_map_to_the_expected_dialogs() {
        for (value, expected) in [
            ("rows", (Pane::Behavior, None)),
            ("motion", (Pane::Behavior, Some(DialogKind::Motion))),
            ("separation", (Pane::Behavior, None)),
            (
                "freefloat",
                (Pane::Behavior, Some(DialogKind::ConfigureFreeFloat)),
            ),
            (
                "fontsize",
                (Pane::Appearance, Some(DialogKind::Numeric("font-size"))),
            ),
            (
                "numeric-fontsize",
                (Pane::Appearance, Some(DialogKind::Numeric("font-size"))),
            ),
            (
                "numeric-radius",
                (Pane::Appearance, Some(DialogKind::Numeric("radius"))),
            ),
            (
                "numeric-gap",
                (Pane::Appearance, Some(DialogKind::Numeric("gap"))),
            ),
            (
                "choice-combo",
                (Pane::Behavior, Some(DialogKind::ChoiceComboOrder)),
            ),
            ("falloff", (Pane::Appearance, Some(DialogKind::Falloff))),
        ] {
            assert_eq!(proto_state_from_str(value), Some(expected), "{value}");
        }
        assert_eq!(proto_state_from_str("unknown"), None);
    }

    #[test]
    fn every_prototype_dialog_renders_a_centered_panel() {
        for (kind, key) in [
            (DialogKind::Motion, "motion-dialog"),
            (
                DialogKind::ConfigureFreeFloat,
                "configure-free-float-dialog",
            ),
            (DialogKind::Numeric("radius"), "numeric-dialog"),
            (DialogKind::ChoiceSeparator, "separator-dialog"),
            (DialogKind::ChoiceComboOrder, "combo-order-dialog"),
            (DialogKind::Falloff, "falloff-dialog"),
            (DialogKind::Colours, "colours-dialog"),
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::Behavior;
            s.dialog = Some(kind);
            let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            let panel = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("{key} missing"));
            assert_eq!(panel.role, "dialog", "{key} is not a dialog");
            assert!(rt.find("dialog-scrim").is_some(), "{key} has no scrim");
            assert!(rt.find("dialog-footer").is_some(), "{key} has no footer");
        }
    }

    #[test]
    fn done_closes_the_dialog() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Motion);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("dialog-done").expect("Done button missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.dialog, None);
        assert!(rt.state.dialog_stack.is_empty());
    }

    #[test]
    fn configure_launcher_opens_a_child_and_back_returns_to_the_parent() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Motion);
        s.config.motion = Motion::FreeFloat;
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt
            .find("configure-free-float-launcher")
            .expect("Configure launcher missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.dialog, Some(DialogKind::ConfigureFreeFloat));
        assert_eq!(rt.state.dialog_stack, vec![DialogKind::Motion]);

        let (x, y) = rt.find("dialog-done").expect("Back button missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.dialog, Some(DialogKind::Motion));
        assert!(rt.state.dialog_stack.is_empty());
    }

    #[test]
    fn clicking_a_dialog_row_opens_the_dialog_and_clears_the_highlight() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.highlighted_row = Some("separation".to_owned());
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (px, py) = rt.find("pane-scroll").expect("pane scroll missing");
        rt.wheel(px, py, -600.0);
        rt.frame(0.0);

        let (x, y) = rt.find("separation").expect("dialog row missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(
            rt.state.dialog,
            Some(DialogKind::Separation),
            "Separation opens its dialog"
        );
        assert_eq!(rt.state.highlighted_row, None);
    }

    #[test]
    fn numeric_values_are_boxed_inputs_with_attached_units() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();

        let mut box_rights = Vec::new();
        let mut unit_lefts = Vec::new();
        for key in ["key-lifetime", "float-velocity"] {
            let find = |suffix: &str| {
                let target = format!("{key}-{suffix}");
                elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(target.as_str()))
                    .unwrap_or_else(|| panic!("{target} missing"))
            };
            let value = find("value");
            let unit = find("unit");

            assert_eq!(
                value.role, "textbox",
                "a numeric value must look like an editable field"
            );
            assert_ne!(
                unit.role, "textfield",
                "the unit must not be editable ({key})"
            );
            assert!(
                unit.rect[0] >= value.rect[0] - 1.0
                    && unit.rect[0] + unit.rect[2] <= value.rect[0] + value.rect[2] + 1.0,
                "{key}: the unit must sit inside the value field, unit {:?} field {:?}",
                unit.rect,
                value.rect
            );
            let rule = format!("{key}-rule");
            assert!(
                elements
                    .iter()
                    .all(|e| e.key.as_deref() != Some(rule.as_str())),
                "{key}: a visible divider must not be drawn"
            );
            box_rights.push(value.rect[0] + value.rect[2]);
            unit_lefts.push(unit.rect[0]);
        }
        assert!(
            (box_rights[0] - box_rights[1]).abs() < 1.0,
            "the value box must end at the same x on every row: {box_rights:?}"
        );
        assert!(
            (unit_lefts[0] - unit_lefts[1]).abs() < 1.0,
            "the unit must start at the same x on every row: {unit_lefts:?}"
        );

        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Appearance;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let find = |suffix: &str| {
            let target = format!("radius-{suffix}");
            elements
                .iter()
                .find(|e| e.key.as_deref() == Some(target.as_str()))
                .unwrap_or_else(|| panic!("{target} missing"))
        };
        let value = find("value");
        let unit = find("unit");
        assert!(
            unit.rect[0] >= value.rect[0] - 1.0
                && unit.rect[0] + unit.rect[2] <= value.rect[0] + value.rect[2] + 1.0,
            "radius: the unit must sit inside the value field"
        );
        assert!(
            (value.rect[0] + value.rect[2] - box_rights[0]).abs() < 1.0,
            "the value box must align across panes"
        );
        assert!(
            (unit.rect[0] - unit_lefts[0]).abs() < 1.0,
            "the unit must align across panes: radius {} vs behavior {unit_lefts:?}",
            unit.rect[0]
        );
    }

    #[test]
    fn stepper_unit_sits_inside_the_value_box() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Numeric("float-velocity"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let find = |suffix: &str| {
            let target = format!("float-velocity-{suffix}");
            elements
                .iter()
                .find(|e| e.key.as_deref() == Some(target.as_str()))
                .unwrap_or_else(|| panic!("{target} missing"))
        };
        let value = find("value");
        let unit = find("unit");
        assert_eq!(value.role, "textbox");
        assert_ne!(
            unit.role, "textfield",
            "the stepper unit must not be editable"
        );
        assert!(
            unit.rect[0] >= value.rect[0] - 1.0
                && unit.rect[0] + unit.rect[2] <= value.rect[0] + value.rect[2] + 1.0,
            "the stepper unit must sit inside the value box"
        );
        assert!(
            elements
                .iter()
                .all(|e| e.key.as_deref() != Some("float-velocity-rule")),
            "a visible divider must not be drawn"
        );
    }

    #[test]
    fn numeric_inputs_right_align_the_value() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Numeric("float-velocity"));
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt
            .find("float-velocity-value")
            .expect("numeric value field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Backspace,
            mods: Mods::default(),
        });
        rt.frame(0.0);

        let field = rt
            .elements()
            .into_iter()
            .find(|e| e.caret.is_some())
            .expect("focused numeric field missing");
        let caret_x = field.caret.unwrap()[0];
        let right = field.rect[0] + field.rect[2];
        assert!(
            caret_x >= right - 6.0,
            "numeric value must be right-aligned: caret {caret_x} vs field right {right}"
        );
    }

    #[test]
    fn free_float_stepper_shows_a_non_editable_px_per_second_unit() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::Numeric("float-velocity"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let unit = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("float-velocity-unit"))
            .expect("velocity unit missing");
        assert_eq!(unit.text.as_deref(), Some("px/s"));
        assert_ne!(unit.role, "textfield", "the unit must not be editable");
    }

    #[test]
    fn dialog_panel_and_footer_fit_at_the_minimum_window_size() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Numeric("radius"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let panel = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("numeric-dialog"))
            .expect("dialog panel missing");
        let footer = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("dialog-footer"))
            .expect("dialog footer missing");

        assert!(panel.rect[0] >= 0.0 && panel.rect[1] >= 0.0);
        assert!(panel.rect[0] + panel.rect[2] <= MIN_SETTINGS_SIZE.0 + 1.0);
        assert!(panel.rect[1] + panel.rect[3] <= MIN_SETTINGS_SIZE.1 + 1.0);
        assert!(
            footer.rect[1] >= panel.rect[1]
                && footer.rect[1] + footer.rect[3] <= panel.rect[1] + panel.rect[3] + 1.0,
            "the footer must stay inside the dialog panel"
        );
    }

    #[test]
    fn lowercase_unshifted_letters_setter_mutates_config() {
        let mut s = Settings::from_config(Config::default());
        assert!(!s.config.lowercase_unshifted_letters);
        s.set_lowercase_unshifted_letters(true);
        assert!(s.config.lowercase_unshifted_letters);
        s.set_lowercase_unshifted_letters(false);
        assert!(!s.config.lowercase_unshifted_letters);
    }

    #[test]
    fn chord_hold_ms_row_lives_in_the_combine_chords_dialog() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::CombineOptions);
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        assert!(
            elements
                .iter()
                .any(|e| e.key.as_deref() == Some("chord-hold-ms-value")),
            "combine dialog has no chord hold time input"
        );
        assert!(
            elements
                .iter()
                .any(|e| e.key.as_deref() == Some("chord-hold-ms-unit")),
            "combine dialog has no chord hold time unit"
        );
        assert!(
            elements
                .iter()
                .any(|e| e.key.as_deref() == Some("combine-require-modifier-switch")),
            "combine dialog lost its existing modifier switch"
        );
    }

    #[test]
    fn chord_hold_ms_setter_mutates_config() {
        let mut s = Settings::from_config(Config::default());
        assert_eq!(s.config.chord_hold_ms, 150);
        s.set_chord_hold_ms(400.0);
        assert_eq!(s.config.chord_hold_ms, 400);
        s.set_chord_hold_ms(-5.0);
        assert_eq!(s.config.chord_hold_ms, 0);
    }

    #[test]
    fn lowercase_row_is_dimmed_but_operable_without_combine_chords() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let switch = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("lowercase-unshifted-letters-switch"))
            .expect("lowercase switch missing");
        assert!(
            switch.focusable,
            "a dimmed row is an indicator, so its switch stays operable"
        );
        let (x, y) = rt
            .find("lowercase-unshifted-letters-switch")
            .expect("lowercase switch missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(
            rt.state.config.lowercase_unshifted_letters,
            "pressing the dimmed switch must apply the setting"
        );
        assert_eq!(rt.state.dialog, None);
    }

    #[test]
    fn lowercase_switch_is_enabled_with_combine_chords() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.config.combine_chords = true;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let switch = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("lowercase-unshifted-letters-switch"))
            .expect("lowercase switch missing");
        assert!(
            switch.focusable,
            "the switch must be usable once Combine chords is on"
        );
    }

    #[test]
    fn lowercase_switch_applies_the_setting() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.config.combine_chords = true;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        for expected in [true, false] {
            let (x, y) = rt
                .find("lowercase-unshifted-letters-switch")
                .expect("lowercase switch missing");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
            assert_eq!(rt.state.config.lowercase_unshifted_letters, expected);
        }
    }

    struct DependencyCase {
        row: &'static str,
        control: &'static str,
        requires: &'static str,
        description: &'static str,
        pane: Pane,
        dialog: Option<DialogKind>,
        off: fn(&mut Config),
        on: fn(&mut Config),
    }

    fn no_separation(c: &mut Config) {
        c.separate_by_max_keys = false;
        c.separate_by_space = false;
        c.separate_by_time = false;
        c.separate_by_enter = false;
    }

    fn dependency_cases() -> Vec<DependencyCase> {
        vec![
            DependencyCase {
                row: "color-modifiers",
                control: "color-modifiers-switch",
                requires: "Show modifiers",
                description: "Modifier key colors",
                pane: Pane::Behavior,
                dialog: None,
                off: |c| c.show_modifiers = false,
                on: |c| c.show_modifiers = true,
            },
            DependencyCase {
                row: "lowercase-unshifted-letters",
                control: "lowercase-unshifted-letters-switch",
                requires: "Combine chords",
                description: "Lowercase letters without Shift",
                pane: Pane::Behavior,
                dialog: None,
                off: |c| c.combine_chords = false,
                on: |c| c.combine_chords = true,
            },
            DependencyCase {
                row: "combine-require-modifier",
                control: "combine-require-modifier-switch",
                requires: "Combine chords",
                description: "Only combine chords starting with a modifier",
                pane: Pane::Behavior,
                dialog: Some(DialogKind::CombineOptions),
                off: |c| c.combine_chords = false,
                on: |c| c.combine_chords = true,
            },
            DependencyCase {
                row: "chord-hold-ms",
                control: "chord-hold-ms-value",
                requires: "Combine chords",
                description: "How long a held key waits for the next before it is its own bubble",
                pane: Pane::Behavior,
                dialog: Some(DialogKind::CombineOptions),
                off: |c| c.combine_chords = false,
                on: |c| c.combine_chords = true,
            },
            DependencyCase {
                row: "dedupe-between-bubbles",
                control: "dedupe-between-bubbles-switch",
                requires: "Deduplicate repeats",
                description: "Dedupe across separate bubbles",
                pane: Pane::Behavior,
                dialog: Some(DialogKind::DedupOptions),
                off: |c| c.deduplicate_repeated_bubbles = false,
                on: |c| c.deduplicate_repeated_bubbles = true,
            },
            DependencyCase {
                row: "dedupe-letters",
                control: "dedupe-letters-switch",
                requires: "Deduplicate repeats",
                description: "Dedupe repeated letters (default off)",
                pane: Pane::Behavior,
                dialog: Some(DialogKind::DedupOptions),
                off: |c| c.deduplicate_repeated_bubbles = false,
                on: |c| c.deduplicate_repeated_bubbles = true,
            },
            DependencyCase {
                row: "separation-gap-ms",
                control: "separation-gap-ms-value",
                requires: "Separate by time gap",
                description: "Idle time before a new bubble",
                pane: Pane::Behavior,
                dialog: None,
                off: |c| c.separate_by_time = false,
                on: |c| c.separate_by_time = true,
            },
            DependencyCase {
                row: "separation-size",
                control: "separation-size-value",
                requires: "Separate by key count",
                description: "Keys before a new bubble",
                pane: Pane::Behavior,
                dialog: None,
                off: |c| c.separate_by_max_keys = false,
                on: |c| c.separate_by_max_keys = true,
            },
            DependencyCase {
                row: "separator",
                control: "separator-trigger",
                requires: "Separate by",
                description: "Character between keys in a bubble",
                pane: Pane::Behavior,
                dialog: None,
                off: no_separation,
                on: |c| c.separate_by_max_keys = true,
            },
        ]
    }

    fn dependency_runtime(case: &DependencyCase, dependency_on: bool) -> Runtime<Settings> {
        dependency_runtime_at(case, dependency_on, SETTINGS_SIZE)
    }

    fn dependency_runtime_at(
        case: &DependencyCase,
        dependency_on: bool,
        size: (f32, f32),
    ) -> Runtime<Settings> {
        let mut cfg = Config::default();
        if dependency_on {
            (case.on)(&mut cfg);
        } else {
            (case.off)(&mut cfg);
        }
        let mut s = Settings::from_config(cfg);
        s.pane = case.pane;
        s.user_presets.clear();
        if let Some(kind) = case.dialog {
            s.dialog = Some(kind);
        }
        let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
        rt.frame(0.0);
        rt
    }

    /// A text field reports its input as a focusable descendant, a switch as itself.
    fn control_is_focusable(elements: &[rune::ElementInfo], control_key: &str) -> bool {
        let control = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(control_key))
            .unwrap_or_else(|| panic!("{control_key} control missing"));
        elements
            .iter()
            .any(|e| e.path.starts_with(&control.path) && e.focusable)
    }

    fn row_and_note<'a>(
        elements: &'a [rune::ElementInfo],
        row_key: &str,
    ) -> (&'a rune::ElementInfo, Option<&'a rune::ElementInfo>) {
        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(row_key))
            .unwrap_or_else(|| panic!("{row_key} row missing"));
        let note = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("requires") && e.path.starts_with(&row.path));
        (row, note)
    }

    #[test]
    fn dependent_rows_render_dimmed_with_a_quoted_requirement_note() {
        let dim = rune_theme_opencode::kit(true).c.text_muted;
        for case in dependency_cases() {
            let rt = dependency_runtime(&case, false);
            let elements = rt.elements();
            let (row, note) = row_and_note(&elements, case.row);
            let expected = format!("Requires \"{}\" to be on", case.requires);
            assert_eq!(
                note.and_then(|e| e.text.clone()).as_deref(),
                Some(expected.as_str()),
                "{} requirement note",
                case.row
            );

            let label = row.label.clone().expect("row label");
            let title = elements
                .iter()
                .find(|e| e.path.starts_with(&row.path) && e.text.as_deref() == Some(&label))
                .unwrap_or_else(|| panic!("{} title missing", case.row));
            assert_eq!(
                title.text_color,
                Some(dim),
                "{} title must use the dimmed text token",
                case.row
            );
            assert!(
                !elements.iter().any(|e| e.path.starts_with(&row.path)
                    && e.role == "text"
                    && e.text.as_deref() == Some(case.description)),
                "{} must swap its description for the note, not show both",
                case.row
            );
            let description_and_note: Vec<String> = elements
                .iter()
                .filter(|e| e.path.starts_with(&row.path) && e.role == "text")
                .filter_map(|e| e.text.clone())
                .filter(|text| text == case.description || text.starts_with("Requires \""))
                .collect();
            assert_eq!(
                description_and_note.len(),
                1,
                "{} must show one line, either the description or the note: {description_and_note:?}",
                case.row
            );

            assert!(
                control_is_focusable(&elements, case.control),
                "{} control must stay operable while dimmed",
                case.row
            );
            assert!(
                (row.rect[3] - ROW_H_DESCRIBED).abs() < 1.0,
                "{} must stay {ROW_H_DESCRIBED} high while dimmed: {:?}",
                case.row,
                row.rect
            );
        }
    }
    #[test]
    fn dependent_rows_are_enabled_with_their_dependency_on() {
        let ink = rune_theme_opencode::kit(true).c.text_base;
        for case in dependency_cases() {
            let rt = dependency_runtime(&case, true);
            let elements = rt.elements();
            let (row, note) = row_and_note(&elements, case.row);
            assert!(
                note.is_none(),
                "{} must not show a requirement note when enabled",
                case.row
            );

            let label = row.label.clone().expect("row label");
            let title = elements
                .iter()
                .find(|e| e.path.starts_with(&row.path) && e.text.as_deref() == Some(&label))
                .unwrap_or_else(|| panic!("{} title missing", case.row));
            assert_eq!(
                title.text_color,
                Some(ink),
                "{} title must return to the normal text token",
                case.row
            );

            assert!(
                control_is_focusable(&elements, case.control),
                "{} control must be usable once the dependency is on",
                case.row
            );
        }
    }

    #[test]
    fn enabled_dependent_controls_apply_their_setting() {
        const TALL: (f32, f32) = (980.0, 2200.0);
        let case = dependency_cases()
            .into_iter()
            .find(|case| case.row == "dedupe-letters")
            .expect("dedupe-letters case");
        let mut rt = dependency_runtime_at(&case, true, TALL);
        let (x, y) = rt.find("dedupe-letters-switch").expect("switch missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.config.dedupe_letters, "switch must apply");

        let case = dependency_cases()
            .into_iter()
            .find(|case| case.row == "separation-gap-ms")
            .expect("gap case");
        let mut rt = dependency_runtime_at(&case, true, TALL);
        let (x, y) = rt
            .find("separation-gap-ms-value")
            .expect("gap field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        for ch in "500".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }
        assert_eq!(rt.state.config.separation_gap_ms, 500, "field must commit");

        let case = dependency_cases()
            .into_iter()
            .find(|case| case.row == "separator")
            .expect("separator case");
        let mut rt = dependency_runtime_at(&case, true, TALL);
        let (x, y) = rt.find("separator-trigger").expect("trigger missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let (x, y) = rt.find("option1").expect("middle dot option missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.config.separator, "·", "select must apply");
    }

    #[test]
    fn dimmed_controls_still_apply_their_setting() {
        const TALL: (f32, f32) = (980.0, 2200.0);
        let find = |row: &str| {
            dependency_cases()
                .into_iter()
                .find(|case| case.row == row)
                .unwrap_or_else(|| panic!("{row} case"))
        };

        let case = find("dedupe-letters");
        let mut rt = dependency_runtime_at(&case, false, TALL);
        let (x, y) = rt.find(case.control).expect("switch missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(
            rt.state.config.dedupe_letters,
            "a dimmed switch must still apply its setting"
        );

        let case = find("separation-gap-ms");
        let mut rt = dependency_runtime_at(&case, false, TALL);
        let before = rt.state.config.separation_gap_ms;
        let (x, y) = rt.find(case.control).expect("gap field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        for ch in "500".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }
        assert_ne!(before, 500);
        assert_eq!(
            rt.state.config.separation_gap_ms, 500,
            "a dimmed numeric field must still commit"
        );

        let case = find("separator");
        let mut rt = dependency_runtime_at(&case, false, TALL);
        let (x, y) = rt.find("separator-trigger").expect("trigger missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let (x, y) = rt.find("option1").expect("middle dot option missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(
            rt.state.config.separator, "·",
            "a dimmed dropdown must still open and choose"
        );
    }

    #[test]
    fn every_requirement_note_uses_the_quoted_form() {
        let mut panes = Vec::new();
        for pane in [
            Pane::General,
            Pane::Placement,
            Pane::Appearance,
            Pane::Behavior,
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = pane;
            s.user_presets.clear();
            panes.push(s);
        }
        for kind in [
            DialogKind::Motion,
            DialogKind::ConfigureFreeFloat,
            DialogKind::ChoiceSeparator,
            DialogKind::ChoiceComboOrder,
            DialogKind::Separation,
            DialogKind::CombineOptions,
            DialogKind::DedupOptions,
        ] {
            let mut s = Settings::from_config(Config::default());
            s.pane = Pane::Behavior;
            s.user_presets.clear();
            s.dialog = Some(kind);
            panes.push(s);
        }

        let mut seen = 0;
        for s in panes {
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            for element in rt.elements() {
                if element.key.as_deref() != Some("requires") {
                    continue;
                }
                let note = element.text.unwrap_or_default();
                seen += 1;
                assert!(
                    note.starts_with("Requires \"") && note.contains("\" to "),
                    "requirement note is not in the quoted form: {note:?}"
                );
            }
        }
        assert!(seen >= 5, "expected requirement notes, found {seen}");
    }

    #[test]
    fn falloff_row_dims_while_opacity_mode_is_static() {
        let dim = rune_theme_opencode::kit(true).c.text_muted;
        let ink = rune_theme_opencode::kit(true).c.text_base;

        let mut still = falloff_config(2.0);
        still.opacity_mode = OpacityMode::Static;
        let mut s = Settings::from_config(still);
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("opacity-falloff"))
            .expect("falloff row missing");
        let note = elements
            .iter()
            .find(|e| e.path.starts_with(&row.path) && e.key.as_deref() == Some("requires"))
            .expect("falloff row note missing");
        assert_eq!(
            note.text.as_deref(),
            Some("Requires \"Opacity mode\" to follow time or length")
        );
        assert!(
            !elements.iter().any(|e| e.path.starts_with(&row.path)
                && e.role == "text"
                && e.text.as_deref() == Some("Curve shape of the opacity fade")),
            "the dimmed row must not keep its description as a second line"
        );
        let title = elements
            .iter()
            .find(|e| e.path.starts_with(&row.path) && e.text.as_deref() == Some("Falloff"))
            .expect("falloff title missing");
        assert_eq!(title.text_color, Some(dim));

        let (x, y) = rt.find("opacity-falloff").expect("falloff row missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(
            rt.state.dialog,
            Some(DialogKind::Falloff),
            "a dimmed row must still open its dialog"
        );

        let mut s = Settings::from_config(falloff_config(2.0));
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let row = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("opacity-falloff"))
            .expect("falloff row missing");
        assert!(
            !elements
                .iter()
                .any(|e| e.path.starts_with(&row.path) && e.key.as_deref() == Some("requires")),
            "an active opacity mode must not show the note"
        );
        let title = elements
            .iter()
            .find(|e| e.path.starts_with(&row.path) && e.text.as_deref() == Some("Falloff"))
            .expect("falloff title missing");
        assert_eq!(title.text_color, Some(ink));
    }

    fn falloff_config(falloff: f32) -> Config {
        Config {
            opacity_mode: OpacityMode::Both,
            opacity: 1.0,
            opacity_min: 0.15,
            opacity_fade_ms: Some(1200),
            opacity_falloff: falloff,
            ..Default::default()
        }
    }

    fn falloff_dialog_runtime(cfg: Config, age: f64) -> Runtime<Settings> {
        let mut s = Settings::from_config(cfg);
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        s.dialog = Some(DialogKind::Falloff);
        s.falloff_elapsed = age;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        rt
    }

    fn falloff_live(rt: &Runtime<Settings>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("{key} missing"))
    }

    fn falloff_rect(rt: &Runtime<Settings>, key: &str) -> [f32; 4] {
        falloff_live(rt, key).rect
    }

    fn falloff_alpha(rt: &Runtime<Settings>, key: &str) -> f32 {
        falloff_live(rt, key).opacity
    }

    fn falloff_builds(rt: &Runtime<Settings>) -> u64 {
        rt.state.falloff_plot.borrow().builds
    }

    fn falloff_samples(rt: &Runtime<Settings>) -> Vec<f32> {
        rt.state.falloff_plot.borrow().samples.clone()
    }

    fn falloff_heart_alpha(rt: &Runtime<Settings>) -> f32 {
        let samples = falloff_samples(rt);
        *samples
            .get(FALLOFF_SAMPLES / 2)
            .expect("the curve has a middle sample")
    }

    fn falloff_value_text(rt: &Runtime<Settings>) -> String {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("falloff-value"))
            .and_then(|e| e.text)
            .unwrap_or_default()
    }

    fn falloff_tracer_at(rt: &Runtime<Settings>) -> f32 {
        let plot = falloff_rect(rt, "falloff-plot");
        (falloff_rect(rt, "falloff-tracer")[0] - plot[0]).round()
    }

    #[test]
    fn falloff_curve_matches_the_single_key_reference() {
        let age = 0.6;
        for (falloff, want) in [(0.1, "0.94"), (1.0, "0.58"), (3.0, "0.26")] {
            let rt = falloff_dialog_runtime(falloff_config(falloff), age);
            let alpha = falloff_alpha(&rt, "falloff-key");
            assert_eq!(
                format!("{alpha:.2}"),
                want,
                "falloff {falloff} at {age}s gave {alpha}"
            );
            assert_eq!(
                format!("{:.2}", falloff_heart_alpha(&rt)),
                want,
                "the plot's midpoint sample must be the same age"
            );
            assert_eq!(falloff_samples(&rt).len(), FALLOFF_SAMPLES);
        }
    }

    #[test]
    fn one_key_reads_the_same_in_both_and_by_time() {
        let mut both = falloff_config(1.7);
        both.opacity_mode = OpacityMode::Both;
        let mut by_time = both.clone();
        by_time.opacity_mode = OpacityMode::ByTime;
        for age in [0.0, 0.42, 0.9, 1.2] {
            let a = falloff_dialog_runtime(both.clone(), age);
            let b = falloff_dialog_runtime(by_time.clone(), age);
            assert!(
                (falloff_alpha(&a, "falloff-key") - falloff_alpha(&b, "falloff-key")).abs() < 1e-6,
                "Both and ByTime differ for one key at {age}s"
            );
            assert_eq!(falloff_samples(&a), falloff_samples(&b));
        }
    }

    #[test]
    fn by_length_holds_one_key_at_its_configured_opacity() {
        let mut cfg = falloff_config(2.5);
        cfg.opacity_mode = OpacityMode::ByLength;
        for age in [0.0, 0.6, 1.2, 3.0] {
            let rt = falloff_dialog_runtime(cfg.clone(), age);
            assert_eq!(
                falloff_alpha(&rt, "falloff-key"),
                1.0,
                "a single key must stay at base opacity in ByLength"
            );
            assert!(
                falloff_samples(&rt).iter().all(|a| (a - 1.0).abs() < 1e-6),
                "the ByLength curve must be flat at base"
            );
        }
    }

    #[test]
    fn falloff_explains_when_it_cannot_be_seen() {
        let rt = falloff_dialog_runtime(falloff_config(2.0), 0.4);
        assert_eq!(falloff_note_text(&rt), "");

        let mut still = falloff_config(2.0);
        still.opacity_mode = OpacityMode::Static;
        let rt = falloff_dialog_runtime(still, 0.4);
        assert_eq!(falloff_note_text(&rt), "Static mode ignores falloff");

        let mut by_length = falloff_config(2.0);
        by_length.opacity_mode = OpacityMode::ByLength;
        let rt = falloff_dialog_runtime(by_length, 0.4);
        assert_eq!(
            falloff_note_text(&rt),
            "One key stays at configured opacity · Falloff affects longer stacks"
        );

        let mut clamped = falloff_config(2.0);
        clamped.opacity_min = 1.0;
        let rt = falloff_dialog_runtime(clamped, 0.4);
        assert_eq!(falloff_note_text(&rt), "Opacity limits hide falloff");

        let mut both = falloff_config(2.0);
        both.opacity_mode = OpacityMode::Static;
        both.opacity_min = 1.0;
        let rt = falloff_dialog_runtime(both, 0.4);
        assert_eq!(
            falloff_note_text(&rt),
            "Static mode ignores falloff · Opacity limits hide falloff"
        );
    }

    #[test]
    fn falloff_tracer_follows_the_age_and_clamps_to_the_axis() {
        let life = 1.2;
        let rt = falloff_dialog_runtime(falloff_config(1.0), 0.0);
        let width = (falloff_rect(&rt, "falloff-plot")[2] - 6.0).round();
        let at = |age: f64| (1.0 + width * (age / life).clamp(0.0, 1.0) as f32).round();

        for age in [0.0, 0.3, 0.6, 1.2] {
            let rt = falloff_dialog_runtime(falloff_config(1.0), age);
            assert!(
                (falloff_tracer_at(&rt) - at(age)).abs() <= 1.0,
                "the tracer must sit at age/L for {age}s: {} vs {}",
                falloff_tracer_at(&rt),
                at(age)
            );
        }

        let rt = falloff_dialog_runtime(falloff_config(1.0), -3.0);
        assert!(
            (falloff_tracer_at(&rt) - at(0.0)).abs() <= 1.0,
            "left clamp"
        );
        let rt = falloff_dialog_runtime(falloff_config(1.0), 99.0);
        assert!(
            (falloff_tracer_at(&rt) - at(life)).abs() <= 1.0,
            "right clamp"
        );
    }

    #[test]
    fn falloff_plot_resamples_only_when_the_curve_changes() {
        let mut rt = falloff_dialog_runtime(falloff_config(1.0), 0.0);
        let builds = falloff_builds(&rt);
        let samples = falloff_samples(&rt);

        for _ in 0..3 {
            rt.frame(0.0);
        }
        rt.update(|s, tx| {
            poll(s, 0.0, tx);
        });
        rt.frame(0.0);
        assert_eq!(
            falloff_builds(&rt),
            builds,
            "advancing the clock must not resample the curve"
        );
        assert_eq!(falloff_samples(&rt), samples);

        rt.update(|s, _| s.set_opacity_falloff(2.0));
        rt.frame(0.0);
        assert_eq!(falloff_builds(&rt), builds + 1, "a new exponent resamples");

        rt.update(|s, _| {
            s.config.opacity_mode = OpacityMode::ByTime;
        });
        rt.frame(0.0);
        assert_eq!(falloff_builds(&rt), builds + 2, "a new mode resamples");
    }

    #[test]
    fn falloff_plot_draws_integer_two_point_samples_inside_the_plot() {
        let rt = falloff_dialog_runtime(falloff_config(1.0), 0.6);
        let elements: Vec<_> = rt.elements().into_iter().filter(|e| !e.exiting).collect();
        let plot = falloff_rect(&rt, "falloff-plot");
        for i in 0..FALLOFF_SAMPLES {
            let key = format!("falloff-plot-{i}");
            let dot = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key.as_str()))
                .unwrap_or_else(|| panic!("{key} missing"));
            assert_eq!([dot.rect[2], dot.rect[3]], [2.0, 2.0]);
            let x = (dot.rect[0] - plot[0]).round();
            let y = (dot.rect[1] - plot[1]).round();
            assert!(
                (dot.rect[0] - plot[0] - x).abs() < 0.51
                    && (dot.rect[1] - plot[1] - y).abs() < 0.51,
                "{key} must sit on integer points"
            );
            assert!(x >= 0.0 && y >= 0.0, "{key} starts outside the plot");
            assert!(
                x + 2.0 <= plot[2] + 0.51 && y + 2.0 <= plot[3] + 0.51,
                "{key} leaves the plot"
            );
        }
    }

    #[test]
    fn falloff_slider_sets_the_exponent_and_reset_restores_it() {
        let mut rt = falloff_dialog_runtime(falloff_config(1.0), 0.0);
        let rect = falloff_rect(&rt, "falloff-slider");
        let (cx, cy) = rt.find("falloff-slider").expect("slider missing");

        rt.pointer_down(rect[0] + rect[2] - 2.0, cy);
        rt.pointer_up(rect[0] + rect[2] - 2.0, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.config.opacity_falloff, 3.0, "right end is the max");
        assert_eq!(falloff_value_text(&rt), "3.0");

        rt.pointer_down(rect[0] + 1.0, cy);
        rt.pointer_up(rect[0] + 1.0, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.config.opacity_falloff, 0.0, "left end is the min");

        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.config.opacity_falloff, 1.5, "the middle is half");
        assert_eq!(falloff_value_text(&rt), "1.5");

        let (rx, ry) = rt.find("falloff-reset").expect("reset missing");
        rt.pointer_down(rx, ry);
        rt.pointer_up(rx, ry);
        rt.frame(0.0);
        assert_eq!(rt.state.config.opacity_falloff, 1.0, "reset restores 1.0");
        assert_eq!(falloff_value_text(&rt), "1.0");
    }

    #[test]
    fn falloff_row_opens_the_falloff_dialog() {
        let mut s = Settings::from_config(falloff_config(2.0));
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("opacity-falloff").expect("falloff row missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(rt.state.dialog, Some(DialogKind::Falloff));
        let keys: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting)
            .filter_map(|e| e.key)
            .collect();
        for key in [
            "falloff-stage",
            "falloff-current",
            "falloff-key",
            "falloff-plot",
            "falloff-tracer",
            "falloff-slider",
            "falloff-value",
            "falloff-range",
            "falloff-reset",
            "falloff-done",
        ] {
            assert!(keys.iter().any(|k| k == key), "{key} missing: {keys:?}");
        }
        assert!(
            !keys
                .iter()
                .any(|k| k == "falloff-linear" || k.starts_with("falloff-linear-")),
            "the linear comparison row is gone: {keys:?}"
        );
        assert!(
            !keys.iter().any(|k| k.starts_with("falloff-current-")),
            "the five-cap family is gone: {keys:?}"
        );
        assert!(
            !keys.iter().any(|k| k == "falloff-caption"),
            "the duplicated caption line is gone: {keys:?}"
        );
    }

    #[test]
    fn falloff_stage_keeps_one_explanatory_line() {
        let rt = falloff_dialog_runtime(falloff_config(1.0), 0.3);
        let stage = falloff_live(&rt, "falloff-stage");
        let lines: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting && e.path.starts_with(&stage.path))
            .filter(|e| e.role == "text")
            .filter_map(|e| e.text)
            .collect();
        assert!(
            !lines
                .iter()
                .any(|line| line.contains("Uses current opacity settings")),
            "the stage must not repeat itself: {lines:?}"
        );
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("Current opacity"))
                .count(),
            1,
            "exactly one descriptive line: {lines:?}"
        );
    }

    #[test]
    fn falloff_footer_puts_reset_left_and_done_right_on_one_row() {
        let rt = falloff_dialog_runtime(falloff_config(1.0), 0.0);
        let panel = falloff_rect(&rt, "falloff-dialog");
        let reset = falloff_rect(&rt, "falloff-reset");
        let done = falloff_rect(&rt, "falloff-done");

        assert!(reset[0] < done[0], "Reset must sit left of Done");
        assert!(
            (reset[1] - done[1]).abs() < 0.5 && (reset[3] - done[3]).abs() < 0.5,
            "both buttons share the footer row: {reset:?} {done:?}"
        );
        assert!(
            reset[2] < panel[2] / 2.0 && done[2] < panel[2] / 2.0,
            "neither button may span the dialog: {reset:?} {done:?}"
        );
        assert!(
            (reset[0] - panel[0]).abs() <= 20.0,
            "Reset hugs the left edge: {reset:?} in {panel:?}"
        );
        assert!(
            (panel[0] + panel[2]) - (done[0] + done[2]) <= 20.0,
            "Done hugs the right edge: {done:?} in {panel:?}"
        );
    }

    #[test]
    fn falloff_dialog_fits_the_minimum_window_with_a_roomy_chart() {
        let mut s = Settings::from_config(falloff_config(1.0));
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        s.dialog = Some(DialogKind::Falloff);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let panel = falloff_rect(&rt, "falloff-dialog");
        let scroll = falloff_rect(&rt, "dialog-scroll");
        let footer = falloff_rect(&rt, "dialog-footer");
        let plot = falloff_rect(&rt, "falloff-plot");

        assert!(
            plot[3] >= 140.0,
            "the chart must be readable, got {}",
            plot[3]
        );
        assert!(
            panel[1] >= 16.0 && panel[1] + panel[3] <= MIN_SETTINGS_SIZE.1 - 16.0,
            "the dialog must clear the minimum window: {panel:?} in {MIN_SETTINGS_SIZE:?}"
        );
        assert!(
            plot[1] >= scroll[1] - 1.0 && plot[1] + plot[3] <= scroll[1] + scroll[3] + 1.0,
            "the chart must not be clipped by the scroll viewport: {plot:?} vs {scroll:?}"
        );
        assert!(
            footer[1] + footer[3] <= panel[1] + panel[3] + 1.0,
            "the footer must stay visible: {footer:?} in {panel:?}"
        );
    }

    #[test]
    fn falloff_preview_pins_mid_life_under_reduced_motion() {
        let cfg = falloff_config(1.0);
        let mut s = Settings::from_config(cfg.clone());
        s.pane = Pane::Appearance;
        s.user_presets.clear();
        s.dialog = Some(DialogKind::Falloff);
        s.falloff_elapsed = 0.1;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.set_system_reduced_motion(true);
        rt.frame(0.0);

        let width = (falloff_rect(&rt, "falloff-plot")[2] - 6.0).round();
        assert!(
            (falloff_tracer_at(&rt) - (1.0 + width * 0.5).round()).abs() <= 1.0,
            "reduced motion pins the tracer at mid-life"
        );
        let mid = crate::view::bubble_alpha(&cfg, 1, 0, falloff_life(&cfg) / 2.0);
        assert!(
            (falloff_alpha(&rt, "falloff-key") - mid).abs() < 1e-3,
            "reduced motion pins the keycap at mid-life"
        );
    }

    #[test]
    fn falloff_with_zero_fade_keeps_the_plot_at_the_start() {
        let mut cfg = falloff_config(2.0);
        cfg.opacity_fade_ms = Some(0);
        let rt = falloff_dialog_runtime(cfg, 0.2);
        let keys: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting)
            .filter_map(|e| e.key)
            .collect();
        assert_eq!(
            keys.iter()
                .filter(|k| k.starts_with("falloff-plot-"))
                .count(),
            FALLOFF_SAMPLES,
            "a zero fade still draws the curve"
        );
        assert!(
            (falloff_tracer_at(&rt) - 1.0).abs() <= 1.0,
            "a zero fade pins the tracer at the axis start"
        );
    }

    fn falloff_note_text(rt: &Runtime<Settings>) -> String {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("falloff-note") && !e.exiting)
            .and_then(|e| e.text)
            .unwrap_or_default()
    }

    fn dialog_copy_texts(rt: &Runtime<Settings>) -> Vec<String> {
        let dialog = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.role == "dialog")
            .expect("no dialog on screen");
        rt.elements()
            .into_iter()
            .filter(|e| !e.exiting && e.text.is_some() && e.path.starts_with(&dialog.path))
            .filter_map(|e| e.text)
            .collect()
    }

    #[test]
    fn dialog_copy_has_no_trailing_periods() {
        let mut still = falloff_config(2.0);
        still.opacity_mode = OpacityMode::Static;
        let mut by_length = falloff_config(2.0);
        by_length.opacity_mode = OpacityMode::ByLength;
        let mut clamped = falloff_config(2.0);
        clamped.opacity_min = 1.0;
        for (label, pane, kind, cfg) in [
            (
                "motion",
                Pane::Behavior,
                DialogKind::Motion,
                falloff_config(2.0),
            ),
            (
                "free float",
                Pane::Behavior,
                DialogKind::ConfigureFreeFloat,
                falloff_config(2.0),
            ),
            (
                "numeric",
                Pane::Appearance,
                DialogKind::Numeric("radius"),
                falloff_config(2.0),
            ),
            (
                "separator",
                Pane::Behavior,
                DialogKind::ChoiceSeparator,
                falloff_config(2.0),
            ),
            (
                "combo order",
                Pane::Behavior,
                DialogKind::ChoiceComboOrder,
                falloff_config(2.0),
            ),
            (
                "separation",
                Pane::Behavior,
                DialogKind::Separation,
                falloff_config(2.0),
            ),
            (
                "combine",
                Pane::Behavior,
                DialogKind::CombineOptions,
                falloff_config(2.0),
            ),
            (
                "dedup",
                Pane::Behavior,
                DialogKind::DedupOptions,
                falloff_config(2.0),
            ),
            (
                "colours",
                Pane::Appearance,
                DialogKind::Colours,
                falloff_config(2.0),
            ),
            (
                "falloff",
                Pane::Appearance,
                DialogKind::Falloff,
                falloff_config(2.0),
            ),
            (
                "falloff static",
                Pane::Appearance,
                DialogKind::Falloff,
                still,
            ),
            (
                "falloff by length",
                Pane::Appearance,
                DialogKind::Falloff,
                by_length,
            ),
            (
                "falloff clamped",
                Pane::Appearance,
                DialogKind::Falloff,
                clamped,
            ),
        ] {
            let mut s = Settings::from_config(cfg);
            s.pane = pane;
            s.user_presets.clear();
            s.dialog = Some(kind);
            s.falloff_elapsed = 0.4;
            let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            let texts = dialog_copy_texts(&rt);
            assert!(!texts.is_empty(), "{label}: the dialog renders no copy");
            for text in texts {
                assert!(
                    !text.trim_end().ends_with('.'),
                    "{label}: copy must not end with a period: {text:?}"
                );
            }
        }
    }

    #[test]
    fn colours_row_opens_the_colours_dialog() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Appearance;
        let mut rt = Runtime::new(s, view, (SETTINGS_SIZE.0, 1400.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("colours").expect("colours row missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert_eq!(rt.state.dialog, Some(DialogKind::Colours));
        let panel = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("colours-dialog") && !e.exiting)
            .expect("colours-dialog missing");
        assert_eq!(panel.role, "dialog");
        assert!(
            (panel.rect[2] - 520.0).abs() < 0.5,
            "the dialog is 520 wide, got {}",
            panel.rect[2]
        );
        assert!(rt.find("dialog-done").is_some(), "no Done button");
        assert!(
            rt.find("falloff-reset").is_none(),
            "Colours is read-only: no Reset"
        );
    }

    #[test]
    fn colours_dialog_lists_every_colour_with_its_swatch() {
        let scale = 2.0;
        let cfg = Config::default();
        let mut s = Settings::from_config(cfg.clone());
        s.pane = Pane::Appearance;
        s.dialog = Some(DialogKind::Colours);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, scale));
        rt.frame(0.0);
        let elements = rt.elements();

        let intro = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("colours-intro") && !e.exiting)
            .expect("colours-intro missing");
        assert_eq!(
            intro.text.as_deref(),
            Some("Edit config.toml to override"),
            "the intro must point at config.toml"
        );

        let fields = [
            ("background", &cfg.colors.background),
            ("foreground", &cfg.colors.foreground),
            ("key_background", &cfg.colors.key_background),
            ("key_foreground", &cfg.colors.key_foreground),
            ("modifier_background", &cfg.colors.modifier_background),
            ("modifier_foreground", &cfg.colors.modifier_foreground),
        ];
        for (field, value) in fields {
            let row = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(format!("colours-{field}").as_str()))
                .unwrap_or_else(|| panic!("colours-{field} missing"));
            assert_eq!(row.rect[3], ROW_H, "colours-{field} is a plain {ROW_H} row");
            let shown = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(format!("colours-{field}-value").as_str()))
                .unwrap_or_else(|| panic!("colours-{field}-value missing"));
            assert_eq!(
                shown.text.as_deref(),
                Some(value.as_str()),
                "colours-{field} shows the raw config string"
            );
            let swatch = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(format!("colours-{field}-swatch").as_str()))
                .unwrap_or_else(|| panic!("colours-{field}-swatch missing"));
            assert_eq!(
                swatch.fill,
                rune::color::hex(value).expect("a default colour parses"),
                "colours-{field} swatch must paint {value}"
            );
            assert_eq!(
                (swatch.rect[2], swatch.rect[3]),
                (12.0, 12.0),
                "a 12x12 swatch"
            );
            let device = swatch.rect.map(|v| v * scale);
            let painted = rt
                .instances
                .iter()
                .find(|i| (0..4).all(|axis| (i.rect[axis] - device[axis]).abs() <= 1.5))
                .unwrap_or_else(|| panic!("nothing paints the {field} swatch"));
            assert!(
                painted.params[0] > 0.0,
                "the {field} swatch must carry a border, got width {}",
                painted.params[0]
            );
            assert!(
                painted.border[3] > 0.0,
                "the {field} swatch border must be visible"
            );
        }
    }

    #[test]
    fn colours_row_replaces_the_dead_hex_dark_label() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Appearance;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let texts: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting)
            .filter_map(|e| e.text)
            .collect();
        assert!(
            !texts.iter().any(|t| t == "Hex dark"),
            "the static placeholder is gone: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "6 colours"),
            "the row summarises the six colours: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "Bubble and key colours"),
            "the row explains itself: {texts:?}"
        );
    }

    #[test]
    fn editing_a_stepper_value_commits_it() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::Numeric("float-velocity"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt
            .find("float-velocity-value")
            .expect("velocity value field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        for ch in "150".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }

        assert_eq!(
            rt.state.config.free_float_velocity, 150.0,
            "typed numeric input must commit to config"
        );
    }

    #[test]
    fn invalid_stepper_input_does_not_commit() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::Numeric("float-velocity"));
        let before = s.config.free_float_velocity;
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt
            .find("float-velocity-value")
            .expect("velocity value field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        for ch in "abc".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }

        assert_eq!(
            rt.state.config.free_float_velocity, before,
            "non-numeric input must be ignored"
        );
    }

    #[test]
    fn motion_configure_launcher_is_no_taller_than_the_option_rows() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Motion);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let height = |key: &str| {
            elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("{key} missing"))
                .rect[3]
        };
        assert!(
            height("configure-free-float-launcher") <= height("motion-anchored") + 1.0,
            "the Configure launcher must stay as compact as the option rows"
        );
    }

    #[test]
    fn escape_in_a_child_dialog_returns_to_the_parent() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::ConfigureFreeFloat);
        s.dialog_stack.push(DialogKind::Motion);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        rt.frame(0.0);

        assert_eq!(
            rt.state.dialog,
            Some(DialogKind::Motion),
            "Escape must pop one level, not close the whole stack"
        );
        assert!(rt.state.dialog_stack.is_empty());
    }

    #[test]
    fn escape_in_a_root_dialog_closes_it() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::ChoiceComboOrder);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        rt.frame(0.0);

        assert_eq!(rt.state.dialog, None);
    }

    #[test]
    fn selection_checks_and_launcher_chevrons_align_at_the_right_edge() {
        let mut s = Settings::from_config(Config::default());
        s.config.motion = Motion::FreeFloat;
        s.dialog = Some(DialogKind::Motion);
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let rect = |key: &str| {
            elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("{key} missing"))
                .rect
        };
        let option = rect("motion-free-float");
        let check = rect("motion-free-float-check");
        let launcher = rect("configure-free-float-launcher");
        let chevron = rect("configure-free-float-launcher-chevron");

        assert!(
            option[0] + option[2] - (check[0] + check[2]) <= 16.0,
            "the selected check must sit at the option's right edge"
        );
        assert!(
            launcher[0] + launcher[2] - (chevron[0] + chevron[2]) <= 16.0,
            "the launcher chevron must sit at its right edge"
        );
    }

    #[test]
    fn editing_font_size_commits_it() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::Numeric("font-size"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt
            .find("font-size-value")
            .expect("font size value field missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods::default(),
        });
        rt.frame(0.0);
        for ch in "24".chars() {
            rt.key(KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            });
            rt.frame(0.0);
        }

        assert_eq!(rt.state.config.font_size, 24.0);
    }

    #[test]
    fn separation_flags_live_in_one_dialog() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let keys: Vec<&str> = elements.iter().filter_map(|e| e.key.as_deref()).collect();
        assert!(
            keys.contains(&"separation-section"),
            "missing Separation section"
        );
        assert!(keys.contains(&"separation"), "missing Separation launcher");
        for key in [
            "separate-by-max-keys",
            "separate-by-space",
            "separate-by-time",
            "separate-by-enter",
        ] {
            assert!(!keys.contains(&key), "{key} must not be inline in the pane");
        }

        let (px, py) = rt.find("pane-scroll").expect("pane scroll missing");
        rt.wheel(px, py, -600.0);
        rt.frame(0.0);
        let (x, y) = rt.find("separation").expect("Separation launcher missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let elements = rt.elements();
        let keys: Vec<&str> = elements.iter().filter_map(|e| e.key.as_deref()).collect();
        for key in [
            "separate-by-max-keys-switch",
            "separate-by-space-trigger",
            "separate-by-time-switch",
            "separate-by-enter-trigger",
        ] {
            assert!(
                keys.contains(&key),
                "Separation dialog is missing {key}; keys: {keys:?}"
            );
        }
    }

    #[test]
    fn combo_settings_live_in_their_own_section_below_separation() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let combos = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("combos-section"))
            .expect("Combos section missing from Behavior pane");
        let separation = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("separation-section"))
            .expect("Separation section missing from Behavior pane");
        assert!(
            combos.rect[1] >= separation.rect[1] + separation.rect[3] - 1.0,
            "Combos section must sit below Separation: {:?} vs {:?}",
            combos.rect,
            separation.rect
        );
        for key in [
            "combo-order",
            "separator",
            "separation-gap-ms",
            "separation-size",
        ] {
            assert!(
                elements.iter().any(|e| e.key.as_deref() == Some(key)),
                "{key} missing from Behavior pane"
            );
        }
    }

    #[test]
    fn separation_dialog_has_one_heading_and_no_redundant_separators_header() {
        let mut s = Settings::from_config(Config::default());
        s.dialog = Some(DialogKind::Separation);
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let dialog = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("separation-dialog"))
            .expect("separation dialog missing");
        let texts: Vec<String> = elements
            .iter()
            .filter(|e| e.path.starts_with(&dialog.path))
            .filter_map(|e| e.text.clone())
            .collect();
        assert_eq!(
            texts.iter().filter(|t| t.as_str() == "Separation").count(),
            1,
            "the dialog must show exactly one 'Separation' heading: {texts:?}"
        );
        assert!(
            !texts.iter().any(|t| t == "Separators"),
            "the redundant inner 'Separators' heading must be gone: {texts:?}"
        );

        let keys: Vec<&str> = elements.iter().filter_map(|e| e.key.as_deref()).collect();
        for key in [
            "separate-by-max-keys-switch",
            "separate-by-time-switch",
            "separate-by-space-trigger",
            "separate-by-enter-trigger",
        ] {
            assert!(
                keys.contains(&key),
                "{key} missing from the Separation dialog"
            );
        }
        for key in [
            "combo-order",
            "separator",
            "separation-gap-ms",
            "separation-size",
        ] {
            assert!(
                !keys.contains(&key),
                "{key} must not be duplicated inside the Separation dialog"
            );
        }
    }

    #[test]
    fn separation_dropdown_maps_three_states() {
        let mut s = Settings::from_config(Config::default());
        s.set_space_separation(1);
        assert!(s.config.separate_by_space);
        assert!(!s.config.space_hide_marker);
        s.set_space_separation(2);
        assert!(s.config.separate_by_space);
        assert!(s.config.space_hide_marker);
        s.set_space_separation(0);
        assert!(!s.config.separate_by_space);
        assert!(!s.config.space_hide_marker);

        s.set_enter_separation(1);
        assert!(s.config.separate_by_enter);
        assert!(!s.config.enter_hide_marker);
        s.set_enter_separation(2);
        assert!(s.config.separate_by_enter);
        assert!(s.config.enter_hide_marker);
        s.set_enter_separation(0);
        assert!(!s.config.separate_by_enter);
        assert!(!s.config.enter_hide_marker);

        assert_eq!(space_separation_index(&s.config), 0);
        assert_eq!(enter_separation_index(&s.config), 0);
    }

    fn dialog_option_value(space: bool, space_hide: bool, key: &str) -> Option<String> {
        let cfg = Config {
            separate_by_space: space,
            space_hide_marker: space_hide,
            separate_by_enter: space,
            enter_hide_marker: space_hide,
            ..Default::default()
        };
        let mut s = Settings::from_config(cfg);
        s.dialog = Some(DialogKind::Separation);
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        rt.elements()
            .into_iter()
            .find(|e| {
                e.key.as_deref() == Some("value") && e.path.contains(&format!("{key}-trigger"))
            })
            .and_then(|e| e.text.clone())
    }

    #[test]
    fn separation_dropdown_shows_the_current_option_for_each_state() {
        for (space, hide, expected_space, expected_enter) in [
            (false, false, "Off", "Off"),
            (true, false, "Split, show ␣", "Split, show ↵"),
            (true, true, "Split, hide ␣", "Split, hide ↵"),
        ] {
            assert_eq!(
                dialog_option_value(space, hide, "separate-by-space").as_deref(),
                Some(expected_space),
                "space dropdown at ({space}, {hide})"
            );
            assert_eq!(
                dialog_option_value(space, hide, "separate-by-enter").as_deref(),
                Some(expected_enter),
                "enter dropdown at ({space}, {hide})"
            );
        }
    }

    #[test]
    fn separation_flags_toggle_config_from_the_behavior_pane() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        s.dialog = Some(DialogKind::Separation);
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        for key in ["separate-by-max-keys-switch", "separate-by-time-switch"] {
            let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} missing"));
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
        }
        for trigger in ["separate-by-space-trigger", "separate-by-enter-trigger"] {
            let (x, y) = rt
                .find(trigger)
                .unwrap_or_else(|| panic!("{trigger} missing"));
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
            let (ox, oy) = rt.find("option1").expect("show option missing");
            rt.pointer_down(ox, oy);
            rt.pointer_up(ox, oy);
            rt.frame(0.0);
        }

        let cfg = &rt.state.config;
        assert!(cfg.separate_by_max_keys);
        assert!(cfg.separate_by_space);
        assert!(cfg.separate_by_time);
        assert!(cfg.separate_by_enter);
        assert!(!cfg.space_hide_marker);
        assert!(!cfg.enter_hide_marker);
    }

    #[test]
    fn inline_separation_labels_start_next_to_their_icons() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let key = "separation";
        let icon_key = format!("row-icon-{key}");
        let icon = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(icon_key.as_str()))
            .unwrap_or_else(|| panic!("missing {icon_key}"));
        let row_path = format!("/{key}/");
        let text = elements
            .iter()
            .find(|e| {
                e.role == "text"
                    && e.text.as_deref() == Some("Separate by")
                    && e.path.contains(&row_path)
            })
            .unwrap_or_else(|| panic!("missing text column for {key}"));

        let gap = text.rect[0] - (icon.rect[0] + icon.rect[2]);
        assert!(
            (0.0..=ICON_LEAD + LABEL_GAP).contains(&gap),
            "{key}: text starts {gap:.1}pt after the icon"
        );
    }
    #[test]
    fn inline_switch_toggle_applies_and_saves() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let (x, y) = rt
            .find("show-modifiers-switch")
            .expect("Show modifiers switch missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert!(
            !rt.state.config.show_modifiers,
            "toggling must apply the value"
        );
        assert_eq!(
            rt.state.status.as_deref(),
            Some("Saved"),
            "toggling must save"
        );
    }

    #[test]
    fn numeric_dialog_preview_follows_applied_value() {
        let mut s = Settings::from_config(Config::default());
        open_dialog(&mut s, DialogKind::Numeric("radius"));
        let mut rt = Runtime::new(s, view, MIN_SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);

        let caption = |rt: &Runtime<Settings>| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("preview-caption"))
                .and_then(|e| e.text)
                .unwrap_or_default()
        };
        let before = caption(&rt);
        let before_value = rt.state.config.radius;

        let (x, y) = rt.find("radius-plus").expect("plus button missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);

        assert!(
            rt.state.config.radius > before_value,
            "the edit did not apply"
        );
        assert_eq!(
            rt.state.status.as_deref(),
            Some("Saved"),
            "the edit did not save"
        );
        assert_ne!(caption(&rt), before, "the preview must follow the value");
    }

    #[test]
    fn simulation_widget_renders_with_controls_and_bubbles() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        for key in [
            "simulation-widget",
            "simulation-toggle",
            "simulation-detach",
        ] {
            assert!(rt.find(key).is_some(), "missing {key}");
        }
        assert!(
            sim_bubbles(&rt).len() >= 2,
            "the preview must render at least two overlay bubbles"
        );
    }

    #[test]
    fn simulation_toggle_pauses_and_resumes() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        assert!(rt.state.simulation.playing);
        let (x, y) = rt.find("simulation-toggle").expect("toggle missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(!rt.state.simulation.playing);
        let (x, y) = rt.find("simulation-toggle").expect("toggle missing");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.simulation.playing);
    }

    #[test]
    fn simulation_detach_button_exists() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let detach = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("simulation-detach"))
            .expect("detach button missing");
        assert_eq!(detach.label.as_deref(), Some("Detach"));
        assert!(rt.find("simulation-widget").is_some());
        assert!(rt.find("simulation-expand").is_none());
    }

    fn sim_test_config_path() -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("hyprstroke-sim-poll-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("config.toml")
    }

    #[test]
    fn simulation_reset_on_update_switch_is_in_general_pane_and_searchable() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::General;
        assert!(!s.config.simulation_reset_on_update);
        s.set_simulation_reset_on_update(true);
        assert!(s.config.simulation_reset_on_update);

        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("simulation-reset-on-update").is_some());
        assert!(rt.find("simulation-reset-on-update-switch").is_some());

        rt.update(|s, _| s.search = TextEdit::new("Reset preview on config change".to_owned()));
        rt.frame(0.0);
        assert!(
            rt.find("search-result-0").is_some(),
            "the simulation reset setting must be searchable"
        );
    }

    #[test]
    fn simulation_window_poll_loads_config_on_first_check() {
        let path = sim_test_config_path();
        let cfg = Config {
            separator: "·".to_owned(),
            ..Default::default()
        };
        Config::save(&path, &cfg).unwrap();

        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        assert_eq!(s.config.separator, " ");
        assert!(s.simulation.last_config_check.is_none());
        let mut rt = Runtime::new(s, view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        rt.update(|s, tx| {
            sim_window_poll_at(s, 1.0, tx, &path);
        });
        assert_eq!(
            rt.state.config.separator, "·",
            "the first poll must load the real config, not just record its mtime"
        );
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn simulation_window_poll_resets_timing_only_when_configured() {
        let path = sim_test_config_path();
        let cfg = Config {
            simulation_reset_on_update: true,
            ..Default::default()
        };
        Config::save(&path, &cfg).unwrap();

        let mut s = Settings::from_config(Config::default());
        s.config.simulation_reset_on_update = true;
        s.simulation.playing = false;
        s.simulation.elapsed = 2.0;
        s.simulation.cycle = 7;
        s.simulation.config_mtime = Some(std::time::UNIX_EPOCH);
        s.simulation.last_config_check = Some(0.0);
        let mut rt = Runtime::new(s, view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        rt.update(|s, tx| {
            sim_window_poll_at(s, 1.0, tx, &path);
        });
        assert_eq!(
            rt.state.simulation.cycle, 0,
            "resetting must restart the cycle"
        );
        assert_eq!(
            rt.state.simulation.elapsed, 0.0,
            "resetting must restart phase"
        );
        assert!(rt.state.config.simulation_reset_on_update);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();

        let path = sim_test_config_path();
        let cfg = Config::default();
        Config::save(&path, &cfg).unwrap();
        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        s.simulation.elapsed = 2.0;
        s.simulation.cycle = 7;
        s.simulation.config_mtime = Some(std::time::UNIX_EPOCH);
        s.simulation.last_config_check = Some(0.0);
        let mut rt = Runtime::new(s, view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        rt.update(|s, tx| {
            sim_window_poll_at(s, 1.0, tx, &path);
        });
        assert_eq!(
            rt.state.simulation.cycle, 7,
            "without the flag the cycle continues"
        );
        assert_eq!(
            rt.state.simulation.elapsed, 2.0,
            "without the flag phase continues"
        );
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn detached_window_draws_bubbles_at_overlay_size() {
        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        s.simulation.elapsed = 1.5;
        s.simulation.cycle = 0;
        let phase = sim_time(&s, false);
        let state = sim_window_state(
            &s,
            SIM_WINDOW_WINDOW,
            phase,
            SIM_WINDOW_SURFACE,
            SIM_WINDOW_SCALE,
        );

        let mut window = Runtime::new(s, sim_view, SIM_WINDOW_SIZE, Env::new(true, 2.0));
        window.frame(0.0);
        let mut overlay = Runtime::new(
            state,
            crate::view::view,
            (1280.0, 720.0),
            Env::new(true, 2.0),
        );
        overlay.frame(0.0);

        let overlay_widths: Vec<(Option<String>, f32)> = sim_bubbles(&overlay)
            .into_iter()
            .map(|b| (b.key.clone(), b.rect[2]))
            .collect();
        assert!(!overlay_widths.is_empty(), "overlay drew no bubbles");
        for bubble in sim_bubbles(&window) {
            let (_, overlay_width) = overlay_widths
                .iter()
                .find(|(key, _)| *key == bubble.key)
                .unwrap_or_else(|| panic!("{:?} is missing from the overlay", bubble.key));
            assert!(
                (bubble.rect[2] - overlay_width).abs() <= 1.0,
                "{:?} draws at {} in the window but {} on the overlay",
                bubble.key,
                bubble.rect[2],
                overlay_width
            );
        }
    }

    #[test]
    fn inline_widget_stays_miniature_and_both_multiply_zoom() {
        let base_width = |size: (f32, f32), zoom: f32| {
            let mut s = Settings::from_config(Config::default());
            s.simulation.playing = false;
            s.simulation.elapsed = 1.0;
            s.simulation.cycle = 0;
            s.simulation.zoom = zoom;
            let mut rt = Runtime::new(s, view, size, Env::new(true, 2.0));
            rt.frame(0.0);
            sim_bubbles(&rt)
                .first()
                .map(|b| b.rect[2])
                .expect("no inline bubbles")
        };

        let inline = base_width(SETTINGS_SIZE, 1.0);
        assert!(
            (inline - 44.0 * SIM_WIDGET_SCALE).abs() <= 1.0,
            "inline widget must stay a {SIM_WIDGET_SCALE} miniature, got {inline}"
        );
        let inline_zoomed = base_width(SETTINGS_SIZE, 2.0);
        assert!(
            (inline_zoomed - inline * 2.0).abs() <= 1.0,
            "inline widget must follow the shared zoom: {inline} -> {inline_zoomed}"
        );

        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        s.simulation.elapsed = 1.0;
        s.simulation.cycle = 0;
        let mut rt = Runtime::new(s, sim_view, SIM_WINDOW_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let window_width = sim_bubbles(&rt)[0].rect[2];
        rt.update(|s, _| s.simulation.zoom = 2.0);
        rt.frame(0.0);
        let window_zoomed = sim_bubbles(&rt)[0].rect[2];
        assert!(
            (window_zoomed - window_width * 2.0).abs() <= 1.0,
            "detached window must follow the shared zoom: {window_width} -> {window_zoomed}"
        );
    }

    #[test]
    fn detached_window_never_clips_a_phase_at_actual_size() {
        for size in [SIM_WINDOW_SIZE, SIM_WINDOW_MIN_SIZE] {
            let mut s = Settings::from_config(Config::default());
            s.simulation.playing = false;
            s.simulation.cycle = 0;
            let mut rt = Runtime::new(s, sim_view, size, Env::new(true, 2.0));
            for step in 0..=40 {
                rt.update(|s, _| {
                    s.simulation.elapsed = step as f64 / SIM_CADENCE;
                    s.simulation.zoom = 1.0;
                });
                rt.frame(0.0);
                let elements = rt.elements();
                let row = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some("simulation-window-bubbles"))
                    .expect("sim bubbles row missing");
                let bubbles = sim_bubbles(&rt);
                assert!(
                    !bubbles.is_empty(),
                    "no bubbles at phase {step} for {size:?}"
                );
                for bubble in bubbles {
                    let right = bubble.rect[0] + bubble.rect[2];
                    let bottom = bubble.rect[1] + bubble.rect[3];
                    assert!(
                        bubble.rect[0] >= row.rect[0] - 1.0
                            && right <= row.rect[0] + row.rect[2] + 1.0
                            && bubble.rect[1] >= row.rect[1] - 1.0
                            && bottom <= row.rect[1] + row.rect[3] + 1.0,
                        "{:?} {:?} escapes the {size:?} surface {:?} at phase {step}",
                        bubble.key,
                        bubble.rect,
                        row.rect
                    );
                }
            }
        }
    }

    #[test]
    fn simulation_window_spec_is_detachable() {
        let spec = simulation_window_spec();
        assert_eq!(spec.title, "hyprstroke simulation");
        assert_eq!(spec.min_size, Some(SIM_WINDOW_MIN_SIZE));
        assert!(spec.poll.is_some());
        let window = WindowSpec::new(SIM_WINDOW_KEY, spec);
        assert_eq!(window.key, SIM_WINDOW_KEY);
    }

    #[test]
    fn simulation_window_view_renders_configured_bubbles_that_fit() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            sim_view,
            SIM_WINDOW_MIN_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let elements = rt.elements();
        assert!(
            elements
                .iter()
                .any(|e| e.text.as_deref() == Some("Live keystroke preview")),
            "detached window has no caption"
        );
        let bubbles = sim_bubbles(&rt);
        assert_eq!(bubbles.len(), SIM_WINDOW_WINDOW, "wrong bubble count");
        let left = bubbles
            .iter()
            .map(|e| e.rect[0])
            .fold(f32::INFINITY, f32::min);
        let right = bubbles
            .iter()
            .map(|e| e.rect[0] + e.rect[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            left >= -1.0 && right <= SIM_WINDOW_MIN_SIZE.0 + 1.0,
            "bubbles span {left}..{right} outside {SIM_WINDOW_MIN_SIZE:?}"
        );
    }

    #[test]
    fn simulation_zoom_defaults_to_one() {
        assert_eq!(Simulation::default().zoom, 1.0);
        assert_eq!(
            Settings::from_config(Config::default()).simulation.zoom,
            1.0
        );
    }

    #[test]
    fn simulation_wheel_changes_zoom_and_bubble_size() {
        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        s.simulation.elapsed = 2.0;
        s.simulation.cycle = 7;
        let mut rt = Runtime::new(s, sim_view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let before = sim_bubbles(&rt);
        assert!(!before.is_empty(), "no bubbles before wheel");
        let width_before = before[0].rect[2];

        let (x, y) = rt
            .find("simulation-window-bubbles")
            .expect("sim bubbles row missing");
        // Wheel-up arrives as positive dy, so it must zoom in.
        let mut wheel = rune::WheelEvent::default();
        wheel.x = x;
        wheel.y = y;
        wheel.dy = 600.0;
        rt.wheel_event(wheel);
        rt.frame(0.0);
        rt.frame(0.0);

        assert!(
            (rt.state.simulation.zoom - 1.1).abs() < 1e-3,
            "scroll up must zoom in, got {}",
            rt.state.simulation.zoom
        );
        let after = sim_bubbles(&rt);
        let width_after = after[0].rect[2];
        assert!(
            width_after > width_before + 1.0,
            "zooming in must grow bubbles: {width_before} -> {width_after}"
        );
    }

    #[test]
    fn simulation_ctrl_keys_change_zoom() {
        let mut s = Settings::from_config(Config::default());
        s.simulation.playing = false;
        s.simulation.elapsed = 2.0;
        s.simulation.cycle = 7;
        let mut rt = Runtime::new(s, sim_view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.on_key = Some(sim_zoom_key);
        rt.frame(0.0);

        for key in [rune::Key::Command('='), rune::Key::Command('+')] {
            rt.key(rune::KeyEvent {
                key: key.clone(),
                mods: rune::Mods::default(),
            });
            rt.frame(0.0);
            assert!(
                (rt.state.simulation.zoom - 1.1).abs() < 1e-3,
                "Ctrl {key:?} must zoom in, got {}",
                rt.state.simulation.zoom
            );
            rt.update(|s, _| s.simulation.zoom = 1.0);
        }
        rt.key(rune::KeyEvent {
            key: rune::Key::Command('-'),
            mods: rune::Mods::default(),
        });
        rt.frame(0.0);
        assert!(
            (rt.state.simulation.zoom - 0.9).abs() < 1e-3,
            "Ctrl - must zoom out, got {}",
            rt.state.simulation.zoom
        );
    }

    #[test]
    fn simulation_zoom_clamps_to_range() {
        let mut s = Settings::from_config(Config::default());
        for _ in 0..40 {
            step_sim_zoom(&mut s, SIM_ZOOM_STEP);
        }
        assert_eq!(s.simulation.zoom, SIM_ZOOM_MAX);
        for _ in 0..40 {
            step_sim_zoom(&mut s, -SIM_ZOOM_STEP);
        }
        assert_eq!(s.simulation.zoom, SIM_ZOOM_MIN);
    }

    #[test]
    fn simulation_zoom_keeps_bubbles_bottom_right_anchored() {
        let cfg = Config {
            anchor: Anchor::BottomRight,
            ..Default::default()
        };
        let mut s = Settings::from_config(cfg);
        s.simulation.playing = false;
        s.simulation.elapsed = 2.0;
        s.simulation.cycle = 7;
        let mut rt = Runtime::new(s, sim_view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let row = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("simulation-window-bubbles"))
            .expect("sim bubbles row missing");
        let row_right = row.rect[0] + row.rect[2];

        let right_gap = |rt: &Runtime<Settings>| {
            let bubbles = sim_bubbles(rt);
            let right = bubbles
                .iter()
                .map(|b| b.rect[0] + b.rect[2])
                .fold(f32::NEG_INFINITY, f32::max);
            row_right - right
        };
        let before = right_gap(&rt);
        rt.update(|s, _| s.simulation.zoom = 2.0);
        rt.frame(0.0);
        let after = right_gap(&rt);
        assert!(
            (before - 10.0 * SIM_WINDOW_SCALE).abs() < 2.0
                && (after - 10.0 * SIM_WINDOW_SCALE * 2.0).abs() < 2.0,
            "right edge must stay anchored at one scaled padding: gap {before} -> {after}"
        );
    }

    #[test]
    fn simulation_widget_fits_the_nav_at_minimum_size() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            MIN_SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let elements = rt.elements();
        let nav = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("nav"))
            .expect("nav missing");
        let widget = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("simulation-widget"))
            .expect("simulation widget missing");
        assert!(
            widget.rect[0] >= nav.rect[0] - 1.0
                && widget.rect[0] + widget.rect[2] <= nav.rect[0] + nav.rect[2] + 1.0
                && widget.rect[1] >= nav.rect[1] - 1.0
                && widget.rect[1] + widget.rect[3] <= nav.rect[1] + nav.rect[3] + 1.0,
            "simulation widget {:?} escapes nav {:?}",
            widget.rect,
            nav.rect
        );
    }

    #[test]
    fn simulation_alpha_follows_type_hold_fade() {
        assert_eq!(sim_alpha(0.0, 0.0), 0.0);
        assert_eq!(sim_alpha(1.6, 0.0), 1.0);
        assert_eq!(sim_alpha(4.0, 0.0), 0.0);
        assert_eq!(sim_alpha(0.5, 0.8), 0.0);
    }

    #[test]
    fn simulation_bubbles_fit_inside_the_widget_at_minimum_size() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            MIN_SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let elements = rt.elements();
        let widget = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("simulation-widget"))
            .expect("simulation widget missing");
        for bubble in sim_bubbles(&rt).iter().take(2) {
            assert!(
                bubble.rect[0] >= widget.rect[0] - 1.0
                    && bubble.rect[0] + bubble.rect[2] <= widget.rect[0] + widget.rect[2] + 1.0
                    && bubble.rect[1] >= widget.rect[1] - 1.0
                    && bubble.rect[1] + bubble.rect[3] <= widget.rect[1] + widget.rect[3] + 1.0,
                "{:?} {:?} escapes widget {:?}",
                bubble.key,
                bubble.rect,
                widget.rect
            );
        }
    }

    #[test]
    fn simulation_bubble_uses_configured_key_background() {
        let distinctive = "#123456ff";
        let mut cfg = Config::default();
        cfg.colors.key_background = distinctive.into();
        cfg.opacity_mode = OpacityMode::Static;
        cfg.opacity = 1.0;
        let mut rt = Runtime::new(
            Settings::from_config(cfg),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let expected = rune::color::hex(distinctive).expect("valid hex color");
        let bubble = sim_bubbles(&rt).into_iter().next().expect("no sim bubble");
        assert!(
            (bubble.fill.r - expected.r).abs() < 1e-4
                && (bubble.fill.g - expected.g).abs() < 1e-4
                && (bubble.fill.b - expected.b).abs() < 1e-4,
            "simulation fill {:?} does not match configured key_background {:?}",
            bubble.fill,
            expected
        );
    }

    #[test]
    fn simulation_types_phrase_characters_over_time() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        let displayed = |rt: &Runtime<Settings>| {
            sim_bubbles(rt)
                .into_iter()
                .nth(1)
                .and_then(|e| e.label)
                .expect("second sim bubble missing")
        };
        rt.frame(0.0);
        let first = displayed(&rt);
        let letters = sim_letters();
        assert!(
            letters.contains(&first.chars().next().expect("empty label")),
            "{first} is not a character from the phrase"
        );
        rt.update(|s, _| s.simulation.elapsed += 1.0);
        rt.frame(0.0);
        let later = displayed(&rt);
        assert_ne!(
            first, later,
            "the displayed character must change as it types"
        );
        assert!(
            letters.contains(&later.chars().next().expect("empty label")),
            "{later} is not a character from the phrase"
        );
    }

    #[test]
    fn simulation_word_bubbles_honor_the_configured_separator() {
        let render_label = |separator: &str| {
            let cfg = Config {
                combine_chords: true,
                separate_by_space: true,
                separator: separator.to_owned(),
                ..Default::default()
            };
            let mut s = Settings::from_config(cfg);
            s.simulation.elapsed = 1.5;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            sim_bubbles(&rt)
                .into_iter()
                .next()
                .expect("no sim bubble")
                .label
                .expect("bubble has no label")
        };

        let dotted = render_label("·");
        let spaced = render_label(" ");
        assert!(
            dotted.contains('·'),
            "label {dotted:?} ignores separator '·'"
        );
        assert!(
            spaced.contains(' '),
            "label {spaced:?} ignores separator ' '"
        );
        assert_ne!(
            dotted, spaced,
            "separator change must alter the rendered bubble"
        );
    }

    #[test]
    fn simulation_word_bubbles_show_the_space_marker_and_caret() {
        let cfg = Config {
            combine_chords: true,
            separate_by_space: true,
            separator: "·".to_owned(),
            ..Default::default()
        };
        let mut s = Settings::from_config(cfg);
        s.simulation.elapsed = 1.8;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let elements = rt.elements();
        let bubble = sim_bubbles(&rt).into_iter().next().expect("no sim bubble");
        assert!(
            bubble.label.as_deref().is_some_and(|l| l.ends_with('␣')),
            "a Space-closed word must end in the ␣ marker, got {:?}",
            bubble.label
        );
        let caret_key = format!("{}-caret", bubble.key.expect("bubble has no key"));
        assert!(
            elements
                .iter()
                .any(|e| e.key.as_deref() == Some(&caret_key)),
            "a multi-key combo must render a caret"
        );
    }

    #[test]
    fn simulation_bubbles_use_configured_font_and_radius() {
        let render = |font_size: f32, radius: f32| {
            let cfg = Config {
                font_size,
                radius,
                ..Default::default()
            };
            let mut s = Settings::from_config(cfg);
            s.simulation.elapsed = 1.5;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            sim_bubbles(&rt).into_iter().next().expect("no sim bubble")
        };
        let small = render(20.0, 4.0);
        let large = render(30.0, 12.0);
        assert!(
            large.rect[2] > small.rect[2] && large.rect[3] > small.rect[3],
            "font size must change the rendered bubble: {small:?} vs {large:?}"
        );
    }

    #[test]
    fn only_the_sidebar_preview_carries_an_horizontal_edge_mask() {
        const _: () = assert!(
            SIM_EDGE_FADE_PX >= 20.0,
            "the sidebar mask needs a visible fade width"
        );
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let mask = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("simulation-bubbles-mask"))
            .expect("sidebar edge mask missing");
        assert!(
            mask.rect[2] >= SIM_WIDTH - 1.0,
            "edge mask {:?} does not span the sidebar preview width",
            mask.rect
        );

        let mut detached = Runtime::new(
            Settings::from_config(Config::default()),
            sim_view,
            SIM_WINDOW_MIN_SIZE,
            Env::new(true, 2.0),
        );
        detached.frame(0.0);
        assert!(
            detached
                .elements()
                .iter()
                .all(|e| e.key.as_deref() != Some("simulation-bubbles-mask")),
            "the detached preview must not carry the sidebar edge mask"
        );
    }

    #[test]
    fn sidebar_preview_honors_the_configured_anchor() {
        let bubble_offset = |anchor: Anchor| {
            let cfg = Config {
                anchor,
                ..Default::default()
            };
            let mut rt = Runtime::new(
                Settings::from_config(cfg),
                view,
                SETTINGS_SIZE,
                Env::new(true, 2.0),
            );
            rt.frame(0.0);
            let mask = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("simulation-bubbles-mask"))
                .expect("sidebar edge mask missing");
            let bubble = sim_bubbles(&rt).into_iter().next().expect("no sim bubble");
            (bubble.rect[0] - mask.rect[0], bubble.rect[1] - mask.rect[1])
        };
        let top_left = bubble_offset(Anchor::TopLeft);
        let bottom_right = bubble_offset(Anchor::BottomRight);
        assert!(
            top_left.0 < bottom_right.0 && top_left.1 < bottom_right.1,
            "the preview must use the real anchored render: {top_left:?} vs {bottom_right:?}"
        );
    }

    #[test]
    fn sidebar_preview_honors_free_float_direction() {
        let bubble_y = |direction: FloatDirection| {
            let cfg = Config {
                motion: Motion::FreeFloat,
                free_float_direction: direction,
                free_float_velocity: 200.0,
                ..Default::default()
            };
            let mut s = Settings::from_config(cfg);
            s.simulation.elapsed = 1.5;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            let mask = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("simulation-bubbles-mask"))
                .expect("sidebar edge mask missing");
            let bubble = sim_bubbles(&rt).into_iter().next().expect("no sim bubble");
            bubble.rect[1] - mask.rect[1]
        };
        let up = bubble_y(FloatDirection::Up);
        let down = bubble_y(FloatDirection::Down);
        assert!(
            up < down,
            "free-float direction must drive the preview: up {up} vs down {down}"
        );
    }

    #[test]
    fn sidebar_preview_places_and_lifts_bubbles_like_the_overlay() {
        let config = || Config {
            anchor: Anchor::BottomRight,
            motion: Motion::FreeFloat,
            free_float_velocity: 120.0,
            free_float_direction: FloatDirection::Up,
            separate_by_space: true,
            ..Default::default()
        };

        let render_sidebar = |elapsed: f64| {
            let mut s = Settings::from_config(config());
            s.simulation.elapsed = elapsed;
            let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
            rt.frame(0.0);
            let mask = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("simulation-bubbles-mask"))
                .expect("sidebar edge mask missing");
            (mask.rect, sim_bubbles(&rt))
        };

        // Render the detached preview far larger than its mapped virtual surface. This is the
        // case that regressed to top-left; the scaled surface must still anchor bottom-right.
        let detached_size = (766.0, 465.0);
        let render_detached = |elapsed: f64| {
            let mut s = Settings::from_config(config());
            s.simulation.elapsed = elapsed;
            let mut rt = Runtime::new(s, sim_view, detached_size, Env::new(true, 2.0));
            rt.frame(0.0);
            let row = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("simulation-window-bubbles"))
                .expect("detached bubble row missing");
            (row.rect, sim_bubbles(&rt))
        };

        let assert_bottom_right =
            |label: &str, box_rect: [f32; 4], bubbles: &[rune::ElementInfo]| {
                assert!(!bubbles.is_empty(), "{label}: no bubbles in the preview");
                let mut bottom_y = f32::NEG_INFINITY;
                for bubble in bubbles {
                    let cx = bubble.rect[0] + bubble.rect[2] / 2.0;
                    let cy = bubble.rect[1] + bubble.rect[3] / 2.0;
                    assert!(
                        cx >= box_rect[0] + box_rect[2] * 0.6,
                        "{label}: bubble {:?} center x {cx} not in the right 40% of {box_rect:?}",
                        bubble.key
                    );
                    bottom_y = bottom_y.max(cy);
                }
                assert!(
                    bottom_y >= box_rect[1] + box_rect[3] * 0.4,
                    "{label}: lowest bubble y {bottom_y} not in the bottom 60% of {box_rect:?}"
                );
            };

        let (sidebar_box, sidebar_early) = render_sidebar(1.0);
        assert_bottom_right("sidebar", sidebar_box, &sidebar_early);
        let (detached_box, detached_early) = render_detached(1.0);
        assert_bottom_right("detached", detached_box, &detached_early);

        let (_, sidebar_later) = render_sidebar(1.4);
        let (_, detached_later) = render_detached(1.4);
        for (label, early, later) in [
            ("sidebar", &sidebar_early, &sidebar_later),
            ("detached", &detached_early, &detached_later),
        ] {
            let shared: Vec<_> = early
                .iter()
                .filter_map(|b| {
                    let key = b.key.as_deref()?;
                    later
                        .iter()
                        .find(|o| o.key.as_deref() == Some(key))
                        .map(|o| (b, o))
                })
                .collect();
            assert!(
                !shared.is_empty(),
                "{label}: no surviving bubble across the two phases"
            );
            for (before, after) in shared {
                assert!(
                    after.rect[1] < before.rect[1],
                    "{label}: bubble {:?} must float upward: {} -> {}",
                    before.key,
                    before.rect[1],
                    after.rect[1]
                );
            }
        }
    }

    #[test]
    fn simulation_motion_is_smooth_within_one_keystroke_interval() {
        let cfg = Config {
            anchor: Anchor::BottomRight,
            motion: Motion::FreeFloat,
            free_float_velocity: 120.0,
            free_float_direction: FloatDirection::Up,
            separate_by_space: true,
            ..Default::default()
        };
        let mut s = Settings::from_config(cfg);
        s.simulation.cycle = 0;
        s.simulation.playing = false;
        s.simulation.elapsed = 0.10;
        let mut rt = Runtime::new(s, sim_view, SIM_WINDOW_MIN_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let early = sim_bubbles(&rt);

        // Both phases have the same integer keystroke count (typed = window). Only a
        // continuous animation clock can move a bubble between them.
        rt.update(|s, _| s.simulation.elapsed = 0.18);
        rt.frame(0.0);
        let later = sim_bubbles(&rt);

        assert!(
            !early.is_empty() && !later.is_empty(),
            "no bubbles rendered"
        );
        let shared: Vec<_> = early
            .iter()
            .filter_map(|b| {
                let key = b.key.as_deref()?;
                later
                    .iter()
                    .find(|o| o.key.as_deref() == Some(key))
                    .map(|o| (b, o))
            })
            .collect();
        assert!(!shared.is_empty(), "no shared bubble across the two phases");
        let lift = shared
            .iter()
            .map(|(before, after)| before.rect[1] - after.rect[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            lift > 2.0,
            "bubbles must drift upward smoothly within one keystroke interval: {lift}"
        );
    }

    #[test]
    fn simulation_widget_aligns_with_nav_content() {
        let mut rt = Runtime::new(
            Settings::from_config(Config::default()),
            view,
            SETTINGS_SIZE,
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let elements = rt.elements();
        let search = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("settings-search"))
            .expect("search field missing");
        let widget = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("simulation-widget"))
            .expect("simulation widget missing");
        assert!(
            (widget.rect[0] - search.rect[0]).abs() < 1.0
                && (widget.rect[0] + widget.rect[2] - search.rect[0] - search.rect[2]).abs() < 1.0,
            "simulation widget {:?} does not line up with search {:?}",
            widget.rect,
            search.rect
        );
    }

    #[test]
    fn pane_content_leaves_a_bottom_margin() {
        let mut s = Settings::from_config(Config::default());
        s.pane = Pane::Behavior;
        let mut rt = Runtime::new(s, view, SETTINGS_SIZE, Env::new(true, 2.0));
        rt.frame(0.0);
        let scroll = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("pane-scroll"))
            .expect("pane-scroll missing");
        let cx = scroll.rect[0] + scroll.rect[2] / 2.0;
        let cy = scroll.rect[1] + scroll.rect[3] / 2.0;
        for _ in 0..60 {
            rt.wheel(cx, cy, -400.0);
            rt.frame(0.0);
        }

        let elements = rt.elements();
        let scroll = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("pane-scroll"))
            .expect("pane-scroll missing");
        let viewport_bottom = scroll.rect[1] + scroll.rect[3];
        let last = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("float-direction"))
            .expect("last Behavior row missing");
        let gap = viewport_bottom - (last.rect[1] + last.rect[3]);
        assert!(
            gap > 20.0,
            "the last row must not sit flush with the viewport bottom: gap {gap}"
        );
        assert!(
            (gap - PANE_BOTTOM_PAD).abs() < 2.0,
            "expected a ~{PANE_BOTTOM_PAD}px bottom margin, got {gap}"
        );
    }
}
