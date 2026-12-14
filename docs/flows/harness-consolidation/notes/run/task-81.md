Status: done — scripts/link-claude.sh links the harness from the repo tree and prunes dangling repo links; old link scripts deleted; theme moved; .gitignore names /.implement-runs/

```toml run-note
files_touched = ["scripts/link-claude.sh", "scripts/link-v2-review.sh", "scripts/link-v2-review.ps1", "claude/themes/kanso-zen.json", "themes/claude/kanso-zen.json", ".gitignore"]

[[deviations]]
what = "Entries are filtered by kind: commands and agents take *.md files, skills take directories, workflows take *.js files, themes take *.json files"
why = "claude/workflows/tests/ holds the Workflow test harness, which is not a harness entry and should not land in the config dir's workflows/. Alternatives weighed: link every top-level entry (puts tests/ in the config dir), or an explicit skip list (goes stale). Easy to unwind."
means = "walk claude/{commands,agents,skills,workflows} and themes/claude/ and link each entry"

[[deviations]]
what = "The prune pass walks only the five config subdirs the script links into, one level deep, and runs before the link pass; --dry-run reports a dangling repo link in an entry's place as 'would' rather than refused"
why = "A renamed entry's old link (for example themes/kanso-zen.json, which pointed at claude/themes/) must be pruned before its new link can be made in the same run."
means = ""

[[tangential]]
kind = "annoyance"
area = "scripts/link-claude.sh"
summary = "Against the real config dir the script refuses themes/eggshell.json and themes/eggshell-light.json, which link to the separate eggshell repo, so it exits 1 at the H2 cutover step even though every harness entry is linked"
why = "The user reading 'refused 2' and exit 1 at handover step 4 may think the cutover failed; it is the spec's 'leave links that point elsewhere' rule working as intended. Either relink those two from the eggshell repo's own deploy, or accept the two refusals."

[[tangential]]
kind = "other"
area = ".gitignore"
summary = "The run-dir pattern is now /.implement-runs/, so the live /.implement-v2-runs/ directory this very run uses shows as untracked until the cutover"
why = "The milestone commit must not stage .implement-v2-runs/; it holds gate logs and check records."

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 81"
result = "pass"

[[checks]]
command = "sh scripts/link-claude.sh --dry-run (against the real config dir, also under dash)"
result = "pass"
```

## What changed

- `scripts/link-claude.sh` (new, POSIX sh, executable): builds its entry list from the repo tree (`claude/commands/*.md`, `claude/agents/*.md`, `claude/skills/*/`, `claude/workflows/*.js`, `themes/claude/*.json`) and links each into `$CLAUDE_CONFIG_DIR` (else `~/.claude`). It first prunes every dangling link in those five config subdirs whose target, with its deepest existing ancestor resolved, lies under the repo, and leaves links into other places alone. Then it skips an entry already linked to its source and refuses a real file or a link pointing elsewhere. `--dry-run` writes nothing. Exit 0 when everything is linked, 1 on any refusal, 64 on a bad argument.
- `scripts/link-v2-review.sh` and `scripts/link-v2-review.ps1`: deleted with `rm`.
- `claude/themes/kanso-zen.json` moved with `mv` to `themes/claude/kanso-zen.json`. The now-empty `claude/themes/` directory was removed. The orchestrator stages both moves.
- `.gitignore`: the run-dir comment now reads `/implement` and the pattern reads `/.implement-runs/`.

A dry run against the real config dir would prune 25 dangling v1 links into this repo, including the old theme link, relink `themes/kanso-zen.json` and skip 53, and it refuses the two eggshell theme links that point at another repo (see tangential). Ordering slip: the row was marked in-progress just after the mv/rm, not before them.
