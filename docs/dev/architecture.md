# Architecture

hyprstroke is a two-process keystroke visualizer for Wayland/Hyprland. A minimal root daemon reads keyboard events with `rdev` over libinput and sends them to an unprivileged client over an authenticated Unix socket. The client draws an always-on-top, click-through overlay with [Rune](https://github.com/anomalyco/rune).

Your user is not added to the `input` group. The root daemon reads `/dev/input` devices; the client never opens them.

## Binaries

| Binary | Runs as | Role |
| --- | --- | --- |
| `hyprstroked` | root | Reads key events, translates key codes, writes framed events to the socket |
| `hyprstroke` | your user | Connects to the socket and feeds key presses into a windowless Rune overlay |

## Wire protocol

The wire format lives only in `src/proto.rs`: `postcard`-encoded `Event::KeyPress` and `Event::KeyRelease` frames with a 4-byte little-endian length prefix.

The daemon rejects peers whose uid is not `OWNER_UID` (`1000`, the first user's uid on most systems), checked with `tokio::net::UnixStream::peer_cred()`. Keys stay in memory; nothing is written to disk.

## Socket and service unit

`hyprstroked.service` runs the daemon as `root:hyprstroke` (`User=root`, `Group=hyprstroke`) from `/usr/local/bin/hyprstroked`. `RuntimeDirectory=hyprstroke` with mode `2750` creates `/run/hyprstroke` owned `root:hyprstroke` with the setgid bit. The daemon creates `/run/hyprstroke/hyprstroke.sock` with mode `0620`, so the socket is `root:hyprstroke` and members of that group can connect. The peer-uid check is the access boundary, not file permissions alone.

`hyprstroke install` renders the unit from `hyprstroked.service`: it writes the daemon path into `ExecStart` and the group name into `Group`, then installs the unit to `/etc/systemd/system/hyprstroked.service`. It creates the `hyprstroke` system group, adds the invoking user to it, and enables and restarts the service. It asks for sudo once per run.

The unit uses `Type=exec` and these hardening settings: `NoNewPrivileges`, `ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`, `ProtectKernelTunables`, `ProtectControlGroups`, `RestrictNamespaces`, `LockPersonality`, and `CapabilityBoundingSet=CAP_DAC_READ_SEARCH`.

The installer records what it placed in `$XDG_DATA_HOME/hyprstroke/install.toml`. Uninstall reads that manifest, disables the service, and removes the recorded files. It keeps the config file unless `--purge` is given, and never touches the presets directory. It deletes the `hyprstroke` group with `groupdel` when the unit is in `/etc/systemd/system` and no member remains; otherwise it prints the members that keep it.

## Code layout

| Path | Contents |
| --- | --- |
| `src/main.rs` | client entry point and CLI flags |
| `src/bin/hyprstroked.rs` | root daemon: rdev capture, socket, broadcast to clients |
| `src/install.rs` | `install` and `uninstall` command: XDG files, daemon and unit, install manifest |
| `src/config.rs` | TOML config schema, defaults, aliases |
| `src/proto.rs` | wire events, socket path, owner uid |
| `src/state.rs` | chord, hold and expiry state machine |
| `src/view.rs` | Rune overlay rendering |
| `src/settings.rs` | settings window |
| `src/sizing.rs` | surface size derivation |
| `src/key.rs` | key code to label mapping |
| `src/presets.rs` | built-in and user presets |
| `src/cursor.rs` | pointer tracking for cursor anchoring |
| `src/workspace.rs` | Hyprland workspace polling |

## Build and test

```sh
cargo fmt -- --check
cargo test
cargo build --release
```

The test suite covers the config, the state machine, chords, dedup, state ids, the UI, and formal properties of the state machine and codec (`tests/formal_state.rs`, proptest).

## Scope

No autostart, audio, key logging, key injection RPC, or macOS/Windows daemon packaging. The root daemon does not read config, run commands, write logs, or inject input.
