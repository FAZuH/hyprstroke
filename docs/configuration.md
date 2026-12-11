# Configuration

Copy `config.example.toml` to `~/.config/hyprstroke/config.toml`. The client reads it; the daemon does not. Every key is optional; omitted keys keep their defaults. Unknown keys are ignored, so a config written by a newer build still loads.

Run `hyprstroke settings` to edit the same file through a GUI; see [Settings window](settings.md).

## Command line

`hyprstroke config` reads and writes the same file without the GUI:

| Command | Effect |
| --- | --- |
| `hyprstroke config get <key>` | print one effective value (or `unset`) |
| `hyprstroke config set <key> <value>` | change one value and save it to `config.toml` |
| `hyprstroke config list [--json]` | print every key with its effective value |
| `hyprstroke config dump` | print the effective config as TOML |

Keys are the names below, with dots for nested tables (`colors.background`).
An unknown key fails and lists the valid keys. Values use the same forms
`config.toml` does: `top_left`, `true`, `12`, `0.5`, or `"a string"`.
Optional numeric keys also accept `unset`.

## Keys

- `anchor` picks one of six screen anchors (`top_left` ... `bottom_right`). The overlay is pinned to that anchor: content grows inward, so the anchored edge never shifts as keys come and go. Geometry is hardcoded: a bottom anchor keeps a 48-point margin, a top anchor keeps zero, and there is no horizontal inset.
- `width` and `height` override the surface size; omit them to derive the size from the effective key capacity, `font_size`, `padding`, `gap` and a worst-case bubble width. The size depends on the key count only, never on label text. In vertical orientation the derived width follows one bubble and the derived height follows the effective capacity.
- `opacity` is the bubble fill opacity from `0.0` to `1.0`. `font_size`, `font_weight`, `font_family` (`sans` or `mono`), `padding`, `gap` (or its alias `spacing`) and `radius` shape the bubbles.
- Each bubble's width follows its own label: `max(text advance + 2 * padding, font_size * 2.2)`. `min_bubble_width` replaces the `font_size * 2.2` floor when set; omit it (the default) to keep that behaviour. A separated bubble uses the width of its joined label, so it grows with its contents. Labels are never truncated. `text_align` is `left`, `center` (default) or `right`; width still hugs the label, so alignment is most visible on wide combo bubbles.
- `max_keys` caps the number of visible bubbles; the oldest whole combo is dropped when the cap is exceeded. The surface size is derived from a config-only capacity: horizontal uses screen width minus any anchor inset, vertical uses screen height minus the edge margin, both with a worst-case bubble width (`font_size * 11 + padding * 2`, 240 points at the defaults), `gap` and `padding`. Label text never changes that size, so keystrokes never resize the overlay. At defaults on a 1536x960pt screen, the derived surface is 1490pt wide horizontally and 260x414pt vertically.
- `key_orientation` is `horizontal` (default) or `vertical`; vertical stacks the keys from top to bottom.
- `opacity_mode` is `static` (default), `by_length`, `by_time` or `both`. `static` uses `opacity` for every bubble. `by_length` sets opacity by position in the list of shown keys: the newest key is brightest and the oldest is dimmest. `by_time` fades keys as they age. `both` combines the two. `opacity_min` is the floor, `opacity_falloff` is an exponent on the fade factors (`1.0` is linear), and `opacity_fade_ms` sets the age window, defaulting to `key_lifetime_ms`.
- `max_keys`, `key_lifetime_ms` and `show_modifiers` control what is shown and for how long. `max_keys` limits the number of visible bubbles, not characters; separated bubbles can hold more text. `color_modifiers` defaults to `false`; set it to `true` to paint modifier keys with `modifier_background` and `modifier_foreground` instead of the key colors.
- `descriptive_key_names` defaults to `false`, which shows a punctuation glyph such as `.` or `,`. Set it to `true` to show the word name (`Dot`, `Comma`). See [Punctuation glyph names](#punctuation-glyph-names).
- `translate_shifted_keys` defaults to `false`, which labels a Shift chord with the key name (`Shift+4`). Set it to `true` to show the symbol Shift types instead (`$`); Shift+1 becomes `!`. It affects chord labels only and leaves non-chord bubbles unchanged.
- `lowercase_unshifted_letters` defaults to `false`, which shows letters as uppercase (`A`). Set it to `true` to show a letter lowercase unless Shift is held (`a`, `Shift+A`). It combines with `translate_shifted_keys` (`Shift+1` shows `!`). It affects chord labels only, requires `combine_chords = true`, and leaves non-chord bubbles unchanged.
- `combine_chords` defaults to `false`, which keeps one bubble per key press. Set it to `true` to merge overlapping keys into one `+`-joined bubble. `combine_require_modifier` defaults to `false`; set it to `true` to merge only a chord whose first key is a modifier. `chord_hold_ms` defaults to `150`; a held key must be held at least this many milliseconds before the next key joins it in a chord, otherwise the held key stays its own bubble. See [Chords](#chords).
- `deduplicate_repeated_bubbles` defaults to `false`. Set it to `true` to collapse consecutive identical keys or chords into one bubble with an `xN` suffix, such as `A x4` or `Ctrl+S x2`. Only consecutive repeats collapse (`A S A` stays three bubbles). A repeat does not restart the bubble's lifetime; it expires from its first press. `dedupe_between_bubbles` (default `true`) lets chord dedup match a bubble across a separation boundary; `dedupe_letters` (default `false`) includes letter keys in chord dedup.
- Four combo triggers decide which keys share one bubble. All are off by default, which keeps one bubble per key. `separate_by_max_keys` ends a combo every `separation_size` keys (4 by default); `separate_by_space` ends a combo on Space; `separate_by_time` ends a combo after `separation_gap_ms` of idle time (250 by default); `separate_by_enter` ends a combo on Enter. All four can be active at once, and the first trigger reached wins. A Space-closed combo shows a visible `␣` marker; an Enter-closed combo shows `↵`; `space_hide_marker` and `enter_hide_marker` hide them, and the closing key is dropped either way. The marker takes the place of the closing character and makes the bubble grow. `separator` (a single space by default) joins the keys inside one combo. `combo_order` is `right` (default) or `left`: it puts new characters on the right or left of the previous ones. A thin caret marks the insertion edge inside separated bubbles.
- A combo expires as one unit: its lifetime starts at the first key and every character disappears together. Late keys in a combo vanish with it.
- `simulation_reset_on_update` defaults to `false`. It affects only the detached preview in the settings window. When `true`, a config change restarts the preview's keystroke stream from the beginning; when `false`, the stream keeps running and picks up the new styling.
- `separation` is a legacy alias for older configs: `none` leaves all toggles off, `time` enables `separate_by_time`, `count` enables `separate_by_max_keys`, `space` enables `separate_by_space`, and `enter` enables `separate_by_enter`. An explicit `separation_*` field takes precedence per toggle; the alias only fills toggles the config does not set. For example, `separation = "space"` plus `separate_by_time = true` enables both Space and time, while `separate_by_space = false` overrides the alias. The alias is never written back, so saving from the settings window migrates the config to the new fields.
- `motion` is `anchored` (default) or `free_float`. Free-float keys spawn at the anchored edge and drift at `free_float_velocity` points per second (280 by default) in `free_float_direction` (`up` by default, flipped to `down` for a top anchor). Keys may overlap; the newest paints on top.
- `anchor_source` is `screen` (default) or `cursor`. In `cursor` mode the overlay covers the screen and the key cluster follows the pointer using `cursor_anchor_corner` (`bottom_right` by default). If Hyprland IPC is unavailable the cluster falls back to the screen centre.
- `workspace_mode` controls where the overlay is visible: `all` (default) always shows it; `follow_current` shows it only on the workspace that was active when the client started; `specific` shows it only on `workspace_id`. The client polls `hyprctl activeworkspace -j` and shows or hides the overlay; it never sends Hyprland dispatch commands. `workspace_id` accepts negative ids for special workspaces.
- `colors` holds the bubble palette as `#rrggbbaa` strings. The defaults are OpenCode theme tokens. `colors.background` is parsed but not painted: the overlay root stays transparent so the desktop shows through and clicks pass through.

### Numeric values

Load sanitizes out-of-range numeric values per field; the file still loads. Omitted keys keep their defaults. Values inside the valid range below load unchanged even when outside settings-window ranges; `opacity` and `opacity_min` clamp to `0..1`, and other invalid finite values follow the table.

| Key(s) | Valid range | Invalid value outcome |
| --- | --- | --- |
| `opacity` | finite, clamped to `0..1` | non-finite → `1.0` |
| `opacity_min` | finite, clamped to `0..1` | non-finite → `0.25` |
| `opacity_falloff` | finite `>= 0`, no upper bound | finite negative → `0`; non-finite → `1.0` |
| `font_size` | finite `> 0` | `<= 0` or non-finite → `20.0` |
| `font_weight` | finite `> 0` | `<= 0` or non-finite → `600.0` |
| `padding` | finite `>= 0` | finite negative → `0`; non-finite → `10.0` |
| `gap` | finite `>= 0` | finite negative → `0`; non-finite → `6.0` |
| `radius` | finite `>= 0` | finite negative → `0`; non-finite → `8.0` |
| `free_float_velocity` | finite `>= 0` | finite negative → `0`; non-finite → `280.0` |
| `spacing` | finite `>= 0`, or unset | negative or non-finite → unset (uses `gap`) |
| `width`, `height`, `min_bubble_width` | finite `> 0`, or unset | `<= 0` or non-finite → unset |
| `max_keys`, `key_lifetime_ms`, `chord_hold_ms`, `separation_gap_ms`, `separation_size`, `opacity_fade_ms`, `workspace_id` | no load-time range | unchanged; negative values for unsigned keys fail TOML parsing, as before |

## Chords

`combine_chords` is `false` by default, which keeps one bubble per key press. With `true`, overlapping key presses share one bubble joined with `+` in press order: hold Shift, then S, and the bubble shows `Shift+S`. It appears on the first press and grows on each later press; releases emit nothing and the whole chord expires together. Labels follow `descriptive_key_names`. With `translate_shifted_keys = true`, a held Shift is omitted from the label and each key shows the symbol it types (`Shift+4` shows `$`, `Shift+KeyA` shows `A`); without Shift the label is unchanged. With `lowercase_unshifted_letters = true`, a letter with no Shift held shows lowercase (`a`) and shows uppercase when Shift is held (`Shift+A`). Both options affect chord labels only. Chords are a merge toggle, not a separation boundary, so they work with any `separation_*` setting.

## Punctuation glyph names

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
| `Kp0` ... `Kp9` | `0` ... `9` | Kp0 ... Kp9 |
| `KpPlus` | `+` | KpPlus |
| `KpMinus` | `-` | KpMinus |
| `KpMultiply` | `*` | KpMultiply |
| `KpDivide` | `/` | KpDivide |
| `KpDecimal` | `.` | KpDecimal |
| `KpComma` | `,` | KpComma |

Some rdev quirks are visible in the labels. Right Alt can arrive as `Unknown(100)` and shows `AltGr`. The wire name `AltGr` is evdev 126 (Right Meta/Super) and shows `Super`. `Alt_L` and `Alt_R` still show `Alt`.

Each rdev code also accepts its evdev alias (`KEY_DOT`, `KEY_KP7`, and so on). The wire carries only the key code, not held modifier state, so shifted symbols such as `!` cannot be derived; the map is static for that reason.
