#!/usr/bin/env bash
# Build and report the environment a hyprstroke verification run can drive.
# usage: preflight.sh [app-worktree]
set -euo pipefail

APP_WT="${1:-${HYPRSTROKE_WT:-$(git rev-parse --show-toplevel)}}"
cd "$APP_WT"

cargo build
for bin in hyprstroke hyprstroked; do
    if [ ! -x "target/debug/$bin" ]; then
        echo "MISSING target/debug/$bin: cargo build did not produce it" >&2
        exit 1
    fi
done

help=$(target/debug/hyprstroke --help)
printf '%s\n' "$help" | head -1

if command -v hyprctl >/dev/null; then
    echo "hyprctl: yes"
else
    echo "hyprctl: no (workspace/cursor features undrivable)"
fi
if [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]; then
    echo "HYPRLAND_INSTANCE_SIGNATURE: set"
else
    echo "HYPRLAND_INSTANCE_SIGNATURE: unset (workspace/cursor features undrivable)"
fi
if [ -f "$HOME/.config/hyprstroke/config.toml" ]; then
    echo "config: user file present"
else
    echo "config: defaults (no user config)"
fi
echo "commit: $(git rev-parse --short HEAD)"
rustc --version
