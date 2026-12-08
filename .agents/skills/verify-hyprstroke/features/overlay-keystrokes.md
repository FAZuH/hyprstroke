# Keystroke overlay

The always-on-top, click-through Rune overlay that shows one bubble per key press.

## Sub-features

- One bubble per press, capped by `max_keys` (oldest whole combo drops first).
- Bubbles expire after `key_lifetime_ms`; a combo expires as one unit from its first key.
- Six anchors (`top_left` ... `bottom_right`), derived or explicit surface size.
- `key_orientation`: horizontal row or vertical stack.
- `opacity_mode`: `static`, `by_length`, `by_time`, `both`.
- `motion`: `anchored` or `free_float` (drift at `free_float_velocity`).
- `anchor_source`: `screen` or `cursor` (cluster follows the pointer).
- `workspace_mode`: `all`, `follow_current`, `specific`.
- Config hot reload: the running overlay applies a changed `config.toml` within ~250 ms.

## How to get to it (user POV)

The overlay starts with `hyprstroke` (normally from Hyprland autostart) and shows
bubbles when keys are pressed anywhere. It is click-through, so it never takes focus.

## Driving it with the harness

- Headless render of the real view: `cargo test --test ui` (seeds `State`, renders
  through Rune `Runtime`, asserts element geometry and labels).
- Real binary, single frame: `hyprstroke --snap <out.png>` renders the overlay
  surface and exits. An empty `State` at startup means the frame shows the empty
  overlay; this proves launch, sizing and render, not key display.
- Key display is driven in-process: build a `State`, call `feed`/`apply_event`,
  render `view` with `Runtime::new(state, view, surface, Env::new(true, 2.0))`.

### Observable end state

A rendered bubble with the pressed key's label exists at the expected rect, and
disappears after `key_lifetime_ms`. With `max_keys = N`, at most N bubbles render.

## Gotchas

- Real key input needs the root daemon (`hyprstroked`); a bare client shows nothing.
- Workspace and cursor features need `HYPRLAND_INSTANCE_SIGNATURE` in the env; this
  shell does not set it even when Hyprland is running.
- `--snap` is Rune tooling: it renders one frame offscreen and exits, so it never
  exercises the live event loop.
- `colors.background` is parsed but not painted; the root stays transparent.
