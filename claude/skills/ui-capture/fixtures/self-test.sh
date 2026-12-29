#!/usr/bin/env bash
# Tests the capture scripts over small fault pages and their clean siblings.
# Each page under faults/web/ names what the probe must report in it: an
# expected-geometry JSON list of {kind, locator}, and an expected-capture JSON object of
# capture.json keys, its lists empty when left out. Anything more or less is a failure.
# The test files under faults/qml/ do the same for the QML walker, each naming its lists itself.
# The critic's test pairs are drawn again, and each side must measure clean but for the planted breaks.
# Needs git, a Chromium-family browser, node, tomlctl and Qt's qmltestrunner; UI_CAPTURE_SKIP_QML=1 leaves
# the QML parts out. Exit 0 when everything matches, else 1.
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
  local dir="$SCRIPT_DIR/faults/qml" files code=0
  if [ "${UI_CAPTURE_SKIP_QML:-}" = 1 ]; then
    echo "self-test: the QML part was not run, as UI_CAPTURE_SKIP_QML=1 asks"
    return
  fi
  files=$(find "$dir" -name 'tst_*.qml' | wc -l)
  # The runner passes when it finds no test at all.
  [ "$files" -gt 0 ] || { fail "no QML tests to run"; return; }
  bash "$SCRIPT_DIR/../scripts/qml-test.sh" "$dir" >"$tmp/qml.log" 2>&1 || code=$?
  if [ "$code" -eq 0 ]; then
    printf 'self-test: %s QML test files passed\n' "$((files))"
  elif [ "$code" -eq 200 ]; then
    fail "the QML part was not run: $(cat "$tmp/qml.log") (UI_CAPTURE_SKIP_QML=1 leaves it out)"
  else
    fail "the QML walker differs from what its tests name:"
    grep -v '^PASS' "$tmp/qml.log" >&2
  fi
}

# check_side <what it is> <dir> <kind>: the capture in <dir> holds nothing wrong, or with <kind> that alone.
check_side() {
  local report found
  report=$(tomlctl capture check --dir "$2" 2>"$tmp/check.log")
  found=$(printf '%s' "$report" | node -e '
    const report = JSON.parse(require("fs").readFileSync(0, "utf8"));
    const wrong = [...report.faults, ...report.breaks];
    const kinds = new Set(wrong.map((entry) => entry.kind));
    if (report.states !== 1) console.log(`it holds ${report.states} states, not 1`);
    if (process.argv[1] && !kinds.has(process.argv[1])) console.log(`no ${process.argv[1]} is reported`);
    for (const one of wrong) if (one.kind !== process.argv[1]) console.log(`${one.kind} ${one.locator}: ${one.detail}`);
    if (report.evidence.some((entry) => entry.kind === "not-read")) console.log("part of it was not measured");
  ' "$3" 2>&1) && [ -z "$found" ] && return
  fail "$1 does not measure as it should: $found$(cat "$tmp/check.log")"
}

# broken_side <pairs> <pair>: prints the side answers.toml plants a break in, or nothing for an unplanted pair.
broken_side() {
  awk -v pair="$2" '{ sub(/\r$/, "") }
    /^\[\[/ { planted = $1 == "[[break]]" }
    $1 == "pair" { at = planted && $3 == "\"" pair "\"" }
    at && $1 == "broken" { gsub(/"/, "", $3); print $3 }' "$1/answers.toml"
}

# The pairs a critic is tried on: each is drawn again from its source, and that capture and the stored
# one a critic is shown must both be clean, but for the side of a planted break that carries it.
test_pairs() {
  local pairs="$SCRIPT_DIR/../../ui-critique/pairs" list pair side broken kind count=0 breaks=0
  command -v tomlctl >/dev/null 2>&1 || { fail "the test pairs were not checked: no tomlctl on PATH"; return; }
  if ! bash "$pairs/draw.sh" --out "$tmp/pairs" >"$tmp/pairs.log" 2>&1; then
    fail "the test pairs were not all drawn: $(cat "$tmp/pairs.log")"
    return
  fi
  list=$(bash "$pairs/draw.sh" --list 2>&1) || { fail "the test pairs were not listed: $list"; return; }
  while IFS=$'\t' read -r pair _ <&3; do
    broken=$(broken_side "$pairs" "$pair") kind=''
    if [ -n "$broken" ]; then
      breaks=$((breaks + 1))
      case "$pair" in
        13) kind=overflow ;;
        14) kind=clipping ;;
        15) kind=covered ;;
      esac
      [ -n "$kind" ] || fail "$pair has a broken side in answers.toml, and no kind here"
    else
      count=$((count + 1))
    fi
    for side in one two; do
      check_side "the stored capture of $pair/$side" "$pairs/$pair/$side" "$([ "$side" = "$broken" ] && echo "$kind")"
      if [ "${UI_CAPTURE_SKIP_QML:-}" = 1 ] && [ -f "$pairs/$pair/$side/Screen.qml" ]; then continue; fi
      check_side "$pair/$side, drawn again," "$tmp/pairs/$pair/$side" "$([ "$side" = "$broken" ] && echo "$kind")"
    done
  done 3<<<"$list"
  [ "$count" -eq 12 ] && [ "$breaks" -eq 3 ] || fail "there are $count test pairs and $breaks planted breaks, not 12 and 3"
  printf 'self-test: %s test pairs and %s planted breaks drawn and measured\n' "$count" "$breaks"
}

# The page the user answers the pairs on: it asks each brief's job once over that pair's two stored
# captures, shows no label, and ends in one line.
test_answers() {
  local pairs="$SCRIPT_DIR/../../ui-critique/pairs" list brief pair job state shows kind side out want='' line
  list=$(bash "$pairs/draw.sh" --list 2>&1) || { fail "the test pairs were not listed: $list"; return; }
  while IFS=$'\t' read -r pair state _ <&3; do
    # The page does not ask about the planted breaks.
    [ -z "$(broken_side "$pairs" "$pair")" ] || continue
    brief="$pairs/$pair/brief.toml"
    job=$(sed -n 's/^job = "\(.*\)".*/\1/p' "$brief")
    shows=$(sed -n 's/^states = .* shows = "\([^"]*\)".*/\1/p' "$brief")
    kind=png
    [ -f "$pairs/$pair/one/$state.txt" ] && kind=txt
    for side in one two; do
      [ -s "$pairs/$pair/$side/$state.$kind" ] || fail "$pair/$side has no stored capture to answer on"
    done
    want+="$job | $shows | $pair/one/$state.$kind | $pair/two/$state.$kind"$'\n'
  done 3<<<"$list"
  line='Which does the job better | allotment: left, note "the map, not the list" | backups: right, left is dull'
  line+=' | water bill: no difference | batteries: left, right is dull, right uses a wrong part | seeds: right'
  line+=' | album: right | library: left | roaster: right, left is dull | coffee: no difference'
  line+=' | washing: left, right is dull, right uses a wrong part | records: right | trains: right'
  # The renderer writes its working copies beside the page, and the page loads the captures beside it.
  cp -R "$pairs" "$tmp/answers" || { fail "no answer page to drive"; return; }
  out=$(bash "$RENDER" --drive "$SCRIPT_DIR/drive/answers.js" "$tmp/answers/answers.html" 2>"$tmp/answers.log")
  if [ "$(printf '%s\n' "$out" | sed '$d' | LC_ALL=C sort)" != "$(printf '%s' "$want" | LC_ALL=C sort)" ]; then
    fail "the answer page does not ask each pair once, unlabelled, as its brief has it: '$out'"
    cat "$tmp/answers.log" >&2
  elif [ "$(printf '%s\n' "$out" | tail -n 1)" != "$line" ]; then
    fail "the answer page ends in another line: '$(printf '%s\n' "$out" | tail -n 1)'"
  fi
}

# A patch of changed, deleted, new and binary files comes off the tree and goes on again whole, under diff
# settings that spoil a plain `git diff`, and a file it was not given stays out although a name matches it.
test_save_patch() {
  local save="$SCRIPT_DIR/../scripts/save-patch.sh" repo="$tmp/patch/repo" patch="$tmp/patch/changes.patch" state
  mkdir -p "$repo/src/[id]" "$repo/src/i"
  if ! (
    set -e
    cd "$repo"
    git init -q
    git config user.name self-test
    git config user.email self-test@example.invalid
    git config commit.gpgsign false
    git config core.hooksPath /dev/null
    git config core.autocrlf false
    printf 'one\ntwo\nthree\n' | tee 'src/[id]/page.txt' src/i/page.txt >src/gone.txt
    printf '\000\001\002' >src/old.bin
    git add .
    git commit -q -m base
    git config diff.noprefix true
    git config color.diff always
    git config diff.external 'echo external'
    printf 'one\n2\nthree\n' | tee 'src/[id]/page.txt' >src/i/page.txt
    rm src/gone.txt
    printf '\000\003\002' >src/old.bin
    printf '\000\004' >src/new.bin
    printf 'new\n' >'src/[id]/new.txt'
  ) >"$tmp/patch.log" 2>&1; then
    fail "no scratch repository to save a patch in: $(cat "$tmp/patch.log")"
    return
  fi
  cp -R "$repo" "$tmp/patch/built"
  state=$(git -C "$repo" status --porcelain)

  # From a folder below the top, where git apply would pass over the paths outside it.
  if ! (cd "$repo/src" && bash "$save" "$patch" '[id]/page.txt' gone.txt old.bin new.bin '[id]/new.txt') >"$tmp/patch.log" 2>&1; then
    fail "the patch was not saved: $(cat "$tmp/patch.log")"
    return
  fi
  [ "$(git -C "$repo" status --porcelain)" = "$state" ] || fail "saving a patch changed what git holds of the tree"
  git -C "$repo" apply -R "$patch" >"$tmp/patch.log" 2>&1 || fail "the patch does not come off: $(cat "$tmp/patch.log")"
  [ "$(git -C "$repo" status --porcelain -uall)" = ' M src/i/page.txt' ] ||
    fail "with the patch taken back the tree is not as HEAD has it: $(git -C "$repo" status --porcelain -uall)"
  git -C "$repo" apply "$patch" >"$tmp/patch.log" 2>&1 || fail "the patch does not go on again: $(cat "$tmp/patch.log")"
  diff -r -x .git "$tmp/patch/built" "$repo" >"$tmp/patch.log" 2>&1 ||
    fail "the patch applied again gives another tree: $(cat "$tmp/patch.log")"

  refuse_patch "no file named" "$repo"
  refuse_patch "neither HEAD nor the tree has 'src/none.txt'" "$repo" 'src/[id]/page.txt' src/none.txt
}

# refuse_patch <what it says> <repository> [<file>...]: the call exits 1, says so and leaves nothing behind.
refuse_patch() {
  local says="$1" repo="$2" out code=0 left
  shift 2
  mkdir -p "$tmp/refused"
  out=$(cd "$repo" && bash "$SCRIPT_DIR/../scripts/save-patch.sh" "$tmp/refused/changes.patch" "$@" 2>&1) || code=$?
  left=$(ls -A "$tmp/refused")
  [ "$code" -eq 1 ] && [[ "$out" == *"$says"* ]] && [ -z "$left" ] && return
  fail "a patch to refuse, as $says: exit $code saying '$out', leaving '$left'"
}

test_save_patch
test_qml
test_web
test_two_states
test_drive
test_plan_page
test_specimens
test_pairs
test_answers
[ "$failed" -eq 0 ] || exit 1
echo "self-test: pass"
