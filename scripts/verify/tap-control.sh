#!/usr/bin/env bash
# Tap one or more labelled controls in a headless settings run, in order.
# usage: tap-control.sh <evidence-dir> <label> [label...]
# The label is matched against the element tree; when several elements share it,
# the smallest one wins (the switch inside a row, not the row itself).
# Writes tree.json, script.json, tree-final.json, config-before/after.toml and after.png.
# Requires: a built $APP_WT/target/debug/hyprstroke and jq.
set -euo pipefail
APP_WT="${HYPRSTROKE_WT:-$(git rev-parse --show-toplevel)}"
BIN="${HYPRSTROKE_BIN:-$APP_WT/target/debug/hyprstroke}"
EVIDENCE=${1:?usage: $0 <evidence-dir> <label> [label...]}
shift
[ $# -gt 0 ] || { echo "usage: $0 <evidence-dir> <label> [label...]" >&2; exit 2; }
[ -x "$BIN" ] || { echo "missing $BIN: build the app first" >&2; exit 2; }

mkdir -p "$EVIDENCE"
export XDG_CONFIG_HOME="$EVIDENCE/isolated-config"
mkdir -p "$XDG_CONFIG_HOME/hyprstroke"
[ -f "$XDG_CONFIG_HOME/hyprstroke/config.toml" ] ||
  cp "$APP_WT/config.example.toml" "$XDG_CONFIG_HOME/hyprstroke/config.toml"
CONFIG="$XDG_CONFIG_HOME/hyprstroke/config.toml"
cp "$CONFIG" "$EVIDENCE/config-before.toml"

# The settings binary edits whatever config dir it resolves. The drive above is
# isolated, but a bug (or a test linked without cfg(test)) can still write the
# real config, so fail the run if its hash moved.
REAL_CONFIG="${HOME}/.config/hyprstroke/config.toml"
config_hash() { if [ -f "$1" ]; then sha256sum "$1" | cut -d' ' -f1; else echo none; fi; }
real_before=$(config_hash "$REAL_CONFIG")
check_real_config() {
  if [ "$(config_hash "$REAL_CONFIG")" != "$real_before" ]; then
    echo "CONFIG CHANGED: a drive wrote the real $REAL_CONFIG" >&2
    return 1
  fi
}
trap 'check_real_config || exit 1' EXIT

script="$EVIDENCE/script.json"
echo '[]' >"$script"
t=0.2
for label in "$@"; do
  "$BIN" settings --script "$script" --tree "$EVIDENCE/tree.json"
  coords=$(jq -r --arg l "$label" '
    [.. | objects | select(.label? == $l and .rect? != null)]
    | sort_by(.rect[2] * .rect[3]) | first
    | if . == null then empty
      else .rect as [$x, $y, $w, $h] | "\($x + $w / 2) \($y + $h / 2)" end' \
    "$EVIDENCE/tree.json")
  if [ -z "$coords" ]; then
    echo "label not found in tree: $label" >&2
    exit 1
  fi
  read -r x y <<<"$coords"
  jq --argjson x "$x" --argjson y "$y" --argjson t "$t" \
    '. + [{"t": $t, "type": "tap", "x": $x, "y": $y}]' \
    "$script" >"$script.tmp"
  mv "$script.tmp" "$script"
  t=$(awk -v t="$t" 'BEGIN { printf "%.1f", t + 0.2 }')
done
"$BIN" settings --script "$script" --tree "$EVIDENCE/tree-final.json" \
  --snap "$EVIDENCE/after.png"
cp "$CONFIG" "$EVIDENCE/config-after.toml"
echo "script: $script"
echo "snap:   $EVIDENCE/after.png"
if cmp -s "$EVIDENCE/config-before.toml" "$EVIDENCE/config-after.toml"; then
  echo "config: unchanged"
else
  echo "config: changed"
  diff -u "$EVIDENCE/config-before.toml" "$EVIDENCE/config-after.toml" || true
fi
