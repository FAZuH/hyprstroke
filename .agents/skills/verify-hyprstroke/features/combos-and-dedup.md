# Combos and dedup

Grouping consecutive keys into one bubble, and collapsing identical repeats.

## Sub-features

- Four separation triggers: `separate_by_max_keys` (`separation_size`),
  `separate_by_space`, `separate_by_time` (`separation_gap_ms`), `separate_by_enter`.
- `separator` joins members; `combo_order` is `right` or `left`.
- Space-closed combos show `␣`, Enter-closed show `↵`; a caret marks the insertion edge.
- Legacy `separation` alias (`none`/`time`/`count`/`space`/`enter`) migrates on save.
- `deduplicate_repeated_bubbles` collapses consecutive identical keys/chords to `xN`.
- `dedupe_between_bubbles`, `dedupe_letters` tune what dedup matches.
- A combo expires as one unit from its first key.

## How to get to it (user POV)

Enable any `separate_by_*` toggle (or the legacy alias) in the config or settings
window, type several keys: one bubble holds them until a trigger fires.

## Driving it with the harness

- `cargo test --test dedup` for repeat collapsing.
- `cargo test --test state_ids` for combo ids, expiry and separation boundaries.
- `cargo test --test ui` for rendered separator markers and caret geometry.

### Observable end state

`a b` with `separate_by_space` renders one bubble `ab␣`; with no triggers, `ab`.
With dedup on, `A A A` renders one bubble `A x3`.

## Gotchas

- Space stays inside the combo it closes, as its trailing marker.
- Dedup only collapses consecutive repeats; `A S A` is three bubbles.
- A repeat does not restart the bubble lifetime; it expires from the first press.
