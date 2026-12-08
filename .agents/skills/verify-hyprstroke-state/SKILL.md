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

Every property was run against a seeded break of the code it guards, then the
file was restored from a backup and the harness re-ran green. Restored hashes
matched the backups.

| Property | Seeded break | Result |
| --- | --- | --- |
| P1 | `next_id` never advances | `state_invariants_hold_for_arbitrary_event_sequences` FAILED |
| P2 | every fed label cleared | `state_invariants_hold_for_arbitrary_event_sequences` FAILED |
| P3 | release no longer removes the held entry | `releases_leave_no_stale_held_keys` FAILED |
| P4 | held-key dedupe removed | `repeat_press_of_a_held_modifier_adds_no_bubble` FAILED |
| P5 | held labels joined without `+` | `chord_label_is_the_join_of_held_keys_in_press_order` FAILED |
| C1 | decode drops the payload's last byte | `codec_roundtrips_arbitrary_events` FAILED |
| C2 | decode indexes byte 5 before checking the length | `codec_survives_arbitrary_bytes` FAILED |

The first round exposed two weak assertions, not a code bug: the P4 check
counted bubbles only (a duplicated held entry mutates the same bubble's label),
and the C2 byte generator almost never produced a 4-byte frame. Both were
strengthened (P4 compares ids and labels; C2 tries every short prefix and an
over-claiming length prefix) and both then caught their break.

Run date: 2026-12-08.

## Coverage record

- Covered code: `src/state.rs` (`State::feed`, `State::apply_event`,
  `State::held_label`) and `src/proto.rs` (`encode`, `decode`, `read_frame`).
- Harness: `tests/formal_state.rs`.
- Sync commit: `9504599`.
- File hashes at last sync (sha256):
  - `src/state.rs` `dba76b3bded9806953c13e6932899894d256c181300e713c9e42f1bad6c48d1a`
  - `src/proto.rs` `31b84055c32ca7a7ed79381ae0a6f340d413abc8b505bd0574113dba3be02b5b`
- Last confirmed: 2026-12-08.

Move the sync commit and hashes forward only after you confirm the properties
still describe the code at the new state.

## What is not covered

- Expiry (`State::expire`) and its interaction with `held` / `chord_anchor`.
- Rendering, layout and geometry (`tests/ui.rs` covers those).
- The daemon's socket auth and peer-uid check (needs root; manual).
- Config parsing and serialization.
- Exhaustive proof: proptest samples configs and event sequences (256 cases
  per property by default), it does not enumerate them.

## Keeping it in step

When `src/state.rs` or `src/proto.rs` changes: re-run the one command above,
re-check the falsifiability evidence if a property changed, and move the sync
commit and hashes forward only after the properties still describe the code.
