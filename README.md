<div align="center">

<img src="assets/hyprstroke.svg" alt="hyprstroke logo" width="128" />

# hyprstroke

**A highly configurable keystroke visualizer for Wayland, drawn by a Rune overlay.**

</div>

<hr>

<div align="center">
● <a href="#installation">Installation</a> ﻿ ● <a href="#usage">Usage</a> ﻿ ● <a href="#docs">Docs</a> ﻿ ● <a href="#license">License</a>
</div>

## Installation

Requires Rust, a Wayland compositor, and Hyprland for the workspace and cursor features.

Install:

```sh
cargo build --release
./target/release/hyprstroke install
```

It asks for sudo once and creates the `hyprstroke` group. Log out and back in
afterwards, or run `newgrp hyprstroke`.

Install also writes and enables a systemd user unit
(`~/.config/systemd/user/hyprstroke.service`) so the overlay starts at login.
Pass `--no-start` to write the unit without enabling it.

Uninstall:

```sh
hyprstroke uninstall          # keeps your config and presets
hyprstroke uninstall --purge  # also removes the config
```

`hyprstroke install --help` and `hyprstroke uninstall --help` list the remaining
options.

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

The overlay also starts a system tray (needs a StatusNotifierItem host such as
waybar). `hyprstroke tray` starts the overlay service.

`hyprstroke --help` prints the short summary; a standalone `--help` or `-h` wins over
other arguments. The overlay also accepts Rune's headless tooling flags (`--snap`,
`--tree`, `--trace`, and others).

Configuration lives in `~/.config/hyprstroke/config.toml`. Copy `config.example.toml`
to start; every key is optional. The settings window writes the same file.

Read and write it from a script:

```sh
hyprstroke config get anchor
hyprstroke config set anchor top_left
hyprstroke config list          # every key with its effective value
hyprstroke config list --json
hyprstroke config dump          # the effective config as TOML
```

## Docs

- [Configuration](docs/configuration.md): every `config.toml` key, chords, punctuation names
- [Settings window](docs/settings.md): panes, status card, presets
- [Architecture](docs/dev/architecture.md): daemon and client, trust boundary, where each fact lives
- [Commit and changelog](docs/dev/commit-changelog.md): commit format and release notes

## License

MIT, see [LICENSE](LICENSE).
