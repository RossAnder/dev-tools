Status: done — report.md records via plan run report --include, finish.md stages through path files and reads untracked_by_folder, SKILL.md names handover reopen

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/report.md",
  "claude/skills/implement-v2-engine/references/finish.md",
  "claude/skills/implement-v2-engine/SKILL.md",
]

[[deviations]]
what = "The path files are written by redirecting `--get paths` to a scratch file, then fed to git as `--pathspec-from-file=- < <file>`, rather than piping tomlctl straight into git"
why = "add and commit need the same list, finish.md forbids pipes out of tomlctl, and an untracked_by_folder path left out or a docs/references file added must be edited into the list before staging. A pipe per command would recompute the list twice and give no place to edit it"
means = "detail: pass each commit-paths list to git through --pathspec-from-file=-"

[[deviations]]
what = "Added `git --literal-pathspecs` to both add and commit"
why = "with pathspecs read from a file, a path such as `p/[id].tsx` would also match as a glob. Checked in a scratch repo on git 2.56.1: only the literal path was staged and committed. Easy to undo, and nothing a user sees changes"
means = "detail"

[[deviations]]
what = "Fixed report.md's link for 'step 10's Next rule' to point at finish.md rather than drain.md"
why = "step 10 and Next are in finish.md. The link was stale, and editing that sentence anyway made it the moment to fix it"
means = ""

[[checks]]
command = "grep -q -- '--include' claude/skills/implement-v2-engine/references/report.md"
result = "pass"

[[checks]]
command = "grep -q 'handover reopen' claude/skills/implement-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q -- '--pathspec-from-file' claude/skills/implement-v2-engine/references/finish.md && grep -q 'untracked_by_folder' claude/skills/implement-v2-engine/references/finish.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `claude/skills/implement-v2-engine/references/report.md`: "Record the report" now makes one `plan run report` call with `--include audit,handovers,ignored` and one `--transcripts` for each line of each kept `<scratch>/implement-<id>-<round>-transcripts.txt`. The staged `--ndjson` file holds only the judged lines: parked, failed, no-worker, withheld, gate, out-of-lane, store-change, request and non-ignored reconcile lines, plus any audit overrides where drain step 3's judgement differs from the verb's rule. The `audit:`, `handovers:` and ignored `reconcile:` lines are printed from the call's `recorded` entries. A new paragraph says a re-record replaces the report (`replaced: true`). The report template's wording is unchanged.
- `claude/skills/implement-v2-engine/references/finish.md`, step 9: `plan handover set` takes `--new`, with one line on updating an existing handover without it. Step 10, work commit: the whole `commit-paths --for work` result is read first, `untracked_by_folder` included. Each such path is staged only when it is the work's own output; otherwise it is removed from the path file and reported as a reconcile line. `ignored` paths are no longer staged into the report by hand, because the record call builds them. Both commits stage and commit through `--pathspec-from-file=-` from a scratch path file. Reference files from step 8 are added to the flow path file. The "read ignored once before recording" step is gone.
- `claude/skills/implement-v2-engine/SKILL.md`, rule 7: a handover marked done in error is reopened with `tomlctl plan handover reopen <id> --slug <slug> --why <why>` and committed like a done-mark. Rule 8 counts a reopen's commit with a done-mark's.

drain.md's own `agents audit` call is untouched, as the task says.
