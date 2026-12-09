---
name: verify-hyprstroke-state
description: >-
  Run and read the formal property checks for hyprstroke's chord state machine
  and wire codec (proptest). Use after changing src/state.rs or src/proto.rs,
  when a chord/held/release bug is suspected, or when asked to prove state
  invariants rather than spot-check cases.
---

# Verify the hyprstroke chord state machine and wire codec

## What is verified

Each property is a promise the code makes, with the harm a break causes.

| # | Property | Harm |
| --- | --- | --- |
| P1 | Every rendered bubble has a unique id. | A reused id makes one bubble's update land on another: a key appears to change or vanish. |
| P2 | Every rendered bubble has a non-empty label. | An empty bubble draws nothing and looks like a lost keystroke. |
| P3 | A key release never changes the visible bubbles, and releasing every code leaves no held key: the next press starts a clean chord. | A stale held key joins the next chord, so a fresh press shows old keys. |
| P4 | A repeated press of a held modifier leaves the bubbles unchanged (count, ids, labels). | Key auto-repeat floods the overlay with duplicates. |
| P5 | A growing chord's label is exactly the held keys joined with `+`, in press order. | The overlay lies about which keys are held. |
| C1 | Every event survives `encode` then `decode`. | A keystroke is dropped or mangled on the wire. |
| C2 | Arbitrary bytes never panic `decode` or `read_frame`. | A malformed frame kills the client. |

## Why this target

The chord/hold logic in `State::apply_event` is where a bug silently
mislabels keys or leaks held state, and the hand-written tests reach only the
orders someone thought of. The codec is the trust boundary with the root
daemon and must keep decoding old KeyPress-only frames. Properties cover
arbitrary orders and inputs in both places.

## Tool and why

`proptest` 1 (dev-dependency in `Cargo.toml`) runs on stable with the repo's
toolchain and exercises the real functions, not a hand model. The harness needs
no Kani, Prusti, Creusot or TLA+ toolchain, no nightly, and no GPU. This is
bounded random testing with shrinking, not a proof.

## How to run

```sh
cd "${HYPRSTROKE_WT:-$(git rev-parse --show-toplevel)}"
cargo test --test formal_state
```

First run compiles proptest; later runs finish in under a second.

## Reading a result

- Pass: proptest found no counterexample in its sampled cases. Say "passed",
  never "proved correct".
- Fail: proptest prints the seed and the shrunk minimal input, and writes
  `proptest-regressions/formal_state.txt`. Keep that file: it replays the
  failing case automatically. Do not delete it to make the suite green.
- Decide modeling error vs code bug. Translate the shrunk input into user
  actions (press X, release Y). If a user can produce that sequence, it is a
  bug: report it with the sequence, the harm, and the seed. If the property
  asserts something the design never promised, fix the property, and record
  the old wording, the new wording, and the evidence that the promise changed
  (README, spec, or the user's decision).

## Falsifiability evidence

A property is trusted only after a seeded break of the code it guards makes it
fail. When you change a property, re-seed a break, confirm the test fails, then
restore the code and confirm it passes again. Keep no hash or commit record:
`cargo test --test formal_state` is the record, and it cannot go stale.

## Covered code

- `src/state.rs` (`State::feed`, `State::apply_event`, `State::held_label`)
- `src/proto.rs` (`encode`, `decode`, `read_frame`)
- Harness: `tests/formal_state.rs`

Run `cargo test --test formal_state` after either file changes. A red result
names the property that no longer holds. If a property no longer describes the
code, fix it in the same change and say why in the commit.

## What is not covered

- Expiry (`State::expire`) and its interaction with `held` / `chord_anchor`.
- Rendering, layout and geometry (`tests/ui.rs` covers those).
- The daemon's socket auth and peer-uid check (needs root; manual).
- Config parsing and serialization.
- Exhaustive proof: proptest samples configs and event sequences (256 cases
  per property by default), it does not enumerate them.
