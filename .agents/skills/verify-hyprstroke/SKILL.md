---
name: verify-hyprstroke
description: >-
  Drive the real hyprstroke binaries headless and prove overlay, chord, combo,
  settings and wire-protocol behavior. Use when changing hyprstroke and you need
  evidence beyond "it compiles": before calling a change done, when a UI or
  state-machine change needs a rendered proof, or when asked to verify the app.
---

# Verify hyprstroke

hyprstroke is a Rune keystroke overlay plus a root daemon. The overlay is
click-through and needs real key input, so the honest harness drives three
surfaces: the library state machine in-process, the real binaries headless
(`--snap`, `--tree`, `--script`), and the wire codec in-process. Never claim a
surface you did not drive.

Canonical app checkout: the repo root, `$(git rev-parse --show-toplevel)`
(override with `HYPRSTROKE_WT`). Evidence root: the repo's
`.scratch/verify-evidence/`.

## Launch

Build once per checkout; every drive below is a short-lived process.

```sh
APP_WT="${HYPRSTROKE_WT:-$(git rev-parse --show-toplevel)}"
cd "$APP_WT"
cargo build
test -x target/debug/hyprstroke && test -x target/debug/hyprstroked
```

Ready means both binaries exist and `target/debug/hyprstroke --help` exits 0
printing `usage: hyprstroke [settings]`. There is no server to keep alive:
`--snap`, `--tree` and `--script` render offscreen and exit.

## Doctor

Run this first whenever anything looks off; it is read-only.

```sh
cd "$APP_WT"
test -x target/debug/hyprstroke || echo "MISSING binary: run Launch"
target/debug/hyprstroke --help
command -v hyprctl >/dev/null && echo "hyprctl: yes" || echo "hyprctl: no (workspace/cursor features undrivable)"
ls ~/.config/hyprstroke/config.toml 2>/dev/null || echo "config: defaults (no user config)"
git -C "$APP_WT" rev-parse --short HEAD
rustc --version
```

Guard the user's real config: integration tests and scripted settings taps
can call `save()` and write `~/.config/hyprstroke/config.toml`. Record its hash
before and after every run, and fail the proof if it changes:

```sh
CONFIG="$HOME/.config/hyprstroke/config.toml"
before=$(sha256sum "$CONFIG" 2>/dev/null || echo none)
# ... drive ...
after=$(sha256sum "$CONFIG" 2>/dev/null || echo none)
[ "$before" = "$after" ] || echo "CONFIG CHANGED: a drive wrote the real config"
```

`hyprctl` and `HYPRLAND_INSTANCE_SIGNATURE` are optional: without them the
workspace and cursor-anchoring features cannot be driven, and the pass must say
so rather than fake it.

## Drive

Set up one evidence directory per run and keep every artifact there.

```sh
REPO="$(git rev-parse --show-toplevel)"
SKILL_DIR="$REPO/.agents/skills/verify-hyprstroke"
EVIDENCE="$REPO/.scratch/verify-evidence/$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "$EVIDENCE/isolated-config/hyprstroke"
cp "$APP_WT/config.example.toml" "$EVIDENCE/isolated-config/hyprstroke/config.toml"
export XDG_CONFIG_HOME="$EVIDENCE/isolated-config"
cd "$APP_WT"
```

`XDG_CONFIG_HOME` isolation is mandatory for any drive that can edit settings:
the settings UI writes `config.toml` on every control change.

1. Overlay surface (launch, sizing, render):

   ```sh
   target/debug/hyprstroke --snap "$EVIDENCE/overlay-empty.png"
   file "$EVIDENCE/overlay-empty.png"
   ```

   This proves the overlay launches, sizes and renders. It cannot show key
   bubbles: those need key events. Drive those in-process (step 3).

2. Settings surface (the real UI, driven like a user):

   ```sh
   "$SKILL_DIR/scripts/tap-control.sh" "$EVIDENCE/settings" \
       "Behavior" "Descriptive names"
   ```

   The helper dumps the tree, resolves each label to the smallest matching
   element (a switch inside a row, not the row), appends a tap, replays the
   script, snapshots the result and diffs the isolated config. Underneath it
   runs the same flags you can use by hand:

   ```sh
   target/debug/hyprstroke settings --tree "$EVIDENCE/settings/tree.json"
   target/debug/hyprstroke settings --script "$EVIDENCE/settings/script.json" \
       --tree "$EVIDENCE/settings/tree-final.json" \
       --snap "$EVIDENCE/settings/after.png"
   ```

   In that proof "Behavior" is the sidebar listitem and "Descriptive names" is
   its switch; after both taps `descriptive_key_names` flips to `true` in
   `$XDG_CONFIG_HOME/hyprstroke/config.toml`. Recompute coordinates from the
   tree every run; never hardcode them.

   Script events: `tap`/`click` (x, y), `key` (name), `type` (text), `physical`
   (chord string), `modifier` (name, down, mods), and `focus`/`menu`/`reopen`.
   Get coordinates from the tree, not from guesses: layout changes move them.

   To reach a deep dialog without a long tap chain, `HYPRSTROKE_PROTO` opens the
   settings at a proto state: `rows`, `motion`, `separation`, `freefloat`,
   `fontsize`, `numeric-radius`, `numeric-gap`, `choice-combo`, `simulation`,
   `separate`, `combine-options`, `dedup-options`, `dropdowns`, `falloff`,
   `colours`.

   ```sh
   HYPRSTROKE_PROTO=freefloat target/debug/hyprstroke settings \
       --snap "$EVIDENCE/settings-freefloat.png"
   ```

   This is an internal state hook, not a user path: use it for render evidence
   only, and drive real interactions with taps.

3. Library state machine and wire codec (key events the overlay cannot get headless):

   ```sh
   cargo test --test ui --test chords --test dedup --test state_ids
   cargo test --test formal_state
   ```

   `tests/ui.rs` renders the real `view` through a Rune `Runtime` with a seeded
   `State`; `tests/chords.rs` sends real press/release events into
   `State::apply_event`; `tests/formal_state.rs` checks invariants over generated
   sequences (see `verify-hyprstroke-state`).

## Evidence

Proof standards, each enforced by the commands above:

- Exercise the real user path: tap a real control in the real settings binary,
  or feed real `Event`s into the real `State`. No internal setters, no test-only
  endpoints.
- Capture the action and the resulting state: the script JSON, the after
  snapshot, and the config diff. A final screenshot alone does not show what
  was tapped.
- Verify side effects: the config file contents, the tree entry, the test
  assertion output.
- A snapshot is proof of render, not of interaction. Say which one you have.

Store per proof: the exact command line, its exit code, stdout/stderr, and the
PNG/tree/config artifacts. Suggested log:

```sh
run() { echo "+ $*"; "$@"; echo "exit=$?"; }
run target/debug/hyprstroke --snap "$EVIDENCE/overlay-empty.png" | tee "$EVIDENCE/commands.log"
```

## Cleanup

Every drive is short-lived; nothing should survive it. After a timeout or a
failed drive:

```sh
# kill only what this run started, by recorded PID - never by process name
[ -n "${PID:-}" ] && kill "$PID" 2>/dev/null || true
rm -rf "$EVIDENCE/isolated-config"   # scratch config; evidence PNGs/trees stay
```

Cleanup removes instances and scratch state, never the evidence directory.

## Helpers

`scripts/tap-control.sh` drives the real settings UI. It dumps the tree,
finds each labelled control (smallest matching element wins, so a switch
inside a row is tapped, not the row), appends a tap to a script, replays it,
snapshots the result and diffs the isolated config.

```sh
"$SKILL_DIR/scripts/tap-control.sh" <evidence-dir> "Behavior" "Descriptive names"
```

It requires a built `$APP_WT/target/debug/hyprstroke` (override with
`HYPRSTROKE_BIN`) and `jq`. It writes
`tree.json`, `script.json`, `tree-final.json`, `config-before.toml`,
`config-after.toml` and `after.png` under the evidence dir.

## Feature map

`features/` holds one file per user-facing feature: what it is, how a user
reaches it, how to drive it, what proves it, and its gotchas. Read the matching
file before verifying a feature, and cover every mapped feature before claiming
a full pass.
