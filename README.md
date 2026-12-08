<div align="center">

# hyprstroke

**A highly configurable keystroke visualizer for Wayland, drawn by a Rune overlay.**

</div>

<hr>

<div align="center">
● <a href="#installation">Installation</a> ﻿ ● <a href="#usage">Usage</a> ﻿ ● <a href="#docs">Docs</a> ﻿ ● <a href="#license">License</a>
</div>

## Installation

Requires Rust, a Wayland compositor, and Hyprland for the workspace and cursor features.

Build both binaries and run the installer:

```sh
cargo build --release
./target/release/hyprstroke install
```

The installer places the client under `$XDG_BIN_HOME` (or `~/.local/bin`), the
desktop entry and icon under `$XDG_DATA_HOME`, a default `config.toml` under
`$XDG_CONFIG_HOME/hyprstroke/`, and the daemon and systemd unit under
`/usr/local/bin` and `/etc/systemd/system`. It creates the `hyprstroke` system
group, adds your user to it, and asks for sudo once. It records what it placed in
`$XDG_DATA_HOME/hyprstroke/install.toml`.

Log out and back in so your session joins the group, or run `newgrp hyprstroke`.

`hyprstroke uninstall` (alias for `hyprstroke install --uninstall`) reverses it.
It keeps the config unless you pass `--purge`, and always keeps the presets
directory. Run `hyprstroke install --help` or `hyprstroke uninstall --help` for
`--dry-run`, `--no-service`, `--purge` and the rest.

<details>
<summary>Manual install</summary>

Build and install both binaries:

```sh
cargo build --release
sudo install -Dm755 target/release/hyprstroke  /usr/local/bin/hyprstroke
sudo install -Dm755 target/release/hyprstroked /usr/local/bin/hyprstroked
```

The root daemon reads `/dev/input`, so your user never joins the `input` group.
It reaches the socket through the `hyprstroke` group. Install the systemd unit:

```sh
sudo groupadd --system hyprstroke
sudo usermod -aG hyprstroke "$USER"
sudo install -m 644 hyprstroked.service /etc/systemd/system/hyprstroked.service
sudo systemctl daemon-reload
sudo systemctl enable --now hyprstroked.service
```

Log out and back in after the group change. See [Architecture](docs/dev/architecture.md) for the trust boundary.

</details>

## Usage

Start the overlay, for example from your compositor autostart:

```sh
hyprstroke
```

Open the settings window:

```sh
hyprstroke settings
```

`hyprstroke --help` prints the short summary; a standalone `--help` or `-h` wins over
other arguments. The overlay also accepts Rune's headless tooling flags (`--snap`,
`--tree`, `--trace`, and others).

Configuration lives in `~/.config/hyprstroke/config.toml`. Copy `config.example.toml`
to start; every key is optional. The settings window writes the same file.

## Docs

- [Configuration](docs/configuration.md): every `config.toml` key, chords, punctuation names
- [Settings window](docs/settings.md): panes, status card, presets
- [Architecture](docs/dev/architecture.md): daemon and client, trust boundary, where each fact lives
- [Commit and changelog](docs/dev/commit-changelog.md): commit format and release notes

## License

MIT, see [LICENSE](LICENSE).
