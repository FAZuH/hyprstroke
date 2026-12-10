//! `hyprstroke install`: install the client into the user's XDG directories and
//! the root daemon's systemd unit, and remove them again.

use std::ffi::CString;
use std::fs;
use std::io::Write;
use std::io::{self};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use serde::Deserialize;
use serde::Serialize;

use crate::proto::OWNER_UID;

pub const CLIENT_BIN: &str = "hyprstroke";
pub const DAEMON_BIN: &str = "hyprstroked";
pub const UNIT_NAME: &str = "hyprstroked.service";
pub const USER_UNIT_NAME: &str = "hyprstroke.service";
pub const SERVICE_GROUP: &str = "hyprstroke";
pub const DEFAULT_DAEMON_DIR: &str = "/usr/local/bin";
pub const DEFAULT_UNIT_DIR: &str = "/etc/systemd/system";
pub const UNIT_MARKER: &str =
    "# Installed by `hyprstroke install`; remove with `hyprstroke uninstall`.";
pub const MANIFEST_VERSION: u32 = 1;

const UNIT_TEMPLATE: &str = include_str!("../hyprstroked.service");
const CONFIG_EXAMPLE: &str = include_str!("../config.example.toml");
const ICON: &str = include_str!("../assets/hyprstroke.svg");

pub const HELP: &str = "\
usage: hyprstroke install [OPTIONS]
       hyprstroke uninstall [OPTIONS]

Install the client into your XDG directories and the root daemon's systemd
unit, or remove them again. Re-running install updates the files in place.

Options:
  --bin-dir DIR      client directory (default: ~/.local/bin)
  --daemon-dir DIR   daemon directory (default: /usr/local/bin)
  --unit-dir DIR     systemd unit directory (default: /etc/systemd/system)
  --no-service       install only the client, desktop entry, icon and config
  --no-start         write the user unit but do not enable or start it
                     (no effect with --no-service)
  --dry-run          print the actions without changing anything
  --force            overwrite files this command did not install
  -h, --help         show this help
";

pub const UNINSTALL_HELP: &str = "\
usage: hyprstroke uninstall [OPTIONS]

Remove the client, desktop entry, icon, daemon and systemd units that install
placed. The config file is kept unless --purge is given; presets are always
kept. The hyprstroke group is removed when nothing else uses it.

Options:
  --purge            also remove the config file
  --dry-run          print the actions without changing anything
  --force            remove the unit even if this command did not install it
  -h, --help         show this help
";

/// What `install` will do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Install,
    Uninstall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub mode: Mode,
    pub options: Options,
}

/// Resolved target paths and flags for one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub bin_dir: PathBuf,
    pub daemon_dir: PathBuf,
    pub unit_dir: PathBuf,
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub no_service: bool,
    pub no_start: bool,
    pub purge: bool,
    pub dry_run: bool,
    pub force: bool,
}

impl Options {
    pub fn from_env() -> Self {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("/tmp/.local/share"));
        let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("/tmp/.config"));
        let bin_dir = dirs::executable_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".local/bin"));
        Self {
            bin_dir,
            daemon_dir: PathBuf::from(DEFAULT_DAEMON_DIR),
            unit_dir: PathBuf::from(DEFAULT_UNIT_DIR),
            data_dir,
            config_dir,
            no_service: false,
            no_start: false,
            purge: false,
            dry_run: false,
            force: false,
        }
    }

    pub fn client_path(&self) -> PathBuf {
        self.bin_dir.join(CLIENT_BIN)
    }

    pub fn daemon_path(&self) -> PathBuf {
        self.daemon_dir.join(DAEMON_BIN)
    }

    pub fn unit_path(&self) -> PathBuf {
        self.unit_dir.join(UNIT_NAME)
    }

    /// The user unit that starts the overlay at login.
    pub fn user_unit_path(&self) -> PathBuf {
        self.config_dir
            .join("systemd")
            .join("user")
            .join(USER_UNIT_NAME)
    }

    pub fn desktop_path(&self) -> PathBuf {
        self.data_dir
            .join("applications")
            .join("hyprstroke.desktop")
    }

    pub fn icon_path(&self) -> PathBuf {
        self.data_dir
            .join("icons/hicolor/scalable/apps")
            .join("hyprstroke.svg")
    }

    pub fn manifest_path(&self) -> PathBuf {
        self.data_dir.join("hyprstroke").join("install.toml")
    }

    pub fn config_path(&self) -> PathBuf {
        self.config_dir.join("hyprstroke").join("config.toml")
    }
}

enum Parsed {
    Help(Mode),
    Run(Invocation),
}

fn walk(args: &[String]) -> Result<Parsed, String> {
    let Some(command) = args.first() else {
        return Ok(Parsed::Help(Mode::Install));
    };
    let mode = match command.as_str() {
        "install" => Mode::Install,
        "uninstall" => Mode::Uninstall,
        other => return Err(format!("unknown command {other:?}")),
    };
    let mut options = Options::from_env();
    let mut i = 1;
    while i < args.len() {
        let (flag, inline) = match args[i].split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_owned())),
            _ => (args[i].as_str(), None),
        };
        match flag {
            "-h" | "--help" => return Ok(Parsed::Help(mode)),
            "--purge" => options.purge = true,
            "--no-service" => options.no_service = true,
            "--no-start" => options.no_start = true,
            "--dry-run" => options.dry_run = true,
            "--force" => options.force = true,
            "--bin-dir" => options.bin_dir = value(inline, args, &mut i, flag)?.into(),
            "--daemon-dir" => options.daemon_dir = value(inline, args, &mut i, flag)?.into(),
            "--unit-dir" => options.unit_dir = value(inline, args, &mut i, flag)?.into(),
            other => {
                return Err(format!(
                    "unknown option {other:?}; try `hyprstroke install --help`"
                ));
            }
        }
        i += 1;
    }
    Ok(Parsed::Run(Invocation { mode, options }))
}

/// Parses the arguments after the programme name: `install ...` or `uninstall ...`.
/// `Ok(None)` means help was requested.
pub fn parse(args: &[String]) -> Result<Option<Invocation>, String> {
    match walk(args)? {
        Parsed::Help(_) => Ok(None),
        Parsed::Run(invocation) => Ok(Some(invocation)),
    }
}

/// The help text for the mode the arguments select.
pub fn help(args: &[String]) -> &'static str {
    let mode = match walk(args) {
        Ok(Parsed::Help(mode)) => mode,
        Ok(Parsed::Run(invocation)) => invocation.mode,
        Err(_) => Mode::Install,
    };
    match mode {
        Mode::Install => HELP,
        Mode::Uninstall => UNINSTALL_HELP,
    }
}

fn value(
    inline: Option<String>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<String, String> {
    if let Some(value) = inline {
        if !value.is_empty() {
            return Ok(value);
        }
        return Err(format!("{flag} needs a value"));
    }
    *i += 1;
    args.get(*i)
        .filter(|value| !value.is_empty())
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

/// The binaries to install: the running client and the daemon beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sources {
    pub client: PathBuf,
    pub daemon: PathBuf,
}

impl Sources {
    /// The client is the running executable. The daemon is looked up beside it,
    /// then at its installed location, then on `PATH`, so install works both
    /// from a build tree and from an installed copy.
    pub fn discover(options: &Options) -> Result<Self, Error> {
        let client = std::env::current_exe().map_err(|source| Error::io(CLIENT_BIN, source))?;
        let mut candidates = Vec::new();
        if let Some(dir) = client.parent() {
            candidates.push(dir.join(DAEMON_BIN));
        }
        candidates.push(options.daemon_path());
        if let Some(path) = search_path(DAEMON_BIN) {
            candidates.push(path);
        }
        let daemon = candidates
            .iter()
            .find(|path| path.is_file())
            .cloned()
            .ok_or_else(|| Error::MissingDaemon {
                searched: candidates.clone(),
            })?;
        Ok(Self { client, daemon })
    }
}

fn search_path(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(bin))
        .find(|candidate| candidate.is_file())
}

/// Runs one install or uninstall.
pub fn execute(
    invocation: &Invocation,
    sources: &Sources,
    out: &mut dyn Write,
) -> Result<(), Error> {
    let mut run = Run {
        opts: &invocation.options,
        out,
        sudo_primed: false,
    };
    run.check_user()?;
    match invocation.mode {
        Mode::Install => run.install(sources),
        Mode::Uninstall => run.uninstall(),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("run as your normal user, not root: the installer asks for sudo itself")]
    RunsAsRoot,
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the daemon binary was not found; looked for {searched:?}")]
    MissingDaemon { searched: Vec<PathBuf> },
    #[error("{path} is owned by the {package} package; refusing to overwrite it (use --force)")]
    PackageOwned { path: PathBuf, package: String },
    #[error("{0} was not installed by this command; refusing to touch it (use --force)")]
    ForeignFile(PathBuf),
    #[error("hyprstroke is not installed: no manifest at {0}")]
    NotInstalled(PathBuf),
    #[error("unsupported install manifest version {0}; reinstall hyprstroke")]
    ManifestVersion(u32),
    #[error("cannot serialise the install manifest: {0}")]
    Manifest(#[from] toml::ser::Error),
    #[error("cannot parse {path}: {source}")]
    ManifestParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("{command} failed with {status}")]
    Command { command: String, status: String },
    #[error("the rendered unit for {path} is invalid: {stderr}")]
    InvalidUnit { path: PathBuf, stderr: String },
}

impl Error {
    fn io(path: impl AsRef<Path>, source: io::Error) -> Self {
        Self::Io {
            path: path.as_ref().to_path_buf(),
            source,
        }
    }
}

/// What install placed, so uninstall removes exactly that.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub service: bool,
    pub group: bool,
    pub config: PathBuf,
    pub files: Vec<PathBuf>,
    pub daemon: Option<PathBuf>,
    pub unit: Option<PathBuf>,
    /// The user unit that starts the overlay; absent in older manifests.
    #[serde(default)]
    pub user_unit: Option<PathBuf>,
}

impl Manifest {
    pub fn load(path: &Path) -> Result<Option<Self>, Error> {
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text)
                .map(Some)
                .map_err(|source| Error::ManifestParse {
                    path: path.to_path_buf(),
                    source,
                }),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(Error::io(path, source)),
        }
    }
}

struct Run<'a> {
    opts: &'a Options,
    out: &'a mut dyn Write,
    sudo_primed: bool,
}

impl Run<'_> {
    fn note(&mut self, message: impl AsRef<str>) {
        let _ = writeln!(self.out, "{}", message.as_ref());
    }

    fn check_user(&mut self) -> Result<(), Error> {
        let uid = effective_uid();
        if uid == 0 {
            return Err(Error::RunsAsRoot);
        }
        if uid != OWNER_UID {
            self.note(format!(
                "warning: the daemon only serves uid {OWNER_UID}, but you are uid {uid}"
            ));
        }
        Ok(())
    }

    fn install(&mut self, sources: &Sources) -> Result<(), Error> {
        let client = self.opts.client_path();
        self.guard_target(&client)?;
        self.copy_file(&sources.client, &client, 0o755)?;

        let desktop = self.opts.desktop_path();
        self.write_file(&desktop, render_desktop_entry(&client).as_bytes(), 0o644)?;

        let icon = self.opts.icon_path();
        self.write_file(&icon, ICON.as_bytes(), 0o644)?;

        self.install_config()?;

        let mut manifest = Manifest {
            version: MANIFEST_VERSION,
            service: false,
            group: false,
            config: self.opts.config_path(),
            files: vec![client.clone(), desktop, icon],
            daemon: None,
            unit: None,
            user_unit: None,
        };

        if self.opts.no_service {
            self.note("skipped the daemon and the systemd units (--no-service)");
        } else {
            self.install_user_unit(&client, &mut manifest)?;

            manifest.service = true;
            manifest.group = true;

            if !sources.daemon.is_file() {
                return Err(Error::MissingDaemon {
                    searched: vec![sources.daemon.clone()],
                });
            }
            let daemon = self.opts.daemon_path();
            let unit = self.opts.unit_path();
            self.guard_target(&daemon)?;
            self.guard_unit(&unit)?;

            if self.needs_root() {
                self.prime_sudo()?;
            }
            self.ensure_group()?;
            self.stop_service()?;

            if same_file(&sources.daemon, &daemon) {
                self.note(format!("kept {} (already in place)", daemon.display()));
            } else {
                self.copy_file(&sources.daemon, &daemon, 0o755)?;
            }

            let rendered = render_unit(&daemon, SERVICE_GROUP);
            self.verify_unit(&rendered)?;
            self.write_file(&unit, rendered.as_bytes(), 0o644)?;

            self.systemctl(&["daemon-reload"])?;
            self.systemctl(&["enable", UNIT_NAME])?;
            self.systemctl(&["restart", UNIT_NAME])?;

            manifest.daemon = Some(daemon);
            manifest.unit = Some(unit);
        }

        self.write_manifest(&manifest)?;
        self.path_advice();
        Ok(())
    }

    fn uninstall(&mut self) -> Result<(), Error> {
        let manifest_path = self.opts.manifest_path();
        let manifest = Manifest::load(&manifest_path)?
            .ok_or_else(|| Error::NotInstalled(manifest_path.clone()))?;
        if manifest.version != MANIFEST_VERSION {
            return Err(Error::ManifestVersion(manifest.version));
        }

        if let Some(unit) = &manifest.unit {
            self.guard_unit(unit)?;
            if systemd_is_live(unit) {
                self.prime_sudo()?;
                self.run_privileged(&["systemctl", "disable", "--now", UNIT_NAME])?;
            }
        }
        if let Some(unit) = &manifest.unit {
            self.remove_file(unit)?;
            if systemd_is_live(unit) {
                self.run_privileged(&["systemctl", "daemon-reload"])?;
            }
        }
        if let Some(unit) = &manifest.user_unit {
            if self.user_unit_live()
                && let Err(err) = self.user_systemctl(&["disable", "--now", USER_UNIT_NAME])
            {
                self.note(format!(
                    "systemctl --user disable --now {USER_UNIT_NAME}: tolerated ({err})"
                ));
            }
            self.remove_file(unit)?;
            if self.user_unit_live() {
                self.user_systemctl(&["daemon-reload"])?;
            }
        }
        for file in &manifest.files {
            self.remove_file(file)?;
        }
        if let Some(daemon) = &manifest.daemon {
            self.remove_file(daemon)?;
        }

        if self.opts.purge {
            self.remove_file(&manifest.config)?;
        } else {
            self.note(format!("kept {}", manifest.config.display()));
        }
        if manifest.group {
            self.remove_group(manifest.unit.as_deref())?;
        }

        self.remove_file(&manifest_path)?;
        if !self.opts.dry_run
            && let Some(parent) = manifest_path.parent()
        {
            let _ = fs::remove_dir(parent);
        }
        Ok(())
    }

    fn remove_group(&mut self, unit: Option<&Path>) -> Result<(), Error> {
        let Some(members) = group_members() else {
            return Ok(());
        };
        let unit_live = unit.is_some_and(systemd_is_live);
        match group_action(unit_live, &members) {
            GroupAction::Remove => {
                self.prime_sudo()?;
                self.run_privileged(&["groupdel", SERVICE_GROUP])?;
            }
            GroupAction::Keep(members) if members.is_empty() => {
                self.note(format!(
                    "left the {SERVICE_GROUP} group in place; remove it yourself if nothing else uses it"
                ));
            }
            GroupAction::Keep(members) => {
                self.note(format!(
                    "left the {SERVICE_GROUP} group in place; still used by {}",
                    members.join(", ")
                ));
            }
        }
        Ok(())
    }

    fn install_config(&mut self) -> Result<(), Error> {
        let path = self.opts.config_path();
        if path.exists() {
            self.note(format!("kept existing {}", path.display()));
            return Ok(());
        }
        self.write_file(&path, config_template().as_bytes(), 0o644)
    }

    /// Writes the user unit that starts the overlay at login and enables it
    /// unless `--no-start` was given.
    fn install_user_unit(&mut self, client: &Path, manifest: &mut Manifest) -> Result<(), Error> {
        let unit = self.opts.user_unit_path();
        self.guard_unit(&unit)?;
        let rendered = render_user_unit(client);
        self.write_file(&unit, rendered.as_bytes(), 0o644)?;
        manifest.user_unit = Some(unit);

        if self.user_unit_live() {
            self.user_systemctl(&["daemon-reload"])?;
        }
        if self.opts.no_start {
            self.note(format!(
                "wrote {USER_UNIT_NAME} but did not enable it (--no-start)"
            ));
            return Ok(());
        }
        if !self.user_unit_live() {
            self.note(format!(
                "skipped: systemctl --user enable --now {USER_UNIT_NAME}"
            ));
            return Ok(());
        }
        self.user_systemctl(&["reenable", USER_UNIT_NAME])?;
        self.user_systemctl(&["restart", USER_UNIT_NAME])?;
        Ok(())
    }

    fn write_manifest(&mut self, manifest: &Manifest) -> Result<(), Error> {
        let text = toml::to_string_pretty(manifest)?;
        let path = self.opts.manifest_path();
        self.write_file(&path, text.as_bytes(), 0o644)
    }

    fn path_advice(&mut self) {
        let on_path = std::env::var_os("PATH")
            .map(|path| std::env::split_paths(&path).any(|dir| dir == self.opts.bin_dir))
            .unwrap_or(false);
        if !on_path {
            let bin = self.opts.bin_dir.display();
            self.note(format!(
                "note: {bin} is not on PATH; add it in your shell config:"
            ));
            self.note(format!("  export PATH=\"{bin}:$PATH\""));
        }
        self.note(
            "run `hyprstroke` for the overlay and `hyprstroke settings` for the settings window",
        );
    }

    fn guard_target(&mut self, path: &Path) -> Result<(), Error> {
        if !path.exists() {
            return Ok(());
        }
        if let Some(package) = package_owner(path) {
            if !self.opts.force {
                return Err(Error::PackageOwned {
                    path: path.to_path_buf(),
                    package,
                });
            }
            self.note(format!(
                "warning: overwriting {} owned by the {package} package (--force)",
                path.display()
            ));
        }
        Ok(())
    }

    fn guard_unit(&mut self, path: &Path) -> Result<(), Error> {
        if !path.exists() || self.opts.force {
            return Ok(());
        }
        let text = fs::read_to_string(path).unwrap_or_default();
        if !text.contains(UNIT_MARKER) {
            return Err(Error::ForeignFile(path.to_path_buf()));
        }
        Ok(())
    }

    fn needs_root(&self) -> bool {
        self.real_unit_dir() || self.needs_sudo(&self.opts.daemon_path())
    }

    fn real_unit_dir(&self) -> bool {
        systemd_is_live(&self.opts.unit_path())
    }

    /// True when the user unit lands in the real XDG config directory, so
    /// `systemctl --user` acts on the live manager instead of a test sandbox.
    fn user_unit_live(&self) -> bool {
        dirs::config_dir().is_some_and(|dir| dir == self.opts.config_dir)
    }

    fn needs_sudo(&self, path: &Path) -> bool {
        let dir = path.parent().unwrap_or_else(|| Path::new("/"));
        !writable_dir(dir)
    }

    fn prime_sudo(&mut self) -> Result<(), Error> {
        if self.sudo_primed || self.opts.dry_run {
            return Ok(());
        }
        self.sudo_primed = true;
        self.run_privileged(&["-v"])
    }

    fn run_privileged(&mut self, argv: &[&str]) -> Result<(), Error> {
        let command = format!("sudo {}", argv.join(" "));
        if self.opts.dry_run {
            self.note(format!("would run: {command}"));
            return Ok(());
        }
        let status = Command::new("sudo")
            .args(argv)
            .status()
            .map_err(|source| Error::io("sudo", source))?;
        if !status.success() {
            return Err(Error::Command {
                command,
                status: status.to_string(),
            });
        }
        Ok(())
    }

    fn systemctl(&mut self, argv: &[&str]) -> Result<(), Error> {
        if !self.real_unit_dir() {
            self.note(format!("skipped: systemctl {}", argv.join(" ")));
            return Ok(());
        }
        self.prime_sudo()?;
        self.run_privileged(&["systemctl", argv[0], argv[1..].join(" ").as_str()])
    }

    fn user_systemctl(&mut self, argv: &[&str]) -> Result<(), Error> {
        let command = format!("systemctl --user {}", argv.join(" "));
        if self.opts.dry_run {
            self.note(format!("would run: {command}"));
            return Ok(());
        }
        let status = Command::new("systemctl")
            .arg("--user")
            .args(argv)
            .status()
            .map_err(|source| Error::io("systemctl", source))?;
        if !status.success() {
            return Err(Error::Command {
                command,
                status: status.to_string(),
            });
        }
        Ok(())
    }

    fn stop_service(&mut self) -> Result<(), Error> {
        if !self.real_unit_dir() {
            return Ok(());
        }
        if self.opts.dry_run {
            self.note(format!("would stop {UNIT_NAME} if it is running"));
            return Ok(());
        }
        if service_active() {
            self.prime_sudo()?;
            self.run_privileged(&["systemctl", "stop", UNIT_NAME])?;
        }
        Ok(())
    }

    fn ensure_group(&mut self) -> Result<(), Error> {
        if !self.real_unit_dir() {
            return Ok(());
        }
        let user = current_user()?;
        if !group_exists() {
            self.prime_sudo()?;
            self.run_privileged(&["groupadd", "--system", SERVICE_GROUP])?;
        }
        if !user_in_group(&user) {
            self.prime_sudo()?;
            self.run_privileged(&["usermod", "-aG", SERVICE_GROUP, &user])?;
            self.note(format!(
                "note: log out and back in (or run `newgrp {SERVICE_GROUP}`) so this session joins the {SERVICE_GROUP} group"
            ));
        }
        Ok(())
    }

    fn verify_unit(&mut self, unit: &str) -> Result<(), Error> {
        if !self.real_unit_dir() {
            return Ok(());
        }
        if self.opts.dry_run {
            self.note("would verify the unit with systemd-analyze");
            return Ok(());
        }
        let path = stage_path("verify.service");
        fs::write(&path, unit).map_err(|source| Error::io(&path, source))?;
        let output = Command::new("systemd-analyze")
            .arg("verify")
            .arg(&path)
            .output();
        let _ = fs::remove_file(&path);
        match output {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(Error::InvalidUnit {
                path: self.opts.unit_path(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            }),
            Err(_) => {
                self.note("skipped: systemd-analyze is not available");
                Ok(())
            }
        }
    }

    fn write_file(&mut self, path: &Path, contents: &[u8], mode: u32) -> Result<(), Error> {
        if self.opts.dry_run {
            self.note(format!(
                "would install {} (mode {mode:04o})",
                path.display()
            ));
            return Ok(());
        }
        if self.needs_sudo(path) {
            let staged = stage_path("file");
            fs::write(&staged, contents).map_err(|source| Error::io(&staged, source))?;
            let mode_flag = format!("-Dm{mode:o}");
            let source = staged.display().to_string();
            let target = path.display().to_string();
            let result = self.run_privileged(&["install", &mode_flag, &source, &target]);
            let _ = fs::remove_file(&staged);
            result?;
        } else {
            write_atomic(path, contents, mode)?;
        }
        self.note(format!("installed {}", path.display()));
        Ok(())
    }

    fn copy_file(&mut self, source: &Path, target: &Path, mode: u32) -> Result<(), Error> {
        if self.opts.dry_run {
            self.note(format!(
                "would install {} -> {} (mode {mode:04o})",
                source.display(),
                target.display()
            ));
            return Ok(());
        }
        if self.needs_sudo(target) {
            let mode_flag = format!("-Dm{mode:o}");
            let source = source.display().to_string();
            let target = target.display().to_string();
            self.run_privileged(&["install", &mode_flag, &source, &target])?;
        } else {
            let contents = fs::read(source).map_err(|source_err| Error::io(source, source_err))?;
            write_atomic(target, &contents, mode)?;
        }
        self.note(format!("installed {}", target.display()));
        Ok(())
    }

    fn remove_file(&mut self, path: &Path) -> Result<(), Error> {
        if fs::symlink_metadata(path).is_err() {
            return Ok(());
        }
        if self.opts.dry_run {
            self.note(format!("would remove {}", path.display()));
            return Ok(());
        }
        if self.needs_sudo(path) {
            let target = path.display().to_string();
            self.run_privileged(&["rm", "-f", &target])?;
        } else {
            fs::remove_file(path).map_err(|source| Error::io(path, source))?;
        }
        self.note(format!("removed {}", path.display()));
        Ok(())
    }
}

fn effective_uid() -> u32 {
    unsafe { libc::geteuid() }
}

fn current_user() -> Result<String, Error> {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .map_err(|_| Error::io("USER", io::Error::from(io::ErrorKind::NotFound)))
}

/// What uninstall does with the `hyprstroke` group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupAction {
    /// Delete the group: it is empty and the unit is in the live systemd directory.
    Remove,
    /// Keep the group; these members still belong to it.
    Keep(Vec<String>),
}

/// Decides the fate of the service group. `unit_live` is true when the unit
/// lives in the real systemd directory; `members` is the current member list.
pub fn group_action(unit_live: bool, members: &[String]) -> GroupAction {
    if unit_live && members.is_empty() {
        GroupAction::Remove
    } else {
        GroupAction::Keep(members.to_vec())
    }
}

fn group_exists() -> bool {
    Command::new("getent")
        .args(["group", SERVICE_GROUP])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn group_members() -> Option<Vec<String>> {
    let output = Command::new("getent")
        .args(["group", SERVICE_GROUP])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let members = text.trim_end().rsplit(':').next().unwrap_or_default();
    Some(
        members
            .split(',')
            .filter(|member| !member.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

fn user_in_group(user: &str) -> bool {
    Command::new("id")
        .arg("-nG")
        .arg(user)
        .output()
        .map(|output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout)
                    .split_whitespace()
                    .any(|group| group == SERVICE_GROUP)
        })
        .unwrap_or(false)
}

fn service_active() -> bool {
    Command::new("systemctl")
        .args(["is-active", "--quiet", UNIT_NAME])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn package_owner(path: &Path) -> Option<String> {
    let output = Command::new("pacman").arg("-Qo").arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.split_whitespace().nth(4).map(str::to_owned)
}

fn writable_dir(dir: &Path) -> bool {
    let mut probe = dir;
    loop {
        if probe.exists() {
            let Ok(path) = CString::new(probe.as_os_str().as_bytes()) else {
                return false;
            };
            return unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0;
        }
        match probe.parent() {
            Some(parent) => probe = parent,
            None => return false,
        }
    }
}

fn systemd_is_live(unit: &Path) -> bool {
    unit.parent() == Some(Path::new(DEFAULT_UNIT_DIR))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

fn write_atomic(path: &Path, contents: &[u8], mode: u32) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| Error::io(parent, source))?;
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_owned());
    let temp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&temp, contents).map_err(|source| Error::io(&temp, source))?;
    fs::set_permissions(&temp, fs::Permissions::from_mode(mode))
        .map_err(|source| Error::io(&temp, source))?;
    fs::rename(&temp, path).map_err(|source| Error::io(path, source))
}

fn stage_path(name: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("hyprstroke-{}-{seq}-{name}", std::process::id()))
}

pub fn render_unit(daemon: &Path, group: &str) -> String {
    let unit = UNIT_TEMPLATE
        .replace(
            "ExecStart=/usr/local/bin/hyprstroked",
            &format!("ExecStart={}", systemd_exec_path(daemon)),
        )
        .replace("Group=hyprstroke", &format!("Group={group}"));
    format!("{UNIT_MARKER}\n{unit}")
}

/// The unprivileged user unit: it starts the overlay after the graphical
/// session exists, so the Wayland compositor is already up.
pub fn render_user_unit(client: &Path) -> String {
    format!(
        "{UNIT_MARKER}\n\
         [Unit]\n\
         Description=hyprstroke keystroke overlay\n\
         After=graphical-session.target\n\
         PartOf=graphical-session.target\n\
         \n\
         [Service]\n\
         ExecStart={}\n\
         Restart=on-failure\n\
         RestartSec=2s\n\
         \n\
         [Install]\n\
         WantedBy=graphical-session.target\n",
        systemd_exec_path(client)
    )
}

fn systemd_exec_path(path: &Path) -> String {
    let text = path.display().to_string();
    if text
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '\\'))
    {
        format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        text
    }
}

pub fn render_desktop_entry(client: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=hyprstroke settings\n\
         Comment=Configure the hyprstroke keystroke overlay\n\
         Exec={} settings\n\
         Icon=hyprstroke\n\
         Terminal=false\n\
         Categories=Settings;Utility;\n\
         Keywords=keyboard;keystroke;overlay;\n",
        exec_quote(client)
    )
}

fn exec_quote(path: &Path) -> String {
    let escaped = path
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$")
        .replace('%', "%%");
    format!("\"{escaped}\"")
}

fn config_template() -> String {
    CONFIG_EXAMPLE.replacen("# Copy to ~/.config/hyprstroke/config.toml\n", "", 1)
}
