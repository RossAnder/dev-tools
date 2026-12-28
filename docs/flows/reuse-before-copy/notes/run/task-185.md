Status: done — the runbook classifies by the detection page, the example config is the one full schema, and an unknown dialect halts with one message

```toml run-note
files_touched = ["claude/skills/commit-conventions/references/generation-runbook.md", "claude/skills/commit-conventions/references/detection.md", "claude/skills/commit-conventions/templates/commit-conventions.toml.example"]

[[deviations]]
what = "The runbook's list of tool config commands is replaced by a link to section 2 of the detection page, not kept with a link beside it"
why = "Keeping it would leave a second, partial list of the same files. The only name it held that section 2 still lacks is .git-cliff.toml, which git-cliff's documentation does not list as a config file"
means = "point the tool list above it at detection.md section 2 as well"

[[deviations]]
what = "The runbook's command adds --include-zero to rg"
why = "Without it rg -c prints nothing and exits 1 when no subject matches, which reads as a failure"
means = "git log -n 50 --format=%s | rg -cP '<regex from section 5>'"

[[provides]]
symbol = "commit-conventions config schema"
path = "claude/skills/commit-conventions/templates/commit-conventions.toml.example"
use = "the full schema of .claude/commit-conventions.toml, one table per dialect"
changed = "it has a [plain] table, the [gitmoji] subject lengths, and the [custom] subject and body lengths"

[[provides]]
symbol = "1. .claude/commit-conventions.toml"
path = "claude/skills/commit-conventions/references/detection.md"
use = "what a missing or unknown dialect does"
changed = "an unknown dialect halts with a message naming the value"

[[reuse]]
need = "classify a repository's history by dialect"
found = "claude/skills/commit-conventions/references/detection.md section 5"
did = "called"

[[reuse]]
need = "list the tool configs that pin a dialect"
found = "claude/skills/commit-conventions/references/detection.md section 2"
did = "extended"

[[reuse]]
need = "one full copy of the config schema"
found = "claude/skills/commit-conventions/templates/commit-conventions.toml.example"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 185"
result = "pass"

[[sources]]
url = "https://github.com/orhun/git-cliff/blob/main/website/docs/configuration/index.md"
query = ""
claim = "git-cliff looks for cliff.toml, .cliff.toml and .config/cliff.toml in the project directory; .git-cliff.toml is not among them"
how_verified = "read through Context7, library /orhun/git-cliff"
fetched_at = 2026-12-28
version = ""
```

## What changed

- `generation-runbook.md`: Step 1 links to sections 2 and 5 of the detection page in place of its own tool list and regexes, and shows one counting command. It says to write the table's `\|` as `|`, and that `custom` is chosen by hand because section 5 never infers it. Step 4 sends the other dialects to the example config. Step 5 tells a missing `dialect` key, which falls through to layer 2, from an unknown value, which halts.
- `detection.md`: the unknown-dialect bullet has its own message, `.czrc` joins the commitizen heading, and the fenced schema is replaced by a link to the example config. The worked examples stay.
- `commit-conventions.toml.example`: the tables and keys the fenced schema had and it lacked, and the fuller list of what the file overrides.

## Checked by hand

The runbook's command was run in this repository with both regexes of section 5: 50 of 50 subjects match `conventional-commits` and 0 match `gitmoji`. The gitmoji regex also matched a Unicode emoji subject and a shortcode subject in a small sample, and did not match `net: z`. `tomlctl get` reads the new `[plain]` table.

## Left as it is

The runbook's Step 4 keeps its filled-in `[conventional-commits]` example, whose comments tie its fields to the runbook's steps. It is not a full schema, and no finding names it.
