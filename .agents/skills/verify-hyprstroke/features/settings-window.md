# Settings window

The hex-themed settings UI: `hyprstroke settings`.

## Sub-features

- Four panes: General, Placement, Appearance, Behavior, each with a sidebar icon.
- Sidebar search finds settings across the configuration panes and jumps to one.
- Controls: switches, segmented controls, sliders, text field, dialogs (numeric,
  choice, separation, combine options, dedup options, falloff, colours, motion).
- Presets card: four built-ins (Balanced, Minimal, Presentation, Trail) plus saved
  presets; "Active"/"Built in"/"Custom" pills; save by name.
- Status card (read-only Daemon/Overlay dots) and Start/Stop/Restart overlay buttons
  (Stop and Restart need a second confirm press).
- Simulation preview; `simulation_reset_on_update` controls it.
- Every edit writes `~/.config/hyprstroke/config.toml` atomically; the overlay
  picks it up within ~250 ms.

## How to get to it (user POV)

Run `hyprstroke settings` (or `hyprstroke --settings`). It opens on General.

## Driving it with the harness

- Dump the element tree: `hyprstroke settings --tree <tree.json>` (headless; it
  exits after writing the tree).
- Drive a control: write a script JSON with taps at the tree's rects, then
  `hyprstroke settings --script <script.json> --snap <after.png>`.
- Reach a deep dialog: `HYPRSTROKE_PROTO=<proto-state> hyprstroke settings`
  (`rows`, `motion`, `separation`, `freefloat`, `fontsize`, `numeric-radius`,
  `numeric-gap`, `choice-combo`, `simulation`, `separate`, `combine-options`,
  `dedup-options`, `dropdowns`, `falloff`, `colours`). Render evidence only:
  it is an internal hook, not a user path.
- Assert a write: point `XDG_CONFIG_HOME` at a scratch dir, tap a control, read
  `$XDG_CONFIG_HOME/hyprstroke/config.toml`.
- `cargo test --lib settings::tests` also renders the panes headlessly in unit tests.

### Observable end state

The tree contains the control's label; after the scripted tap the config file holds
the new value and the follow-up snapshot shows the changed control.

## Gotchas

- Taps really edit config: always isolate `XDG_CONFIG_HOME`, never the user's real one.
- Integration tests link the lib without `cfg(test)`, so `save()` can write the
  REAL config. Hash-guard `~/.config/hyprstroke/config.toml` around every run.
- `cargo test` may create `~/.config/hyprstroke/presets/` because tests run without
  isolation; it does not write `config.toml`. Expect the directory, guard the file.
- A labelled row and its switch share the label; tap the smallest matching element,
  not the row centre, or the tap lands on dead space.
- Stop/Restart ask for a second press to confirm.
- Coordinates come from the tree dump; they shift when the layout changes, so grep
  the tree for the label instead of hardcoding.
- The window size is 980x760 (minimum 860x560); trees and snaps use that surface.
