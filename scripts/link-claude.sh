#!/bin/sh
# Links the harness into the Claude config dir ($CLAUDE_CONFIG_DIR, else ~/.claude) with
# symbolic links, every entry the repo tree holds: every command and agent
# (claude/commands/*.md, claude/agents/*.md), every skill directory (claude/skills/*), every
# Workflow script (claude/workflows/*.js) and every Claude Code theme (themes/claude/*.json).
#
# First it prunes: a dangling link in one of those config dirs whose target lay in this repo
# is removed, since its entry was renamed or deleted here. A link into any other place is left
# alone, dangling or not. Then it links: an entry already linked to its source is skipped; a
# link in an entry's place that resolves to an existing file outside this repo, such as a theme
# another repo deploys, is kept and reported, not refused; and a real file or directory, a
# dangling link, or a link to another place in this repo, in an entry's place is refused and
# left alone. --dry-run reports what would be pruned and made and writes nothing.
#
# Exit: 0 all linked or kept; 1 any refusal or failure; 64 an unknown argument.

set -u

dry_run=0
case "${1-}" in
    '') ;;
    -n|--dry-run) dry_run=1 ;;
    *) echo "usage: $0 [--dry-run]" >&2; exit 64 ;;
esac

repo=$(cd -P -- "$(dirname -- "$0")/.." && pwd) || exit 1
config=${CLAUDE_CONFIG_DIR:-$HOME/.claude}

# The physical path a path names, its directory components resolved; a directory is
# resolved whole. A file that is itself a link is not followed, so a chain of file links
# compares unequal and is refused.
resolve() {
    if [ -d "$1" ]; then
        (cd -P -- "$1" && pwd)
    else
        d=$(cd -P -- "$(dirname -- "$1")" && pwd) && printf '%s/%s\n' "$d" "$(basename -- "$1")"
    fi
}

# The physical form of a path that may not exist: its deepest existing ancestor is resolved
# and the missing tail appended as written.
resolve_missing() {
    head=$1 tail=
    while [ ! -d "$head" ]; do
        case $head in
            */*) ;;
            *) printf '%s\n' "$1"; return ;;
        esac
        tail=/$(basename -- "$head")$tail
        head=$(dirname -- "$head")
    done
    printf '%s%s\n' "$(cd -P -- "$head" && pwd)" "$tail"
}

# The absolute path a link's target names, a relative target taken against the link's dir.
link_target() {
    t=$(readlink -- "$1")
    case $t in
        /*) printf '%s\n' "$t" ;;
        *) printf '%s/%s\n' "$(dirname -- "$1")" "$t" ;;
    esac
}

# True when $1 is a dangling link whose target lies inside this repo.
dangling_into_repo() {
    [ -L "$1" ] && [ ! -e "$1" ] || return 1
    case $(resolve_missing "$(link_target "$1")") in
        "$repo"/*) return 0 ;;
    esac
    return 1
}

echo "config dir: $config"
[ "$dry_run" -eq 1 ] && echo "dry run: nothing is written"

made=0 skipped=0 kept=0 refused=0 pruned=0

# Each line: the config subdir, the repo dir its entries come from, and the glob they match.
kinds="commands claude/commands *.md
agents claude/agents *.md
skills claude/skills *
workflows claude/workflows *.js
themes themes/claude *.json"

# Prune pass. Only the config dirs this script links into are walked, one level deep.
for sub in commands agents skills workflows themes; do
    [ -d "$config/$sub" ] || continue
    for dest in "$config/$sub"/* "$config/$sub"/.[!.]*; do
        dangling_into_repo "$dest" || continue
        label=$sub/$(basename -- "$dest")
        target=$(readlink -- "$dest")
        if [ "$dry_run" -eq 1 ]; then
            echo "would prune  $label  dangling -> $target"
            pruned=$((pruned + 1))
        elif rm -- "$dest"; then
            echo "pruned   $label  dangling -> $target"
            pruned=$((pruned + 1))
        else
            echo "refused  $label  rm of the dangling link failed"
            refused=$((refused + 1))
        fi
    done
done

# Link pass.
printf '%s\n' "$kinds" | {
    while read -r sub dir glob; do
        for source in "$repo/$dir"/$glob; do
            # An unmatched glob comes back as itself.
            [ -e "$source" ] || continue
            # Skills are directories; every other kind is a file, so a directory such as
            # claude/workflows/tests is not an entry.
            if [ "$sub" = skills ]; then
                [ -d "$source" ] || continue
            else
                [ -f "$source" ] || continue
            fi
            label=$sub/$(basename -- "$source")
            dest=$config/$label

            # -L before -e, so a dangling link is reported rather than retried.
            if [ -L "$dest" ]; then
                if [ "$dry_run" -eq 1 ] && dangling_into_repo "$dest"; then
                    # The prune pass would have removed it.
                    echo "would    $label  -> $source"
                    made=$((made + 1))
                    continue
                fi
                target=$(readlink -- "$dest")
                abs=$(link_target "$dest")
                if [ -e "$abs" ] && [ "$(resolve "$abs")" = "$(resolve "$source")" ]; then
                    echo "skipped  $label  already linked -> $target"
                    skipped=$((skipped + 1))
                elif [ -e "$abs" ] && case $(resolve "$abs") in "$repo"/*) false ;; *) true ;; esac; then
                    # Deployed from another place on purpose; this script does not own it.
                    echo "kept     $label  linked outside this repo: $target"
                    kept=$((kept + 1))
                else
                    echo "refused  $label  link points elsewhere: $target"
                    refused=$((refused + 1))
                fi
                continue
            fi
            if [ -e "$dest" ]; then
                echo "refused  $label  a real file or directory is in its place"
                refused=$((refused + 1))
                continue
            fi

            if [ "$dry_run" -eq 1 ]; then
                echo "would    $label  -> $source"
                made=$((made + 1))
                continue
            fi

            # ln without -f fails rather than replace anything that appeared since the check.
            if mkdir -p -- "$(dirname -- "$dest")" && ln -s -- "$source" "$dest"; then
                echo "made     $label  -> $source"
                made=$((made + 1))
            else
                echo "refused  $label  ln -s failed"
                refused=$((refused + 1))
            fi
        done
    done

    [ "$dry_run" -eq 1 ] && verb='would make' || verb=made
    [ "$dry_run" -eq 1 ] && pverb='would prune' || pverb=pruned
    echo "$pverb $pruned, $verb $made, skipped $skipped, kept $kept, refused $refused"
    [ "$refused" -gt 0 ] && exit 1
    exit 0
}
