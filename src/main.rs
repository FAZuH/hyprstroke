use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::SystemTime;

mod workspace;

use hyprstroke::config::Config;
use hyprstroke::config::Motion;
use hyprstroke::config::WorkspaceMode;
use hyprstroke::cursor;
use hyprstroke::proto::Event;
use hyprstroke::proto::{self};
use hyprstroke::settings::Settings;
use hyprstroke::settings::{self};
use hyprstroke::sizing;
use hyprstroke::state::State;
use hyprstroke::view;
use rune::App;
use rune::AppSpec;
use rune::OverlayHandle;
use rune::OverlayPlacement;
use rune::OverlaySpec;
use rune::Tx;
use workspace::ActiveWorkspace;

const CONFIG_POLL: Duration = Duration::from_millis(250);
const WORKSPACE_POLL: Duration = Duration::from_millis(100);

const SHORT_HELP: &str = "usage: hyprstroke [settings|config|tray|install]\n  settings  open the settings UI\n  config    read or write config.toml (see `hyprstroke config --help`)\n  tray      start the overlay and its tray\n  install   install or remove the app (see `hyprstroke install --help`)\n  --help    show this help\n";

const VALUE_FLAGS: &[&str] = &[
    "--snap-on-patch",
    "--hot-control",
    "--snap",
    "--scene",
    "--variant",
    "--at",
    "--size",
    "--scale",
    "--theme",
    "--scroll-bars",
    "--script",
    "--frames",
    "--start",
    "--fps",
    "--out",
    "--video",
    "--duration",
    "--keys-theme",
    "--desktop",
    "--tree",
    "--html",
    "--html-template",
    "--html-widths",
    "--trace",
    "--strip",
    "--crop",
    "--cols",
    "--every",
    "--window",
    "--cpu-boot",
    "--cpu-boot-threads",
];

/// True only for a standalone `-h`/`--help`. A token that is the value of a
/// value-taking Rune flag (for example `--script --help`) is not a help request.
pub fn short_help_requested(args: &[String]) -> bool {
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        match arg.as_str() {
            "-h" | "--help" => return true,
            flag if VALUE_FLAGS.contains(&flag) => skip_next = true,
            _ => {}
        }
    }
    false
}

fn runs_settings(args: &[String]) -> bool {
    args.iter()
        .any(|arg| arg == "settings" || arg == "--settings")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartupAction {
    Help,
    Settings,
    Config,
    Tray,
    Install,
    Overlay,
}

fn install_requested(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("install" | "uninstall")
    )
}

fn config_requested(args: &[String]) -> bool {
    args.first().map(String::as_str) == Some("config")
}

fn tray_requested(args: &[String]) -> bool {
    matches!(args.first().map(String::as_str), Some("tray"))
}

fn startup_action(args: &[String]) -> StartupAction {
    if install_requested(args) {
        StartupAction::Install
    } else if config_requested(args) {
        StartupAction::Config
    } else if short_help_requested(args) {
        StartupAction::Help
    } else if tray_requested(args) {
        StartupAction::Tray
    } else if runs_settings(args) {
        StartupAction::Settings
    } else {
        StartupAction::Overlay
    }
}

fn run_install(args: &[String]) -> i32 {
    match hyprstroke::install::parse(args) {
        Ok(None) => {
            print!("{}", hyprstroke::install::help(args));
            0
        }
        Ok(Some(invocation)) => {
            let sources = match hyprstroke::install::Sources::discover(&invocation.options) {
                Ok(sources) => sources,
                Err(err) => {
                    eprintln!("hyprstroke install: {err}");
                    return 1;
                }
            };
            let mut out = std::io::stdout();
            match hyprstroke::install::execute(&invocation, &sources, &mut out) {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("hyprstroke install: {err}");
                    1
                }
            }
        }
        Err(err) => {
            eprintln!("hyprstroke install: {err}");
            1
        }
    }
}

fn run_tray() -> i32 {
    hyprstroke::tray::start_service()
}

fn run_config(args: &[String]) -> i32 {
    let command = match hyprstroke::config_cli::parse(args) {
        Ok(Some(command)) => command,
        Ok(None) => {
            print!("{}", hyprstroke::config_cli::HELP);
            return 0;
        }
        Err(err) => {
            eprintln!("hyprstroke config: {err}");
            return 1;
        }
    };
    let mut out = std::io::stdout();
    match hyprstroke::config_cli::execute(&command, &Config::path(), &mut out) {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("hyprstroke config: {err}");
            1
        }
    }
}

fn overlay_state(cfg: Config) -> State {
    let mut state = State::new(cfg);
    state.set_surface(cursor::screen_size());
    state
}

fn init() -> State {
    overlay_state(Config::load_or_default())
}

fn animating(state: &State) -> bool {
    !state.keys.is_empty()
        && (state.config.motion == Motion::FreeFloat
            || state.config.anchor_source == hyprstroke::config::AnchorSource::Cursor)
}

fn poll(state: &mut State, _: f64, tx: &mut Tx) -> bool {
    let changed = state.expire_elapsed();
    if !state.keys.is_empty() {
        tx.wake_after(Duration::from_millis(16));
    }
    changed || animating(state)
}

fn apply_event(state: &mut State, event: Event) {
    state.apply_event(event);
}

type ResizeCache = Arc<Mutex<(f32, f32)>>;

fn next_resize(cache: &ResizeCache, size: (f32, f32)) -> Option<(f32, f32)> {
    let mut last = cache.lock().unwrap();
    if *last == size {
        None
    } else {
        *last = size;
        Some(size)
    }
}

fn keystroke_resize(cache: &ResizeCache, state: &State) -> Option<(f32, f32)> {
    let size = if state.config.full_screen() {
        state.surface
    } else {
        sizing::overlay_size_for(state, &state.config)
    };
    next_resize(cache, size)
}

fn config_resize(cache: &ResizeCache, state: &State, cfg: &Config) -> Option<(f32, f32)> {
    let size = if cfg.full_screen() {
        state.surface
    } else {
        sizing::overlay_size_for(state, cfg)
    };
    next_resize(cache, size)
}

fn spawn_connector(handle: OverlayHandle<State>, cache: ResizeCache) {
    std::thread::spawn(move || {
        loop {
            match UnixStream::connect(proto::SOCKET_PATH) {
                Ok(mut stream) => {
                    while let Ok(Some(event)) = proto::read_frame(&mut stream) {
                        let overlay = handle.clone();
                        let resize_handle = overlay.clone();
                        let cache = Arc::clone(&cache);
                        overlay.update(move |state, _| {
                            apply_event(state, event);
                            if let Some(size) = keystroke_resize(&cache, state) {
                                resize_handle.resize(size);
                            }
                        });
                    }
                    std::thread::sleep(Duration::from_millis(200));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(500)),
            }
        }
    });
}

fn placement_for(cfg: &Config) -> OverlayPlacement {
    if cfg.full_screen() {
        OverlayPlacement::FullScreen
    } else {
        let (edge, margin, align, inset) = view::geometry(cfg);
        OverlayPlacement::Edge {
            edge,
            margin,
            align,
            inset,
        }
    }
}

fn spawn_cursor_poller(handle: OverlayHandle<State>, started: &Arc<AtomicBool>) {
    if started.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        loop {
            let position = cursor::local_cursor();
            handle.update(move |state, _| state.set_cursor(position));
            std::thread::sleep(Duration::from_millis(50));
        }
    });
}

fn config_mtime() -> Option<SystemTime> {
    std::fs::metadata(Config::path()).ok()?.modified().ok()
}

fn spawn_config_watcher(
    handle: OverlayHandle<State>,
    cache: ResizeCache,
    cursor_started: Arc<AtomicBool>,
    shared: Arc<RwLock<Config>>,
) {
    std::thread::spawn(move || {
        let mut last = config_mtime();
        loop {
            std::thread::sleep(CONFIG_POLL);
            let now = config_mtime();
            if now == last || now.is_none() {
                continue;
            }
            last = now;

            let Ok(cfg) = Config::load(&Config::path()) else {
                continue;
            };
            if let Ok(mut current) = shared.write() {
                *current = cfg.clone();
            }
            let placement = placement_for(&cfg);
            handle.set_placement(Some(placement));
            let resize_handle = handle.clone();
            let cache = Arc::clone(&cache);
            let cursor_handle = handle.clone();
            let use_cursor = cfg.anchor_source == hyprstroke::config::AnchorSource::Cursor;
            let cfg_for_state = cfg;
            handle.update(move |state, _| {
                state.config = cfg_for_state;
                state.set_surface(cursor::screen_size());
                if let Some(size) = config_resize(&cache, state, &state.config) {
                    resize_handle.resize(size);
                }
            });
            if use_cursor {
                spawn_cursor_poller(cursor_handle, &cursor_started);
            }
        }
    });
}

fn visibility(
    mode: &WorkspaceMode,
    id: Option<i32>,
    active: Option<ActiveWorkspace>,
    followed: Option<i32>,
) -> bool {
    match active {
        Some(ws) => workspace::should_show(mode, id, &ws, followed),
        None => true,
    }
}

fn spawn_workspace_watcher(
    handle: OverlayHandle<State>,
    shared: Arc<RwLock<Config>>,
    hidden: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let cfg_guard = shared.read().unwrap_or_else(|e| e.into_inner());
        let (mut mode, mut id) = (cfg_guard.workspace_mode, cfg_guard.workspace_id);
        drop(cfg_guard);

        let active = workspace::active_workspace();
        let mut followed = active.as_ref().map(|ws| ws.id);
        let mut last_visible: Option<bool> = None;
        let mut apply = |visible: bool, hidden: bool| {
            let visible = visible && !hidden;
            if last_visible != Some(visible) {
                if visible {
                    handle.show();
                } else {
                    handle.hide();
                }
                last_visible = Some(visible);
            }
        };
        apply(
            visibility(&mode, id, active, followed),
            hidden.load(Ordering::Relaxed),
        );

        loop {
            std::thread::sleep(WORKSPACE_POLL);
            let cfg_guard = shared.read().unwrap_or_else(|e| e.into_inner());
            let (new_mode, new_id) = (cfg_guard.workspace_mode, cfg_guard.workspace_id);
            drop(cfg_guard);

            let active =
                if matches!(&mode, WorkspaceMode::All) && matches!(&new_mode, WorkspaceMode::All) {
                    None
                } else {
                    workspace::active_workspace()
                };
            if std::mem::discriminant(&new_mode) != std::mem::discriminant(&mode) {
                followed = active.as_ref().map(|ws| ws.id);
            }
            mode = new_mode;
            id = new_id;
            if matches!(&mode, WorkspaceMode::FollowCurrent) && followed.is_none() {
                followed = active.as_ref().map(|ws| ws.id);
            }
            apply(
                visibility(&mode, id, active, followed),
                hidden.load(Ordering::Relaxed),
            );
        }
    });
}

fn settings_spec() -> AppSpec<Settings> {
    AppSpec {
        min_size: Some(settings::MIN_SETTINGS_SIZE),
        poll: Some(settings::poll),
        on_key: Some(settings::sim_zoom_key),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new(
            "hyprstroke settings",
            settings::SETTINGS_SIZE,
            Settings::new,
            settings::view,
        )
    }
}

fn run_settings() {
    rune::run(settings_spec());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let action = startup_action(&args);
    if action == StartupAction::Help {
        print!("{SHORT_HELP}");
        return;
    }
    if action == StartupAction::Install {
        std::process::exit(run_install(&args));
    }
    if action == StartupAction::Config {
        std::process::exit(run_config(&args));
    }
    if action == StartupAction::Settings {
        run_settings();
        return;
    }
    if action == StartupAction::Tray {
        std::process::exit(run_tray());
    }

    let cfg = Config::load_or_default();
    let shared_cfg = Arc::new(RwLock::new(cfg.clone()));
    let use_cursor = cfg.anchor_source == hyprstroke::config::AnchorSource::Cursor;
    let size = sizing::overlay_size_for(&overlay_state(cfg.clone()), &cfg);
    let resize_cache = Arc::new(Mutex::new(size));
    let placement = placement_for(&cfg);
    let (edge, margin, align, inset) = view::geometry(&cfg);

    let spec = AppSpec {
        poll: Some(poll),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new("hyprstroke", size, init, view::view)
    };
    let mut app = App::new(spec).windowless();

    let handle = app.overlay(
        OverlaySpec {
            edge,
            margin,
            align,
            inset,
            interactive: false,
            ..OverlaySpec::new("hyprstroke", size, view::view)
        },
        overlay_state(cfg),
    );
    handle.set_placement(Some(placement));

    let cursor_started = Arc::new(AtomicBool::new(false));
    spawn_connector(handle.clone(), Arc::clone(&resize_cache));
    spawn_config_watcher(
        handle.clone(),
        resize_cache,
        Arc::clone(&cursor_started),
        Arc::clone(&shared_cfg),
    );
    let hidden = Arc::new(AtomicBool::new(false));
    spawn_workspace_watcher(handle.clone(), shared_cfg, Arc::clone(&hidden));
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(err) => {
                eprintln!("hyprstroke tray: could not start the async runtime: {err}");
                return;
            }
        };
        runtime.block_on(hyprstroke::tray::serve(hidden));
    });
    if use_cursor {
        spawn_cursor_poller(handle, &cursor_started);
    }
    app.run();
}

#[cfg(test)]
mod tests {
    use hyprstroke::config::KeyOrientation;
    use hyprstroke::key::from_code;
    use rune::Env;
    use rune::Runtime;

    use super::*;

    #[test]
    fn settings_spec_has_the_intended_minimum_size() {
        let spec = settings_spec();
        assert_eq!(spec.size, settings::SETTINGS_SIZE);
        assert_eq!(spec.min_size, Some(settings::MIN_SETTINGS_SIZE));
        assert!(spec.min_size.unwrap().1 <= spec.size.1);
    }

    const FIT_CODES: &[&str] = &[
        "KEY_A",
        "KEY_B",
        "KEY_C",
        "KEY_D",
        "KEY_E",
        "KEY_F",
        "Shift_L",
        "ControlLeft",
    ];

    fn assert_keys_fit(orientation: KeyOrientation) {
        let cfg = Config {
            key_orientation: orientation,
            ..Default::default()
        };
        let mut state = State::new(cfg);
        for code in FIT_CODES {
            state.feed(from_code(code));
        }
        let surface = sizing::overlay_size_for(&state, &state.config);

        let mut rt = Runtime::new(state, view::view, surface, Env::new(true, 2.0));
        rt.frame(0.0);
        let keys = rt.presented("keys").unwrap().0;

        let tolerance = 1.0;
        assert!(
            keys[0] >= -tolerance && keys[1] >= -tolerance,
            "{orientation:?}: keys start outside surface {surface:?}: {keys:?}"
        );
        assert!(
            keys[0] + keys[2] <= surface.0 + tolerance
                && keys[1] + keys[3] <= surface.1 + tolerance,
            "{orientation:?}: keys end outside surface {surface:?}: {keys:?}"
        );
    }

    #[test]
    fn derived_horizontal_surface_fits_all_keys() {
        assert_keys_fit(KeyOrientation::Horizontal);
    }

    #[test]
    fn derived_vertical_surface_fits_all_keys() {
        assert_keys_fit(KeyOrientation::Vertical);
    }

    #[test]
    fn config_resize_invalidates_the_keystroke_cache() {
        let cfg = Config::default();
        let initial = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        let cache = Arc::new(Mutex::new(initial));

        let mut populated = State::new(cfg.clone());
        for code in ["Shift_L", "Super_L", "CapsLock", "ControlLeft"] {
            populated.feed(from_code(code));
        }
        assert_eq!(
            keystroke_resize(&cache, &populated),
            None,
            "key events must not resize a fixed-width surface"
        );

        let mut changed = cfg;
        changed.max_keys = 4;
        let empty = State::new(changed.clone());
        let smaller = sizing::overlay_size_for(&empty, &changed);
        assert!(
            smaller.0 < initial.0,
            "a smaller max_keys must shrink the surface"
        );
        assert_eq!(
            config_resize(&cache, &empty, &changed),
            Some(smaller),
            "the config change must resize"
        );
    }

    #[test]
    fn full_screen_resize_never_shrinks_below_the_surface() {
        let cfg = Config {
            motion: Motion::FreeFloat,
            key_orientation: KeyOrientation::Vertical,
            ..Default::default()
        };
        let mut state = State::new(cfg.clone());
        state.set_surface((1200.0, 900.0));
        let cache = Arc::new(Mutex::new(state.surface));

        for code in ["Shift_L", "Super_L", "CapsLock", "ControlLeft"] {
            state.feed(from_code(code));
        }
        assert_eq!(
            keystroke_resize(&cache, &state),
            None,
            "keystrokes must not shrink a full-screen overlay"
        );
        assert_eq!(
            config_resize(&cache, &state, &cfg),
            None,
            "a full-screen config must keep the surface size"
        );
    }

    #[test]
    fn key_events_feed_and_release_leaves_labels_unchanged() {
        let mut state = State::new(Config::default());
        apply_event(
            &mut state,
            Event::KeyPress {
                code: "KeyA".into(),
            },
        );
        assert_eq!(state.labels(), "A");
        apply_event(
            &mut state,
            Event::KeyRelease {
                code: "KeyA".into(),
            },
        );
        assert_eq!(state.labels(), "A");
    }

    #[test]
    fn overlay_size_grows_with_max_keys() {
        let mut cfg = Config {
            max_keys: 4,
            ..Default::default()
        };
        let small = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        cfg.max_keys = 16;
        let large = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        assert!(large.0 > small.0);
    }

    #[test]
    fn vertical_overlay_size_grows_height() {
        let mut cfg = Config {
            key_orientation: KeyOrientation::Vertical,
            max_keys: 4,
            ..Default::default()
        };
        let small = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        cfg.max_keys = 16;
        let large = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        assert!(
            large.1 > small.1,
            "vertical surface height must follow max_keys"
        );
    }

    #[test]
    fn explicit_size_overrides_the_derived_size() {
        let cfg = Config {
            width: Some(500.0),
            height: Some(50.0),
            ..Default::default()
        };
        let state = State::new(cfg.clone());
        assert_eq!(sizing::overlay_size_for(&state, &cfg), (500.0, 50.0));
    }

    #[test]
    fn animating_tracks_active_keys_and_modes() {
        let mut state = State::new(Config::default());
        assert!(!animating(&state), "default anchored mode must not animate");

        state.feed(from_code("KEY_A"));
        assert!(
            !animating(&state),
            "anchored mode with keys must not animate"
        );

        state.config.motion = Motion::FreeFloat;
        assert!(animating(&state), "free float with keys must animate");
        state.keys.clear();
        assert!(
            !animating(&state),
            "free float without keys must not animate"
        );

        state.config.motion = Motion::Anchored;
        state.config.anchor_source = hyprstroke::config::AnchorSource::Cursor;
        state.feed(from_code("KEY_B"));
        assert!(animating(&state), "cursor mode with keys must animate");
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn short_help_requested_accepts_standalone_help_tokens() {
        assert!(short_help_requested(&args(&["--help"])));
        assert!(short_help_requested(&args(&["-h"])));
        assert!(short_help_requested(&args(&[
            "--snap", "out.png", "--help"
        ])));
    }

    #[test]
    fn short_help_requested_ignores_help_used_as_a_flag_value() {
        assert!(!short_help_requested(&args(&["--script", "--help"])));
        assert!(!short_help_requested(&args(&["--tree", "-h"])));
        assert!(!short_help_requested(&args(&["--trace", "--help"])));
    }

    #[test]
    fn short_help_requested_leaves_rune_tooling_flags_alone() {
        assert!(!short_help_requested(&args(&["--snap", "out.png"])));
        assert!(!short_help_requested(&args(&["--tree", "keys"])));
        assert!(!short_help_requested(&args(&[])));
    }

    #[test]
    fn settings_tokens_are_recognized() {
        assert!(runs_settings(&args(&["settings"])));
        assert!(runs_settings(&args(&["--settings"])));
        assert!(runs_settings(&args(&["--help", "settings"])));
        assert!(!runs_settings(&args(&["--help"])));
        assert_eq!(
            SHORT_HELP,
            "usage: hyprstroke [settings|config|tray|install]\n  settings  open the settings UI\n  config    read or write config.toml (see `hyprstroke config --help`)\n  tray      start the overlay and its tray\n  install   install or remove the app (see `hyprstroke install --help`)\n  --help    show this help\n"
        );
    }

    #[test]
    fn tray_subcommand_is_recognized() {
        assert_eq!(startup_action(&args(&["tray"])), StartupAction::Tray);
        assert_eq!(
            startup_action(&args(&["tray", "--help"])),
            StartupAction::Help
        );
        assert_eq!(
            startup_action(&args(&["install", "tray"])),
            StartupAction::Install
        );
        assert_eq!(
            startup_action(&args(&["--script", "tray"])),
            StartupAction::Overlay
        );
    }

    #[test]
    fn config_subcommand_takes_precedence_over_help_and_settings() {
        assert_eq!(
            startup_action(&args(&["config", "--help"])),
            StartupAction::Config
        );
        assert_eq!(
            startup_action(&args(&["config", "get", "anchor"])),
            StartupAction::Config
        );
        assert_eq!(
            startup_action(&args(&["config", "list", "--json"])),
            StartupAction::Config
        );
        assert!(!config_requested(&args(&["--script", "config"])));
        assert!(!config_requested(&args(&["--help"])));
        assert!(!config_requested(&args(&[])));
    }

    #[test]
    fn install_subcommands_take_precedence_over_help_and_settings() {
        assert_eq!(
            startup_action(&args(&["install", "--help"])),
            StartupAction::Install
        );
        assert_eq!(
            startup_action(&args(&["uninstall", "--dry-run"])),
            StartupAction::Install
        );
        assert_eq!(
            startup_action(&args(&["install", "settings"])),
            StartupAction::Install
        );
        assert!(!install_requested(&args(&["--install"])));
        assert!(!install_requested(&args(&["--script", "install"])));
    }

    #[test]
    fn standalone_help_takes_precedence_over_settings() {
        assert_eq!(
            startup_action(&args(&["settings", "--help"])),
            StartupAction::Help
        );
        assert_eq!(
            startup_action(&args(&["--settings", "-h"])),
            StartupAction::Help
        );
    }

    #[test]
    fn settings_without_help_still_opens_the_settings_ui() {
        assert_eq!(
            startup_action(&args(&["settings"])),
            StartupAction::Settings
        );
        assert_eq!(
            startup_action(&args(&["--settings"])),
            StartupAction::Settings
        );
    }

    #[test]
    fn a_help_flag_used_as_a_value_does_not_override_settings() {
        assert_eq!(
            startup_action(&args(&["--script", "--help", "settings"])),
            StartupAction::Settings
        );
    }

    #[test]
    fn no_args_or_rune_flags_run_the_overlay() {
        assert_eq!(startup_action(&args(&[])), StartupAction::Overlay);
        assert_eq!(
            startup_action(&args(&["--snap", "out.png"])),
            StartupAction::Overlay
        );
    }

    #[test]
    fn keystroke_resize_ignores_label_content() {
        let cfg = Config::default();
        let initial = sizing::overlay_size_for(&State::new(cfg.clone()), &cfg);
        let cache = Arc::new(Mutex::new(initial));

        let mut narrow = State::new(cfg.clone());
        for code in ["KEY_A", "KEY_B"] {
            narrow.feed(from_code(code));
        }
        assert_eq!(
            keystroke_resize(&cache, &narrow),
            None,
            "short labels changed the surface"
        );

        let mut wide = State::new(cfg.clone());
        for code in ["Shift_L", "Super_L", "CapsLock", "ControlLeft"] {
            wide.feed(from_code(code));
        }
        assert_eq!(
            keystroke_resize(&cache, &wide),
            None,
            "long labels changed the surface"
        );
    }

    #[test]
    fn overlay_state_starts_with_the_real_screen_size() {
        let state = overlay_state(Config::default());
        assert_eq!(state.surface, cursor::screen_size());
    }

    #[test]
    fn visibility_fails_open_when_hyprctl_is_unavailable() {
        assert!(visibility(
            &WorkspaceMode::FollowCurrent,
            None,
            None,
            Some(11)
        ));
        assert!(visibility(&WorkspaceMode::Specific, Some(11), None, None));
        assert!(visibility(&WorkspaceMode::All, None, None, None));
    }

    #[test]
    fn visibility_delegates_a_known_workspace_to_should_show() {
        let ws = ActiveWorkspace {
            id: 11,
            name: "11".to_owned(),
        };
        assert!(visibility(
            &WorkspaceMode::Specific,
            Some(11),
            Some(ws.clone()),
            None
        ));
        assert!(!visibility(
            &WorkspaceMode::Specific,
            Some(12),
            Some(ws),
            None
        ));
    }
}
