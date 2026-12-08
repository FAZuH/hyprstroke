# hyprstroke

A keystroke visualizer for Wayland/Hyprland. A minimal root daemon reads keyboard events with `rdev` over libinput and sends them to an unprivileged client over an authenticated Unix socket. The client draws an always-on-top, click-through overlay with [Rune](https://github.com/anomalyco/rune).

Your user is not added to the `input` group. The root daemon reads `/dev/input` devices; the client never opens them.

## Binaries

| Binary | Runs as | Role |
| --- | --- | --- |
| `hyprstroked` | root | Reads key events, translates key codes, writes framed events to the socket |
| `hyprstroke` | `fazuh` | Connects to the socket and feeds key presses into a windowless Rune overlay |

The wire format lives only in `src/proto.rs`: `postcard`-encoded `Event::KeyPress` frames with a 4-byte little-endian length prefix. The daemon rejects peers whose uid is not `1000` (`fazuh`), checked with `tokio::net::UnixStream::peer_cred()`. Keys stay in memory; nothing is written to disk.

## Build and test

```sh
cargo fmt -- --check
cargo test
cargo build --release
```

## Install

```sh
install -Dm755 target/release/hyprstroke  ~/.local/bin/hyprstroke
install -Dm755 target/release/hyprstroked ~/.local/bin/hyprstroked
sudo -A install -m 644 hyprstroked.service /etc/systemd/system/hyprstroked.service
sudo -A systemctl daemon-reload
sudo -A systemctl enable --now hyprstroked.service
systemctl status hyprstroked.service
```

Launch the overlay as `fazuh` (for example from your Hyprland autostart; no Hyprland config is changed by this repo):

```sh
~/.local/bin/hyprstroke
```

`hyprstroke --help` prints a short usage summary. A standalone `--help` or `-h` wins over other arguments, so `hyprstroke settings --help` also prints the short summary. `hyprstroke settings` without a help flag opens the settings window. The overlay also accepts Rune's headless tooling flags (`--snap`, `--tree`, `--trace`, and others); a help token used as a flag value, such as `--script --help`, does not trigger the short summary.

The unit runs the daemon as `root:fazuh` (`User=root`, `Group=fazuh`). `RuntimeDirectory=hyprstroke` with mode `2750` creates `/run/hyprstroke` owned `root:fazuh` with the setgid bit. The daemon creates `/run/hyprstroke/hyprstroke.sock` with mode `0620`, so the socket is `root:fazuh` and `fazuh` can connect. The peer-uid check is the access boundary, not file permissions alone.

## Configuration

Copy `config.example.toml` to `~/.config/hyprstroke/config.toml`. The client reads it; the daemon does not. Every key is optional; omitted keys keep their defaults.

- `anchor` picks one of six screen anchors (`top_left` … `bottom_right`). The overlay is pinned to that anchor: content grows inward, so the anchored edge never shifts as keys come and go. Geometry is hardcoded: a bottom anchor keeps a 48-point margin, a top anchor keeps zero, and there is no horizontal inset.
- `width` and `height` override the surface size; omit them to derive the size from the effective key capacity, `font_size`, `padding`, `gap` and a worst-case bubble width. The size depends on the key count only, never on label text. In vertical orientation the derived width follows one bubble and the derived height follows the effective capacity.
- `opacity` is the bubble fill opacity from `0.0` to `1.0`. `font_size`, `font_weight`, `font_family` (`sans` or `mono`), `padding`, `gap` (or its alias `spacing`) and `radius` shape the bubbles.
- Each bubble's width follows its own label: `max(text advance + 2 * padding, font_size * 2.2)`. `min_bubble_width` replaces the `font_size * 2.2` floor when set; omit it (the default) to keep that behaviour. A separated bubble uses the width of its joined label, so it grows with its contents. Labels are never truncated. `text_align` is `left`, `center` (default) or `right`; width still hugs the label, so alignment is most visible on wide combo bubbles.
- `max_keys` caps the number of visible bubbles; the oldest whole combo is dropped when the cap is exceeded. The surface size is derived from a config-only capacity: horizontal uses screen width minus any anchor inset, vertical uses screen height minus the edge margin, both with a worst-case bubble width (`font_size * 11 + padding * 2`, 240 points at the defaults), `gap` and `padding`. Label text never changes that size, so keystrokes never resize the overlay. On a 1536x960pt screen at defaults, the derived surface is 1490pt wide horizontally and 260x414pt vertically.
- `key_orientation` is `horizontal` (default) or `vertical`; vertical stacks the keys from top to bottom.
- `opacity_mode` is `static` (default), `by_length`, `by_time` or `both`. `static` uses `opacity` for every bubble. `by_length` sets opacity by position in the list of shown keys: the newest key is brightest and the oldest is dimmest. `by_time` fades keys as they age. `both` combines the two. `opacity_min` is the floor, `opacity_falloff` is an exponent on the fade factors (`1.0` is linear), and `opacity_fade_ms` sets the age window, defaulting to `key_lifetime_ms`.
- `max_keys`, `key_lifetime_ms` and `show_modifiers` control what is shown and for how long. `max_keys` limits the number of visible bubbles, not characters; separated bubbles can hold more text. `color_modifiers` defaults to `false`; set it to `true` to paint modifier keys with `modifier_background` and `modifier_foreground` instead of the key colors.
- `descriptive_key_names` defaults to `false`, which shows a punctuation glyph such as `.` or `,`. Set it to `true` to show the word name (`Dot`, `Comma`). See [Punctuation glyph names](#punctuation-glyph-names).
- `translate_shifted_keys` defaults to `false`, which labels a Shift chord with the key name (`Shift+4`). Set it to `true` to show the symbol Shift types instead (`$`); Shift+1 becomes `!`. It affects chord labels only and leaves non-chord bubbles unchanged.
- `lowercase_unshifted_letters` defaults to `false`, which shows letters as uppercase (`A`). Set it to `true` to show a letter lowercase unless Shift is held (`a`, `Shift+A`). It combines with `translate_shifted_keys` (`Shift+1` shows `!`). It affects chord labels only, requires `combine_chords = true`, and leaves non-chord bubbles unchanged.
- `combine_chords` defaults to `false`, which keeps one bubble per key press. Set it to `true` to merge overlapping keys into one `+`-joined bubble. `combine_require_modifier` defaults to `false`; set it to `true` to merge only a chord whose first key is a modifier. `chord_hold_ms` defaults to `150`; a held key must be held at least this many milliseconds before the next key joins it in a chord, otherwise the held key stays its own bubble. See [Chords](#chords).
- `deduplicate_repeated_bubbles` defaults to `false`. Set it to `true` to collapse consecutive identical keys or chords into one bubble with an `xN` suffix, such as `A x4` or `Ctrl+S x2`. Only consecutive repeats collapse (`A S A` stays three bubbles). A repeat does not restart the bubble's lifetime; it expires from its first press. `dedupe_between_bubbles` (default `true`) lets chord dedup match a bubble across a separation boundary; `dedupe_letters` (default `false`) includes letter keys in chord dedup.
- Four combo triggers decide which keys share one bubble. All are off by default, which keeps one bubble per key. `separate_by_max_keys` ends a combo every `separation_size` keys (4 by default); `separate_by_space` ends a combo on Space; `separate_by_time` ends a combo after `separation_gap_ms` of idle time (250 by default); `separate_by_enter` ends a combo on Enter. All four can be active at once, and the first trigger reached wins. A Space-closed combo shows a visible `␣` marker; an Enter-closed combo shows `↵`. The marker takes the place of the closing character and makes the bubble grow. `separator` (a single space by default) joins the keys inside one combo. `combo_order` is `right` (default) or `left`: it puts new characters on the right or left of the previous ones. A thin caret marks the insertion edge inside separated bubbles.
- A combo expires as one unit: its lifetime starts at the first key and every character disappears together. Late keys in a combo vanish with it.
- `simulation_reset_on_update` defaults to `false`. It affects only the detached preview in the settings window. When `true`, a config change restarts the preview's keystroke stream from the beginning; when `false`, the stream keeps running and picks up the new styling.
- `separation` is a legacy alias for older configs: `none` leaves all toggles off, `time` enables `separate_by_time`, `count` enables `separate_by_max_keys`, `space` enables `separate_by_space`, and `enter` enables `separate_by_enter`. An explicit `separation_*` field takes precedence per toggle; the alias only fills toggles the config does not set. For example, `separation = "space"` plus `separate_by_time = true` enables both Space and time, while `separate_by_space = false` overrides the alias. The alias is never written back, so saving from the settings window migrates the config to the new fields.
- `motion` is `anchored` (default) or `free_float`. Free-float keys spawn at the anchored edge and drift at `free_float_velocity` points per second (280 by default) in `free_float_direction` (`up` by default, flipped to `down` for a top anchor). Keys may overlap; the newest paints on top.
- `anchor_source` is `screen` (default) or `cursor`. In `cursor` mode the overlay covers the screen and the key cluster follows the pointer using `cursor_anchor_corner` (`bottom_right` by default). If Hyprland IPC is unavailable the cluster falls back to the screen centre.
- `workspace_mode` controls where the overlay is visible: `all` (default) always shows it; `follow_current` shows it only on the workspace that was active when the client started; `specific` shows it only on `workspace_id`. The client polls `hyprctl activeworkspace -j` and shows or hides the overlay; it never sends Hyprland dispatch commands. `workspace_id` accepts negative ids for special workspaces.
- `colors` holds the bubble palette as `#rrggbbaa` strings. The defaults are OpenCode theme tokens. `colors.background` is parsed but not painted: the overlay root stays transparent so the desktop shows through and clicks pass through.
- Unknown keys are ignored, so a config written by a newer build still loads.

### Chords

`combine_chords` is `false` by default, which keeps one bubble per key press. With `true`, overlapping key presses share one bubble joined with `+` in press order: hold Shift, then S, and the bubble shows `Shift+S`. It appears on the first press and grows on each later press; releases emit nothing and the whole chord expires together. Labels follow `descriptive_key_names`. With `translate_shifted_keys = true`, a held Shift is omitted from the label and each key shows the symbol it types (`Shift+4` shows `$`, `Shift+KeyA` shows `A`); without Shift the label is unchanged. With `lowercase_unshifted_letters = true`, a letter with no Shift held shows lowercase (`a`) and shows uppercase when Shift is held (`Shift+A`). Both options affect chord labels only. Chords are a merge toggle, not a separation boundary, so they work with any `separation_*` setting.

### Punctuation glyph names

With `descriptive_key_names = false`, the keys below show the glyph in the middle column. With `true`, they show the name in the right column. Keys with no single-character glyph, such as Enter, Shift, arrows, F-keys and PrintScreen, keep their word label in both modes.

| Key code | Glyph | Descriptive name |
| --- | --- | --- |
| `BackQuote` | `` ` `` | BackQuote |
| `Minus` | `-` | Minus |
| `Equal` | `=` | Equal |
| `LeftBracket` | `[` | LeftBracket |
| `RightBracket` | `]` | RightBracket |
| `SemiColon` | `;` | SemiColon |
| `Quote` | `'` | Quote |
| `BackSlash` | `\` | BackSlash |
| `IntlBackslash` | `\` | IntlBackslash |
| `Comma` | `,` | Comma |
| `Dot` | `.` | Dot |
| `Slash` | `/` | Slash |
| `Kp0` … `Kp9` | `0` … `9` | Kp0 … Kp9 |
| `KpPlus` | `+` | KpPlus |
| `KpMinus` | `-` | KpMinus |
| `KpMultiply` | `*` | KpMultiply |
| `KpDivide` | `/` | KpDivide |
| `KpDecimal` | `.` | KpDecimal |
| `KpComma` | `,` | KpComma |

Right Alt reaches the client as `Unknown(100)` on this host and shows `AltGr`. The wire name `AltGr` is evdev 126 (Right Meta/Super) and shows `Super`. `Alt_L` and `Alt_R` still show `Alt`.

Each rdev code also accepts its evdev alias (`KEY_DOT`, `KEY_KP7`, and so on). The wire carries only the key code, not held modifier state, so shifted symbols such as `!` cannot be derived; the map is static for that reason.

## Settings window

Run `hyprstroke settings` to open a hex-themed settings window. It opens on the General pane and also offers Placement, Appearance and Behavior, with switches, segmented controls, sliders, a text field and hairline separators. The sidebar search box finds settings across the three configuration panes; selecting a result jumps to its pane. Each pane has an icon in the sidebar, and switching panes is instant. Controls sit in a bordered panel, grouped into labelled sections whose rows carry a section icon. Placement holds the anchor source, cursor corner, surface size and workspace visibility; Appearance holds text alignment, opacity and minimum bubble width; Behavior holds the descriptive-name switch, maximum bubbles, the four combo triggers, and separate Combos and Motion sections for combo styling and free-float controls. The General pane has a Simulation section with a switch to reset the detached preview when the config changes. Each edit writes `~/.config/hyprstroke/config.toml` atomically; the running overlay notices the file change and applies the new placement and styling within about 250 ms. Colours can also be edited directly in the TOML file.

The General pane's Status card shows read-only status dots for the root `hyprstroked` daemon and the overlay process, labelled Daemon and Overlay. A green dot means active. The larger outlined Start, Stop and Restart buttons control the overlay process only. Stop and Restart ask for a second press to confirm.

Its Presets card lists four built-in configurations (Balanced, Minimal, Presentation, Trail) and any presets you have saved. Each numbered row shows the preset name and a short description; a "Built in" pill marks the four shipped presets and a "Custom" pill marks yours. Click a row to apply it. An "Active" pill marks the preset currently applied. To save your current settings, type a name in the field at the bottom and press Save; the new preset is written under `~/.config/hyprstroke/presets/` and added to the list. Presets are written only when you press Save or click a row. Settings runs in its own process, so restarting the overlay does not close the window. The root daemon, its socket and group membership are never changed from the UI.

## Scope

No autostart, audio, key logging, key injection RPC, or macOS/Windows daemon packaging. The root daemon does not read config, run commands, write logs, or inject input.
