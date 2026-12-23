#!/usr/bin/env bash
# Tests the capture scripts over small fault pages and their clean siblings.
# Each page under faults/web/ names what the probe must report in it: an
# expected-geometry JSON list of {kind, locator}, and an expected-capture JSON object of
# capture.json keys, its lists empty when left out. Anything more or less is a failure.
# The test files under faults/qml/ do the same for the QML walker, each naming its lists itself.
# Needs a Chromium-family browser, node and Qt's qmltestrunner; UI_CAPTURE_SKIP_QML=1 leaves the
# QML part out. Exit 0 when everything matches, else 1.
set -uo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
RENDER="$SCRIPT_DIR/../scripts/render.sh"
JOBS=4

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0

fail() {
  printf 'self-test: %s\n' "$1" >&2
  failed=1
}

# Prints each difference between the page's expected list and the report's one state; exit 1 on any.
# Geometry entries match on kind and locator, whole. Capture entries match on the locator and the
# start of the detail, and a number or a flag only when the page names it.
compare() {
  node - "$1" "$2" "$3" <<'EOF'
const fs = require('fs');
const [kind, page, report] = process.argv.slice(2);
const named = new RegExp(`<script type="application/json" id="expected-${kind}">([\\s\\S]*?)</script>`)
  .exec(fs.readFileSync(page, 'utf8'));
const found = JSON.parse(fs.readFileSync(report, 'utf8')).page;
const problems = [];
function match(label, wanted, reported, text, same) {
  const extra = [...reported];
  for (const want of wanted.map(text)) {
    const at = extra.findIndex((have) => same(text(have), want));
    if (at < 0) problems.push(`not reported, ${label}: ${want}`);
    else extra.splice(at, 1);
  }
  for (const have of extra) problems.push(`not expected, ${label}: ${text(have)}${kind === 'geometry' ? ` (${have.detail})` : ''}`);
}
if (kind === 'geometry') {
  if (named) {
    match(kind, JSON.parse(named[1]), found, (entry) => `${entry.kind} ${entry.locator}`, (have, want) => have === want);
  } else {
    problems.push('the page names no expected-geometry list');
  }
} else {
  const expected = named ? JSON.parse(named[1]) : {};
  for (const key of ['size', 'content', 'must_fit']) {
    if (key in expected && JSON.stringify(expected[key]) !== JSON.stringify(found[key])) {
      problems.push(`${key} is ${JSON.stringify(found[key])}, not ${JSON.stringify(expected[key])}`);
    }
  }
  if (!/^web-\d+$/.test(found.probe)) problems.push(`probe is ${found.probe}`);
  const text = (entry) => (typeof entry === 'string' ? entry : `${entry.locator} ${entry.detail || ''}`);
  for (const key of ['errors', 'covered', 'alignment', 'truncated']) {
    match(key, expected[key] || [], found[key] || [], text, (have, want) => have.startsWith(want));
  }
}
for (const problem of problems) console.log(`  ${problem}`);
process.exit(problems.length ? 1 : 0);
EOF
}

test_web() {
  local page name kind running=0 count=0 differences
  # The renderer writes its working copies beside the page, so it is given a copy of the folder.
  cp -R "$SCRIPT_DIR/faults/web" "$tmp/web" || { fail "no fault pages to test"; return; }
  for page in "$tmp"/web/*.html; do
    name=$(basename "$page" .html)
    bash "$RENDER" --size 800x600 "$page" "$tmp/out/$name" page >"$tmp/$name.log" 2>&1 &
    running=$((running + 1))
    if [ "$running" -ge "$JOBS" ]; then wait; running=0; fi
  done
  wait
  for page in "$tmp"/web/*.html; do
    name=$(basename "$page" .html)
    count=$((count + 1))
    if [ ! -f "$tmp/out/$name/geometry.json" ] || [ ! -f "$tmp/out/$name/capture.json" ]; then
      fail "web/$name.html did not render: $(cat "$tmp/$name.log" 2>&1)"
      continue
    fi
    for kind in geometry capture; do
      if ! differences=$(compare "$kind" "$page" "$tmp/out/$name/$kind.json" 2>&1); then
        fail "web/$name.html differs in $kind.json from what it names:"
        printf '%s\n' "$differences" >&2
      fi
    done
  done
  printf 'self-test: %s web pages compared\n' "$count"
}

# Two states rendered into one directory keep each other's keys, and the working copies are gone.
test_two_states() {
  local dir="$tmp/two" left
  mkdir -p "$dir"
  cp "$SCRIPT_DIR/faults/web/taller-than-window.html" "$SCRIPT_DIR/faults/web/logged-errors.html" "$dir"
  bash "$RENDER" --size 640x480 --must-fit "$dir/taller-than-window.html" "$dir/out" tall >"$tmp/two.log" 2>&1 &&
    bash "$RENDER" --size 320x200 "$dir/logged-errors.html" "$dir/out" logged >>"$tmp/two.log" 2>&1 ||
    { fail "two states in one directory did not render: $(cat "$tmp/two.log")"; return; }
  node -e '
    const fs = require("fs");
    const read = (name) => JSON.parse(fs.readFileSync(`${process.argv[1]}/${name}`, "utf8"));
    const { tall, logged } = read("capture.json");
    const ok = tall.must_fit === true && `${tall.size}` === "640,480" && `${tall.content}` === "640,932" &&
      logged.must_fit === false && `${logged.size}` === "320,200" && logged.errors.length === 4 && !tall.errors &&
      Object.keys(read("geometry.json")).join() === "tall,logged";
    process.exit(ok ? 0 : 1);
  ' "$dir/out" || fail "two states in one directory are not both in capture.json: $(cat "$dir/out/capture.json")"
  left=$(cd "$dir" && find . -maxdepth 1 -type f -name '.*')
  [ -z "$left" ] || fail "a capture left files behind: $left"
}

# expect_drive <what it shows> <exit code> <output> <script>
expect_drive() {
  local out code=0
  printf '%s\n' "$4" >"$tmp/drive/script.js"
  out=$(bash "$RENDER" --drive "$tmp/drive/script.js" "$tmp/drive/page.html" 2>"$tmp/drive.log") || code=$?
  [ "$code" -eq "$2" ] && [ "$out" = "$3" ] && return
  fail "$1: exit $code printing '$out', not exit $2 printing '$3'"
  cat "$tmp/drive.log" >&2
}

# drive_stored_page <name> <page> <script> <output>
drive_stored_page() {
  local out
  # The renderer writes its working copies beside the page.
  mkdir -p "$tmp/$1"
  cp "$2" "$tmp/$1/" || { fail "no $1 page to drive"; return; }
  out=$(bash "$RENDER" --drive "$3" "$tmp/$1/${2##*/}" 2>"$tmp/$1.log")
  [ "$out" = "$4" ] && return
  fail "the $1 page does not answer as it should: '$out'"
  cat "$tmp/$1.log" >&2
}

test_drive() {
  mkdir -p "$tmp/drive"
  cat >"$tmp/drive/page.html" <<'EOF'
<!doctype html>
<html><head><meta charset="utf-8"></head><body><p id="picked">none</p><script>
document.addEventListener('keydown', function (event) {
  document.getElementById('picked').textContent = 'picked ' + event.key;
});
</script></body></html>
EOF
  expect_drive "a driven page answers a key" 0 'picked 2' \
    "document.dispatchEvent(new KeyboardEvent('keydown', { key: '2' }));
document.documentElement.setAttribute('data-drive', document.getElementById('picked').textContent);"
  expect_drive "a value of several lines and marks arrives whole" 0 $'a = "1 < 2 & 3"\n</script> caf\xc3\xa9' \
    "document.documentElement.setAttribute('data-drive', 'a = \"1 < 2 & 3\"\\n</script> caf\\u00e9');"
  expect_drive "a value left by a timer is read" 0 'later' \
    "setTimeout(function () { document.documentElement.setAttribute('data-drive', 'later'); }, 200);"
  expect_drive "a script that leaves nothing fails" 1 '' 'void 0;'
  expect_drive "a script that throws fails" 1 '' \
    "document.documentElement.setAttribute('data-drive', 'early'); throw new Error('broken');"
  local left
  left=$(cd "$tmp/drive" && find . -type f ! -name page.html ! -name script.js)
  [ -z "$left" ] || fail "--drive left files behind: $left"
}

# The page `tomlctl plan page` writes, stored as an example: a click opens a picture at its full size,
# a second closes it, and the text has a colour of its own in the light and the dark setting.
test_plan_page() {
  drive_stored_page plan-page "$SCRIPT_DIR/drive/plan-page.html" "$SCRIPT_DIR/drive/plan-page.js" \
    $'full size\nclosed\ntwo colours\nlight dark'
}

# The page a design session shows its choices on, driven over the two example pairs it ships with.
test_specimens() {
  local want
  want=$'whole, side by side at one size\nwhole, side by side at one size\n'
  want+='Specimens | next tide: 2 (next tide marked by size), note "the size does it, not the colour" | row height: neither'
  drive_stored_page specimens "$SCRIPT_DIR/../../design-language/assets/specimens.html" \
    "$SCRIPT_DIR/drive/specimens.js" "$want"
}

test_qml() {
  local runner dir="$SCRIPT_DIR/faults/qml" files
  if [ "${UI_CAPTURE_SKIP_QML:-}" = 1 ]; then
    echo "self-test: the QML part was not run, as UI_CAPTURE_SKIP_QML=1 asks"
    return
  fi
  runner=$(PATH="$PATH:/usr/lib/qt6/bin" command -v qmltestrunner) || {
    fail "the QML part was not run: no qmltestrunner on PATH or under /usr/lib/qt6/bin (UI_CAPTURE_SKIP_QML=1 leaves it out)"
    return
  }
  files=$(find "$dir" -name 'tst_*.qml' | wc -l)
  # The runner passes when it finds no test at all.
  [ "$files" -gt 0 ] || { fail "no QML tests to run"; return; }
  # A gtk3 platform theme makes the runner exit on a machine with no display.
  if QT_QPA_PLATFORM=offscreen QT_QPA_PLATFORMTHEME='' "$runner" -input "$dir" >"$tmp/qml.log" 2>&1; then
    printf 'self-test: %s QML test files passed\n' "$((files))"
  else
    fail "the QML walker differs from what its tests name:"
    grep -v '^PASS' "$tmp/qml.log" >&2
  fi
}

test_qml
test_web
test_two_states
test_drive
test_plan_page
test_specimens
[ "$failed" -eq 0 ] || exit 1
echo "self-test: pass"
