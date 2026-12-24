#!/usr/bin/env bash
# Saves the named files of a git tree, as they differ from HEAD, in one patch that `git apply` takes,
# whatever diff settings the user's git has. Changed, deleted and new files are named alike.
# Exit 0 once the patch is proved to come off the tree again, 1 on any failure, 2 on an unknown option.
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: save-patch.sh <patch> <file>...

Run it from inside the git tree. It writes to <patch> how each named file differs from HEAD: files
git tracks, a deleted one included, and files it does not track. A name is taken as it stands, so
brackets and stars need no escape. The paths in the patch start at the top of the tree.

It stages nothing. It fails, and leaves <patch> as it was, when no file is named, when neither HEAD
nor the tree has a named file, when a name is a folder, when nothing differs from HEAD, and when the
patch cannot be taken back.
EOF
}

die() {
  printf 'save-patch.sh: %s\n' "$1" >&2
  exit "${2:-1}"
}

case "${1:-}" in
  -h | --help) usage; exit 0 ;;
  -*) usage >&2; die "unknown option '$1'" 2 ;;
  '') usage >&2; die "no patch and no file named" ;;
esac
[ "$#" -ge 2 ] || die "no file named to save in '$1'"

top=$(git rev-parse --show-toplevel) || die "not inside a git tree"
git rev-parse --verify --quiet 'HEAD^{commit}' >/dev/null || die "the tree has no commit to compare with"

[ ! -d "$1" ] || die "the patch '$1' is a folder"
dir=$(cd "$(dirname "$1")" 2>/dev/null && pwd) || die "no folder to write '$1' in"
patch="$dir/$(basename "$1")"
shift

scratch=$(mktemp -d)
# Written beside the patch, so that the finished one takes its place in one move.
draft="$patch.draft.$$"
trap 'rm -rf "$scratch" "$draft"' EXIT

# An index of its own, holding HEAD: new files are noted there, and the user's index is never touched.
export GIT_INDEX_FILE="$scratch/index"
export GIT_LITERAL_PATHSPECS=1
# This one overrides even the context asked for on the command line.
unset GIT_DIFF_OPTS
git read-tree HEAD || die "cannot read HEAD"

new=()
for file in "$@"; do
  [ -n "$file" ] || die "one of the files named has an empty name"
  known=$(git ls-files -- "$file") || die "'$file' is not a path in $top"
  if [ -d "$file" ] && [ ! -L "$file" ]; then
    die "'$file' is a folder: name its files"
  elif [ -n "$known" ]; then
    continue
  elif [ -e "$file" ] || [ -L "$file" ]; then
    new+=("$file")
  else
    die "neither HEAD nor the tree has '$file'"
  fi
done
if [ "${#new[@]}" -gt 0 ]; then
  # -N notes the names alone, and -f takes a file that git is told to ignore.
  git add -N -f -- "${new[@]}" || die "cannot take the new files: ${new[*]}"
fi

git diff --binary --no-ext-diff --no-textconv --no-color --no-renames --no-relative \
  --unified=3 --inter-hunk-context=0 --src-prefix=a/ --dst-prefix=b/ HEAD -- "$@" >"$draft" ||
  die "git could not write the patch"
[ -s "$draft" ] || die "nothing to save: no file named differs from HEAD"

# Below the top of the tree, git apply passes over every path outside the folder it runs in.
(cd "$top" && git apply --check -R --whitespace=nowarn --no-ignore-whitespace "$draft") ||
  die "the patch cannot be taken back from the tree, so it was not saved"
mv -f "$draft" "$patch" || die "cannot write '$patch'"
