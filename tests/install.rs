use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use hyprstroke::install::Invocation;
use hyprstroke::install::Manifest;
use hyprstroke::install::Mode;
use hyprstroke::install::Options;
use hyprstroke::install::Sources;
use hyprstroke::install::UNIT_MARKER;
use hyprstroke::install::{self};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "hyprstroke-install-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn options(root: &Path) -> Options {
    Options {
        bin_dir: root.join("bin"),
        daemon_dir: root.join("daemon"),
        unit_dir: root.join("systemd"),
        data_dir: root.join("data"),
        config_dir: root.join("config"),
        no_service: false,
        no_start: false,
        purge: false,
        dry_run: false,
        force: false,
    }
}

fn sources(root: &Path) -> Sources {
    let dir = root.join("sources");
    fs::create_dir_all(&dir).unwrap();
    let client = dir.join("hyprstroke");
    let daemon = dir.join("hyprstroked");
    fs::write(&client, b"client-binary").unwrap();
    fs::write(&daemon, b"daemon-binary").unwrap();
    Sources { client, daemon }
}

fn invocation(mode: Mode, options: Options) -> Invocation {
    Invocation { mode, options }
}

fn run(invocation: &Invocation, sources: &Sources) -> (Result<(), install::Error>, String) {
    let mut out = Vec::new();
    let result = install::execute(invocation, sources, &mut out);
    (result, String::from_utf8(out).unwrap())
}

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn parse_reads_paths_flags_and_mode() {
    let parsed = install::parse(&args(&[
        "install",
        "--bin-dir=/opt/bin",
        "--daemon-dir",
        "/opt/daemon",
        "--unit-dir",
        "/opt/units",
        "--no-service",
        "--no-start",
        "--dry-run",
        "--force",
    ]))
    .unwrap()
    .unwrap();

    assert_eq!(parsed.mode, Mode::Install);
    assert_eq!(parsed.options.bin_dir, PathBuf::from("/opt/bin"));
    assert_eq!(parsed.options.daemon_dir, PathBuf::from("/opt/daemon"));
    assert_eq!(parsed.options.unit_dir, PathBuf::from("/opt/units"));
    assert!(parsed.options.no_service);
    assert!(parsed.options.no_start);
    assert!(parsed.options.dry_run);
    assert!(parsed.options.force);
}

#[test]
fn parse_defaults_to_the_standard_system_dirs() {
    let parsed = install::parse(&args(&["install"])).unwrap().unwrap();
    assert_eq!(parsed.mode, Mode::Install);
    assert_eq!(parsed.options.daemon_dir, PathBuf::from("/usr/local/bin"));
    assert_eq!(
        parsed.options.unit_dir,
        PathBuf::from("/etc/systemd/system")
    );
    assert!(!parsed.options.no_service);
    assert!(!parsed.options.dry_run);
    assert!(!parsed.options.force);
}

#[test]
fn parse_accepts_uninstall_as_a_command() {
    assert_eq!(
        install::parse(&args(&["uninstall"])).unwrap().unwrap().mode,
        Mode::Uninstall
    );
}

#[test]
fn parse_reads_purge_only_when_given() {
    assert!(
        install::parse(&args(&["uninstall", "--purge"]))
            .unwrap()
            .unwrap()
            .options
            .purge
    );
    assert!(
        !install::parse(&args(&["uninstall"]))
            .unwrap()
            .unwrap()
            .options
            .purge
    );
}

#[test]
fn parse_returns_none_for_help() {
    assert!(
        install::parse(&args(&["install", "--help"]))
            .unwrap()
            .is_none()
    );
    assert!(
        install::parse(&args(&["uninstall", "-h"]))
            .unwrap()
            .is_none()
    );
}

#[test]
fn help_follows_the_selected_mode() {
    assert_eq!(install::help(&args(&["install"])), install::HELP);
    assert_eq!(
        install::help(&args(&["uninstall"])),
        install::UNINSTALL_HELP
    );
    assert!(install::UNINSTALL_HELP.starts_with("usage: hyprstroke uninstall"));
    assert!(install::UNINSTALL_HELP.contains("--purge"));
    assert!(!install::HELP.contains("--purge"));
}

#[test]
fn parse_rejects_unknown_options_and_missing_values() {
    assert!(install::parse(&args(&["install", "--wat"])).is_err());
    assert!(install::parse(&args(&["install", "--uninstall"])).is_err());
    assert!(install::parse(&args(&["install", "--bin-dir"])).is_err());
    assert!(install::parse(&args(&["install", "--bin-dir="])).is_err());
    assert!(install::parse(&args(&["frobnicate"])).is_err());
}

#[test]
fn rendered_unit_uses_the_requested_daemon_and_group() {
    let unit = install::render_unit(Path::new("/opt/hypr/bin/hyprstroked"), "custom");
    assert!(unit.starts_with(UNIT_MARKER));
    assert!(unit.contains("ExecStart=/opt/hypr/bin/hyprstroked"));
    assert!(unit.contains("Group=custom"));
    assert!(!unit.contains("/usr/local/bin/hyprstroked"));
    assert!(unit.contains("Type=exec"));
    assert!(unit.contains("CapabilityBoundingSet=CAP_DAC_READ_SEARCH"));
}

#[test]
fn the_default_rendered_unit_is_the_repo_unit_with_the_marker() {
    let rendered = install::render_unit(
        Path::new("/usr/local/bin/hyprstroked"),
        install::SERVICE_GROUP,
    );
    let repo = include_str!("../hyprstroked.service");
    assert_eq!(rendered, format!("{UNIT_MARKER}\n{repo}"));
}

#[test]
fn rendered_unit_quotes_a_daemon_path_with_spaces() {
    let unit = install::render_unit(Path::new("/opt/my apps/hyprstroked"), "hyprstroke");
    assert!(unit.contains("ExecStart=\"/opt/my apps/hyprstroked\""));
}

#[test]
fn desktop_entry_points_at_the_installed_client() {
    let entry = install::render_desktop_entry(Path::new("/home/user/.local/bin/hyprstroke"));
    assert!(entry.contains("Exec=\"/home/user/.local/bin/hyprstroke\" settings"));
    assert!(entry.contains("Name=hyprstroke\n"));
    assert!(entry.contains("Icon=hyprstroke"));
    assert!(entry.contains("Terminal=false"));
}

#[test]
fn sandboxed_install_writes_everything() {
    let root = TempDir::new("install");
    let opts = options(root.path());
    let sources = sources(root.path());

    let (result, out) = run(&invocation(Mode::Install, opts.clone()), &sources);
    result.unwrap();

    assert_eq!(fs::read(opts.client_path()).unwrap(), b"client-binary");
    assert_eq!(
        fs::metadata(opts.client_path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert_eq!(fs::read(opts.daemon_path()).unwrap(), b"daemon-binary");

    let unit = fs::read_to_string(opts.unit_path()).unwrap();
    assert!(unit.starts_with(UNIT_MARKER));
    assert!(unit.contains(&format!("ExecStart={}", opts.daemon_path().display())));
    assert!(unit.contains("Group=hyprstroke"));

    let user_unit = fs::read_to_string(opts.user_unit_path()).unwrap();
    assert!(user_unit.starts_with(UNIT_MARKER));
    assert!(user_unit.contains(&format!("ExecStart={}", opts.client_path().display())));
    assert!(user_unit.contains("WantedBy=graphical-session.target"));

    let desktop = fs::read_to_string(opts.desktop_path()).unwrap();
    assert!(desktop.contains(&format!(
        "Exec=\"{}\" settings",
        opts.client_path().display()
    )));
    assert!(opts.icon_path().is_file());

    let config = fs::read_to_string(opts.config_path()).unwrap();
    assert!(!config.contains("Copy to ~/.config"));
    assert!(config.contains("max_keys"));

    let manifest = Manifest::load(&opts.manifest_path()).unwrap().unwrap();
    assert!(manifest.service);
    assert_eq!(manifest.daemon, Some(opts.daemon_path()));
    assert_eq!(manifest.unit, Some(opts.unit_path()));
    assert_eq!(manifest.user_unit, Some(opts.user_unit_path()));
    assert!(manifest.files.contains(&opts.client_path()));
    assert!(out.contains("skipped: systemctl daemon-reload"), "{out}");
    assert!(
        out.contains("skipped: systemctl --user enable --now hyprstroke.service"),
        "{out}"
    );
}

#[test]
fn reinstall_keeps_an_existing_config() {
    let root = TempDir::new("reinstall");
    let opts = options(root.path());
    let sources = sources(root.path());

    run(&invocation(Mode::Install, opts.clone()), &sources)
        .0
        .unwrap();
    fs::write(opts.config_path(), "max_keys = 3\n").unwrap();

    let (result, out) = run(&invocation(Mode::Install, opts.clone()), &sources);
    result.unwrap();

    assert_eq!(
        fs::read_to_string(opts.config_path()).unwrap(),
        "max_keys = 3\n"
    );
    assert!(out.contains("kept existing"), "{out}");
}

#[test]
fn uninstall_removes_installed_files_and_keeps_the_config() {
    let root = TempDir::new("uninstall");
    let opts = options(root.path());
    let sources = sources(root.path());

    run(&invocation(Mode::Install, opts.clone()), &sources)
        .0
        .unwrap();
    let (result, out) = run(&invocation(Mode::Uninstall, opts.clone()), &sources);
    result.unwrap();

    assert!(!opts.client_path().exists());
    assert!(!opts.daemon_path().exists());
    assert!(!opts.unit_path().exists());
    assert!(!opts.user_unit_path().exists());
    assert!(!opts.desktop_path().exists());
    assert!(!opts.icon_path().exists());
    assert!(!opts.manifest_path().exists());
    assert!(opts.config_path().is_file());
    assert!(out.contains(&format!("kept {}", opts.config_path().display())));

    let (result, _) = run(&invocation(Mode::Uninstall, opts), &sources);
    assert!(matches!(result, Err(install::Error::NotInstalled(_))));
}

#[test]
fn uninstall_purges_the_config_only_on_request() {
    let root = TempDir::new("purge");
    let opts = options(root.path());
    let sources = sources(root.path());
    let presets = opts.config_path().parent().unwrap().join("presets");
    fs::create_dir_all(&presets).unwrap();
    fs::write(presets.join("work.toml"), "max_keys = 2\n").unwrap();

    run(&invocation(Mode::Install, opts.clone()), &sources)
        .0
        .unwrap();
    let (result, out) = run(&invocation(Mode::Uninstall, opts.clone()), &sources);
    result.unwrap();
    assert!(opts.config_path().is_file());
    assert!(out.contains(&format!("kept {}", opts.config_path().display())));

    run(&invocation(Mode::Install, opts.clone()), &sources)
        .0
        .unwrap();
    let mut purge = opts.clone();
    purge.purge = true;
    let (result, out) = run(&invocation(Mode::Uninstall, purge), &sources);
    result.unwrap();
    assert!(!opts.config_path().exists());
    assert!(out.contains(&format!("removed {}", opts.config_path().display())));
    assert_eq!(
        fs::read_to_string(presets.join("work.toml")).unwrap(),
        "max_keys = 2\n"
    );
}

#[test]
fn the_group_is_removed_only_when_empty_and_the_unit_is_live() {
    let alice = vec!["alice".to_owned()];
    assert_eq!(
        install::group_action(true, &[]),
        install::GroupAction::Remove
    );
    assert_eq!(
        install::group_action(true, &alice),
        install::GroupAction::Keep(alice.clone())
    );
    assert_eq!(
        install::group_action(false, &[]),
        install::GroupAction::Keep(Vec::new())
    );
    assert_eq!(
        install::group_action(false, &alice),
        install::GroupAction::Keep(alice)
    );
}

#[test]
fn install_refuses_to_touch_a_foreign_unit_without_force() {
    let root = TempDir::new("foreign");
    let opts = options(root.path());
    let sources = sources(root.path());
    fs::create_dir_all(opts.unit_path().parent().unwrap()).unwrap();
    fs::write(opts.unit_path(), "[Service]\nExecStart=/bin/false\n").unwrap();

    let (result, _) = run(&invocation(Mode::Install, opts.clone()), &sources);
    assert!(matches!(result, Err(install::Error::ForeignFile(_))));

    let mut forced = opts.clone();
    forced.force = true;
    let (result, _) = run(&invocation(Mode::Install, forced), &sources);
    result.unwrap();
    assert!(
        fs::read_to_string(opts.unit_path())
            .unwrap()
            .starts_with(UNIT_MARKER)
    );
}

#[test]
fn dry_run_changes_nothing() {
    let root = TempDir::new("dry-run");
    let mut opts = options(root.path());
    opts.dry_run = true;
    let sources = sources(root.path());

    let (result, out) = run(&invocation(Mode::Install, opts.clone()), &sources);
    result.unwrap();

    assert!(!opts.bin_dir.exists());
    assert!(!opts.daemon_dir.exists());
    assert!(!opts.unit_dir.exists());
    assert!(!opts.config_path().exists());
    assert!(!opts.manifest_path().exists());
    assert!(out.contains("would install"), "{out}");
}

#[test]
fn no_service_installs_only_the_client_side() {
    let root = TempDir::new("no-service");
    let mut opts = options(root.path());
    opts.no_service = true;
    let mut sources = sources(root.path());
    sources.daemon = root.path().join("missing-hyprstroked");

    let (result, out) = run(&invocation(Mode::Install, opts.clone()), &sources);
    result.unwrap();

    assert!(opts.client_path().is_file());
    assert!(!opts.daemon_path().exists());
    assert!(!opts.unit_path().exists());
    assert!(!opts.user_unit_path().exists());
    assert!(out.contains("skipped the daemon"));

    let manifest = Manifest::load(&opts.manifest_path()).unwrap().unwrap();
    assert!(!manifest.service);
    assert_eq!(manifest.daemon, None);
    assert_eq!(manifest.user_unit, None);
}

#[test]
fn no_start_writes_the_user_unit_without_enabling_it() {
    let root = TempDir::new("no-start");
    let mut opts = options(root.path());
    opts.no_start = true;
    let sources = sources(root.path());

    let (result, out) = run(&invocation(Mode::Install, opts.clone()), &sources);
    result.unwrap();

    assert!(opts.user_unit_path().is_file());
    assert!(out.contains("did not enable it (--no-start)"), "{out}");
    assert!(!out.contains("skipped: systemctl --user enable"), "{out}");

    let manifest = Manifest::load(&opts.manifest_path()).unwrap().unwrap();
    assert_eq!(manifest.user_unit, Some(opts.user_unit_path()));
}

#[test]
fn manifests_without_a_user_unit_still_load() {
    let root = TempDir::new("old-manifest");
    let opts = options(root.path());
    let path = opts.manifest_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        format!(
            "version = 1\nservice = false\ngroup = false\nconfig = \"{}\"\nfiles = []\n",
            opts.config_path().display()
        ),
    )
    .unwrap();

    let manifest = Manifest::load(&path).unwrap().unwrap();
    assert_eq!(manifest.user_unit, None);
    assert_eq!(manifest.config, opts.config_path());
}

#[test]
fn rendered_user_unit_runs_the_installed_client_after_the_graphical_session() {
    let unit = install::render_user_unit(Path::new("/home/user/.local/bin/hyprstroke"));
    assert!(unit.starts_with(UNIT_MARKER));
    assert!(unit.contains("ExecStart=/home/user/.local/bin/hyprstroke"));
    assert!(unit.contains("After=graphical-session.target"));
    assert!(unit.contains("WantedBy=graphical-session.target"));
    assert!(!unit.contains("Group="));

    let quoted = install::render_user_unit(Path::new("/opt/my apps/hyprstroke"));
    assert!(quoted.contains("ExecStart=\"/opt/my apps/hyprstroke\""));
}
