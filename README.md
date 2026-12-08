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

Build and install both binaries:

```sh
cargo build --release
sudo install -Dm755 target/release/hyprstroke  /usr/local/bin/hyprstroke
sudo install -Dm755 target/release/hyprstroked /usr/local/bin/hyprstroked
```

The root daemon reads `/dev/input`, so your user never joins the `input` group. It reaches the socket through the `hyprstroke` group. Install the systemd unit:

```sh
sudo groupadd --system hyprstroke
sudo usermod -aG hyprstroke "$USER"
sudo install -m 644 hyprstroked.service /etc/systemd/system/hyprstroked.service
sudo systemctl daemon-reload
sudo systemctl enable --now hyprstroked.service
```

Log out and back in after the group change. See [Architecture](docs/dev/architecture.md) for what the unit sets up.

## Usage

Start the overlay, for example from your compositor autostart:

```sh
hyprstroke
```

Open the settings window:

```sh
hyprstroke settings
```

`hyprstroke --help` prints a short usage summary. A standalone `--help` or `-h` wins over other arguments, so `hyprstroke settings --help` also prints the short summary. The overlay also accepts Rune's headless tooling flags (`--snap`, `--tree`, `--trace`, and others); a help token used as a flag value, such as `--script --help`, does not trigger the short summary.

Configuration lives in `~/.config/hyprstroke/config.toml`. Copy `config.example.toml` to start; every key is optional. The settings window writes the same file.

## Docs

- [Configuration](docs/configuration.md): every `config.toml` key, chords, punctuation names
- [Settings window](docs/settings.md): panes, status card, presets
- [Architecture](docs/dev/architecture.md): daemon and client, wire protocol, service unit, code layout, scope

## License

MIT, see [LICENSE](LICENSE).
