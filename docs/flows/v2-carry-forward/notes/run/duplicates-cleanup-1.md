Verdict: No duplicate: the three edits are prose, and each corrects the one statement of its fact, links to the rule's home (`tasks-write.md:216`), or agrees with the reference page for the same verb (`plan.rs:104`).

```toml sources
read_at = "a4bc9b9afcaa5c64eaff4ef20285b14060ded4e6"
dirty = ["claude/skills/tomlctl/references/gates-config.md", "claude/skills/tomlctl/references/tasks-write.md", "tomlctl/src/cli/types/plan.rs"]

[[source]]
path = "claude/skills/tomlctl/references/gates-config.md"
line = 140
claim = "The changed sentence on a file name holding a single quote; no other page states this for the files and fix forms."

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 762
claim = "quote() escapes a single quote in a file name, as the changed sentence now says."

[[source]]
path = "claude/skills/tomlctl/references/gate.md"
line = 346
claim = "The rerun template's rule on a quote covers failed test ids, not files, and refuses them."

[[source]]
path = "tomlctl/src/gate/runner/rerun.rs"
line = 17
claim = "fill_rerun returns None when an id holds a single quote, so the rerun rule really does differ from the files rule."

[[source]]
path = "claude/skills/tomlctl/references/plan-task-check.md"
line = 57
claim = "The task check page describes the files and file placeholders but says nothing of quoting."

[[source]]
path = "claude/skills/tomlctl/references/tasks-write.md"
line = 216
claim = "The change says a stamped entry takes a symbol and links to owners.md for the rule."

[[source]]
path = "claude/skills/tomlctl/references/owners.md"
line = 129
claim = "The one full statement of how tasks update picks the symbol."

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 104
claim = "The help text of plan duplicates now names the size of each milestone's change."

[[source]]
path = "claude/skills/tomlctl/references/plan-duplicates.md"
line = 79
claim = "The reference page already names the size in its opening sentence, and agrees with the help."

[[source]]
path = "tomlctl/src/plan/duplicates.rs"
line = 1
claim = "The module comment already names the size, and agrees with the help."

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
claim = "Copies in prose that agree stay; code that would change for different reasons is no copy."
```

```toml duplicates
```

## Answer

None. The change holds no logic, only wording in two reference pages and one help comment.

- `gates-config.md:140`: the only statement of what happens to a file name holding `'` in a `files` or `fix` form. It matches `quote` in `task_check.rs:762`. The similar sentence at `gate.md:346` is about failed test ids, which are refused, so it is another rule.
- `tasks-write.md:216`: says only that the entry takes a `symbol` and links to `owners.md`, where the rule is written once (line 129).
- `plan.rs:104`: the help now names the size, as `plan-duplicates.md:79` and `duplicates.rs:1` already did. The three agree, and each serves its own reader (`--help`, the reference page, the module), so by `shared-code.md` they stay. Before the change the help lacked the size.

No recorded owner that `tomlctl owners list --touching` gives for the three files covers any of these facts.

Coverage: read the whole diff (no untracked files among the three) and the parts of the three files around it; `owners.md` and `shared-code.md` in full; the matching parts of `gate.md`, `plan-task-check.md`, `plan-duplicates.md`, `tasks-store.md`, `plan-store.md`, `capabilities.md`, `tomlctl/README.md`, `task_check.rs`, `rerun.rs`, `probes.rs`, `tasks/update.rs` and `duplicates.rs`. Ran `tomlctl owners list --touching` per file, and `tomlctl sweep` and `rg` for the quoting, `symbol`, `(owns: ` and `plan duplicates` wording. Ruled out: what a stamp does to an entry already recorded is told at both `tasks-write.md:219` and `owners.md:127`, but the change wrote neither copy and they agree; the shell quoting repeated in `task_check.rs:762` and `probes.rs:442` is outside the changed files. Seen beside the question: `gates-config.md:139` says each file is single-quoted, while `quote` leaves a plain name bare, which the shell reads the same.
