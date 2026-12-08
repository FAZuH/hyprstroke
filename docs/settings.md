# Settings window

Run `hyprstroke settings` to open a hex-themed settings window. It opens on the General pane and also offers Placement, Appearance and Behavior, with switches, segmented controls, sliders, a text field and hairline separators. The sidebar search box finds settings across the three configuration panes; selecting a result jumps to its pane. Each pane has an icon in the sidebar, and switching panes is instant. Controls sit in a bordered panel, grouped into labelled sections whose rows carry a section icon.

- Placement holds the anchor source, cursor corner, surface size and workspace visibility.
- Appearance holds text alignment, opacity and minimum bubble width.
- Behavior holds the descriptive-name switch, maximum bubbles, the four combo triggers, and separate Combos and Motion sections for combo styling and free-float controls.
- The General pane has a Simulation section with a switch to reset the detached preview when the config changes.

Each edit writes `~/.config/hyprstroke/config.toml` atomically; the running overlay notices the file change and applies the new placement and styling within about 250 ms. Colours can also be edited directly in the TOML file, as described in [Configuration](configuration.md).

## Status card

The General pane's Status card shows read-only status dots for the root `hyprstroked` daemon and the overlay process, labelled Daemon and Overlay. A green dot means active. The larger outlined Start, Stop and Restart buttons control the overlay process only. Stop and Restart ask for a second press to confirm.

## Presets

The Presets card lists four built-in configurations (Balanced, Minimal, Presentation, Trail) and any presets you have saved. Each numbered row shows the preset name and a short description; a "Built in" pill marks the four shipped presets and a "Custom" pill marks yours. Click a row to apply it. An "Active" pill marks the preset currently applied.

To save your current settings, type a name in the field at the bottom and press Save; the new preset is written under `~/.config/hyprstroke/presets/` and added to the list. Presets are written only when you press Save or click a row.

Settings runs in its own process, so restarting the overlay does not close the window. The root daemon, its socket and group membership are never changed from the UI.
