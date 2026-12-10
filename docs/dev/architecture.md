# Architecture

hyprstroke is a two-process keystroke visualizer for Wayland/Hyprland. A minimal root daemon reads keyboard events with `rdev` over libinput and sends them to an unprivileged client over an authenticated Unix socket. The client draws an always-on-top, click-through overlay with [Rune](https://github.com/anomalyco/rune).

The split is the security boundary: the root daemon reads `/dev/input`, the client never does, and the user is not added to the `input` group. The daemon rejects peers whose uid is not `OWNER_UID`. Keys stay in memory; nothing is written to disk.

## Where the facts live

| Question | Source of truth |
| --- | --- |
| Binaries and entry points | `Cargo.toml` `[[bin]]`, `src/main.rs`, `src/bin/hyprstroked.rs` |
| Wire format, frame limit, socket path, owner uid | `src/proto.rs`; framing tests in `proto::tests` |
| Service units, socket permissions, hardening | `hyprstroked.service` and the rendered user unit; `src/install.rs` |
| Install and uninstall behavior | `hyprstroke install --help`; `tests/install.rs` |
| Config keys and defaults | `config.example.toml`; `src/config.rs` (`KEYS` is the CLI registry) |
| Tray menu and lifecycle | `src/tray.rs`, started by the overlay path in `src/main.rs` |
| Headless UI verification | `scripts/verify/preflight.sh`, `scripts/verify/tap-control.sh` |
| Code layout | `src/lib.rs` module declarations |

## Build and test

```sh
./dev.sh verify   # fmt check, clippy -D warnings, every test
cargo build --release
```

The test suite covers the config, the state machine, chords, dedup, state ids, the
UI, the installer, and formal properties of the state machine and codec
(`tests/formal_state.rs`, proptest). `tests/agent_docs.rs` keeps this page, the
README and `docs/` in step with the code.

## Scope

No audio, key logging, key injection RPC, or macOS/Windows daemon packaging. The root daemon does not read config, run commands, write logs, or inject input. The only autostart is the user unit that starts the overlay client at login; the root daemon is a system unit. The tray runs inside the overlay process, so quitting one stops both.
