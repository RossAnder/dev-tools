#!/usr/bin/env bash
# Draws the captures of the test pairs from their sources, or lists the pairs.
# Usage: draw.sh [--out <dir>] [<pair>...]
#        draw.sh --list [<pair>...]
# A pair is a folder here, such as 07 or breaks/2; without one, every pair is drawn. Each side goes to
# <dir>/<pair>/<side>/, and without --out beside its source. A side's source is screen.html, Screen.qml
# or screen.mjs, a script that prints the terminal grid. The state and its size come from brief.toml.
# UI_CAPTURE_SKIP_QML=1 leaves the QML sides out. Needs node, a Chromium-family browser and Qt's
# qmltestrunner. Exit 0 when every side asked for was drawn, else 1.
# --list draws nothing and prints a line for each pair: its folder, state and size, with tabs between.
# The planted breaks come last. It exits 1 when a pair's brief.toml names no state with a size.
set -uo pipefail

PAIRS=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
SCRIPTS=$(cd "$PAIRS/../../ui-capture/scripts" && pwd) || exit 1
JOBS=4

out=$PAIRS
list=0
wanted=()
while [ $# -gt 0 ]; do
  case "$1" in
    --out)
      [ $# -ge 2 ] || { echo "draw.sh: --out needs a value" >&2; exit 1; }
      mkdir -p "$2" && out=$(cd "$2" && pwd) || exit 1
      shift 2 ;;
    --list) list=1; shift ;;
    -*) echo "draw.sh: unknown argument: $1" >&2; exit 1 ;;
    *) wanted+=("${1%/}"); shift ;;
  esac
done
if [ "${#wanted[@]}" -eq 0 ]; then
  for brief in "$PAIRS"/[0-9]*/brief.toml "$PAIRS"/breaks/[0-9]*/brief.toml; do
    pair=${brief#"$PAIRS/"}
    wanted+=("${pair%/brief.toml}")
  done
fi

# read_pair <pair>: prints its folder, state and size, with tabs between.
read_pair() {
  local brief="$PAIRS/$1/brief.toml" state size
  state=$(sed -n 's/^states = .*{ name = "\([^"]*\)".*/\1/p' "$brief")
  size=$(sed -n 's/^states = .* size = "\([0-9]*x[0-9]*\)".*/\1/p' "$brief")
  [ -n "$state" ] && [ -n "$size" ] || { echo "$1/brief.toml names no state with a size" >&2; return 1; }
  printf '%s\t%s\t%s\n' "$1" "$state" "$size"
}

if [ "$list" -eq 1 ]; then
  failed=0
  for pair in "${wanted[@]}"; do
    read_pair "$pair" || failed=1
  done
  exit "$failed"
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

draw_web() {
  bash "$SCRIPTS/render.sh" --size "$4x$5" --must-fit "$1" "$2" "$3"
}

draw_grid() {
  node "$1" >"$2/$3.txt" || return 1
  printf '{\n  "%s": { "size": [%s, %s] }\n}\n' "$3" "$4" "$5" >"$2/capture.json"
}

# The test runner is the one Qt program that ends by itself; the walker's answer comes back in its log.
draw_qml() {
  local work
  work=$(mktemp -d "$tmp/qml.XXXXXX")
  cat >"$work/tst_draw.qml" <<EOF
import QtQuick
import QtTest
import "file://$SCRIPTS/geometry-walker.js" as Walker

Item {
    width: $4
    height: $5
    Loader { id: held; source: "file://$1" }
    TestCase {
        when: windowShown
        function test_draw() {
            compare(held.status, Loader.Ready);
            compare([held.item.width, held.item.height], [$4, $5]);
            wait(200);
            let saved = null;
            held.item.grabToImage(shot => { saved = shot.saveToFile("$2/$3.png"); });
            tryVerify(() => saved !== null);
            verify(saved);
            console.log("measured " + JSON.stringify(Walker.walk(held.item, { must_fit: true })));
        }
    }
}
EOF
  if ! bash "$SCRIPTS/qml-test.sh" "$work/tst_draw.qml" >"$work/log" 2>&1; then
    cat "$work/log" >&2
    return 1
  fi
  node - "$work/log" "$2" "$3" <<'EOF'
const fs = require('fs');
const [log, dir, state] = process.argv.slice(2);
const line = /measured (\{.*\})/.exec(fs.readFileSync(log, 'utf8'));
if (!line) throw new Error('the walker left no answer in the log');
const { geometry, report } = JSON.parse(line[1]);
for (const [file, value] of [['geometry.json', geometry], ['capture.json', report]]) {
  fs.writeFileSync(`${dir}/${file}`, JSON.stringify({ [state]: value }, null, 2) + '\n');
}
EOF
}

# draw_side <pair> <side>: exit 1 when it was not drawn.
draw_side() {
  local from="$PAIRS/$1/$2" to="$out/$1/$2" line state size
  line=$(read_pair "$1") || return 1
  IFS=$'\t' read -r _ state size <<<"$line"
  mkdir -p "$to" || return 1
  set -- "$to" "$state" "${size%x*}" "${size#*x}"
  if [ -f "$from/screen.html" ]; then
    draw_web "$from/screen.html" "$@"
  elif [ -f "$from/screen.mjs" ]; then
    draw_grid "$from/screen.mjs" "$@"
  elif [ ! -f "$from/Screen.qml" ]; then
    echo "no source to draw"
    return 1
  elif [ "${UI_CAPTURE_SKIP_QML:-}" != 1 ]; then
    draw_qml "$from/Screen.qml" "$@"
  fi
}

running=0
for pair in "${wanted[@]}"; do
  for side in one two; do
    log="$tmp/${pair//\//-}-$side"
    { draw_side "$pair" "$side" >"$log.log" 2>&1 || touch "$log.failed"; } &
    running=$((running + 1))
    if [ "$running" -ge "$JOBS" ]; then wait; running=0; fi
  done
done
wait

failed=0
for pair in "${wanted[@]}"; do
  for side in one two; do
    log="$tmp/${pair//\//-}-$side"
    [ -f "$log.failed" ] || continue
    failed=1
    echo "draw.sh: $pair/$side was not drawn: $(cat "$log.log")" >&2
  done
done
exit "$failed"
