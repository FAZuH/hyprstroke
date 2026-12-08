# hyprstroke feature map

One file per user-facing feature. Each file answers, from the user's point of view:
what the feature is, how to reach it, how to drive it with the verification harness,
and what observable end state proves it works.

| Feature | File | Primary surface |
| --- | --- | --- |
| Keystroke overlay | [overlay-keystrokes.md](overlay-keystrokes.md) | Rune overlay window |
| Chords | [chords.md](chords.md) | Rune overlay window |
| Combos and dedup | [combos-and-dedup.md](combos-and-dedup.md) | Rune overlay window |
| Settings window | [settings-window.md](settings-window.md) | Rune settings window |
| Wire protocol | [wire-protocol.md](wire-protocol.md) | root daemon + client |

Canonical app checkout: the repo root (override with `HYPRSTROKE_WT`).
`.scratch/` holds specs and verification evidence and is not committed.

When a feature file and the app disagree, the app wins: fix the map or report the
regression, never weaken the journey.
