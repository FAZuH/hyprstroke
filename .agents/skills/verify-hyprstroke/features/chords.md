# Chords

Overlapping key presses merge into one `+`-joined bubble.

## Sub-features

- `combine_chords` (default false): merge overlapping presses in press order.
- `combine_require_modifier`: merge only when the first held key is a modifier.
- `chord_hold_ms` (default 150): a held key joins the chord only after the threshold.
- `translate_shifted_keys`: held Shift is omitted and keys show the typed symbol.
- `lowercase_unshifted_letters`: letters show lowercase unless Shift is held.
- Releases emit nothing; the chord expires as one bubble.
- Auto-repeat of a held key is deduped (no second bubble).
- A completed chord (all keys released) starts a fresh bubble on the next press.

## How to get to it (user POV)

Set `combine_chords = true` in `~/.config/hyprstroke/config.toml`, run the overlay,
hold Shift and press S: one bubble reads `Shift+S` and grows with each joined key.

## Driving it with the harness

- `cargo test --test chords` sends real `Event::KeyPress`/`KeyRelease` sequences into
  `State::apply_event` and asserts labels, bubble counts and expiry.
- `cargo test --test formal_state` checks chord invariants over generated event
  sequences and configs (see `verify-hyprstroke-state`).
- For render-level proof, seed `State` with press/release events and render `view`
  through `Runtime` (see `tests/ui.rs` for the pattern).

### Observable end state

After press Shift, press S: exactly one bubble labelled `Shift+S`. After releasing
both: still one bubble until it expires, then none.

## Gotchas

- Chord releases only flow when the daemon is the new one; an old daemon sends
  presses only, so chords never complete or reset.
- Time drives `chord_hold_ms` and expiry: tests call `set_elapsed` for determinism.
- `combine_chords` is a merge toggle, not a separation boundary.
