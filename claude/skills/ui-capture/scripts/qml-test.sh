#!/usr/bin/env bash
# Runs QML test files with Qt's qmltestrunner on a machine that may have no display.
# The output is the runner's own, and so is the exit code: 0 when every test passed, else the number
# that failed, which the runner stops at 127. This script's own failures lie above that, and above the
# codes a signal gives: 200 when there is no runner, 201 on bad usage.
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: qml-test.sh <file or folder>

Runs the QML test file, or every tst_*.qml under the folder, offscreen, with no platform theme and a
scale factor of 1. The runner is qmltestrunner on PATH, else under /usr/lib/qt6/bin. It passes a
folder that holds no test.
EOF
}

die() {
  printf 'qml-test.sh: %s\n' "$1" >&2
  exit "$2"
}

case "${1:-}" in
  -h | --help) usage; exit 0 ;;
  -*) usage >&2; die "unknown option '$1'" 201 ;;
esac
[ "$#" -eq 1 ] || { usage >&2; die "it takes one file or folder" 201; }
[ -e "$1" ] || die "no file or folder '$1'" 201

runner=$(PATH="$PATH:/usr/lib/qt6/bin" command -v qmltestrunner) ||
  die "no qmltestrunner on PATH or under /usr/lib/qt6/bin" 200

export QT_QPA_PLATFORM=offscreen
# A gtk3 platform theme makes the runner exit on a machine with no display.
export QT_QPA_PLATFORMTHEME=''
export QT_SCALE_FACTOR=1
exec "$runner" -input "$1"
