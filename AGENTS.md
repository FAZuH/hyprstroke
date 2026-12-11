# Agent instructions

## Verify before claiming a change done

Run every check that applies and report the actual output. Never claim a
surface was verified when it was not driven.

- `./dev.sh verify` — fmt check, clippy with warnings denied, full test suite.
- Tear property tests: `cargo test --test tear_hunt --test formal_state`.
  Run them after any change to state, sizing, config parsing, or the wire
  codec, not only when they are the obvious target.
- Headless UI proof: load the `verify-hyprstroke` skill
  (`.agents/skills/verify-hyprstroke/SKILL.md`) and follow it. Drive the real
  binaries with `scripts/verify/preflight.sh` and
  `scripts/verify/tap-control.sh`; store evidence under
  `.scratch/verify-evidence/`. Isolate config with `XDG_CONFIG_HOME` and
  check `$HOME/.config/hyprstroke/config.toml` is unchanged before/after.
- Chord state machine and wire codec properties: load the
  `verify-hyprstroke-state` skill
  (`.agents/skills/verify-hyprstroke-state/SKILL.md`). Run
  `cargo test --test formal_state` after changes to `src/state.rs` or
  `src/proto.rs`; a pass is sampled coverage, never a proof claim.
