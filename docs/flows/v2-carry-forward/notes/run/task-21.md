Status: done — recorded premise verdicts stand while the files outside the flow's own read as they did, and `plan next` and the launch args ask one rule

```toml run-note
files_touched = [
  "tomlctl/src/gate/mod.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/tests/plan_probes.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/plan_next.rs",
  "claude/skills/tomlctl/references/plan-probes.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/tasks-store.md",
]

[[deviations]]
what = "A repository nested in the tree, a changed submodule included, enters the digest by its own content digest"
why = "git gives no blob id for its uncommitted files. Answering none would leave no verdict standing, and so refuse every launch, for as long as one is there; a fixed value would let an edit inside it pass unseen"
means = ""

[[provides]]
symbol = "gate::content_digest"
path = "tomlctl/src/gate/run_list.rs"
use = "one digest of what the working tree holds outside the flow stores, the same before and after a commit"
changed = ""

[[provides]]
symbol = "plan::probes::premises_to_run"
path = "tomlctl/src/plan/probes.rs"
use = "the premises of a milestone's pending rows that need a run"
changed = ""

[[provides]]
symbol = "plan probes --emit --premises"
path = "tomlctl/src/plan/probes.rs"
use = "print the premise script"
changed = "the script's output has a `tree` line after `head`, and `--record --premises` stores it on each verdict when it still matches"

[[provides]]
symbol = "plan next"
path = "tomlctl/src/plan/next.rs"
use = "where a run stands"
changed = "the step `premises` also covers `after:` premises whose task is done, and verdicts whose files have changed since"

[[provides]]
symbol = "plan emit launch-args"
path = "tomlctl/src/plan/emit.rs"
use = "the Workflow args of a milestone"
changed = "takes a standing verdict from any commit, refuses one after an uncommitted edit too, and its refusal says the files changed rather than naming HEAD"

[[provides]]
symbol = "When a premise verdict stands"
path = "claude/skills/tomlctl/references/plan-probes.md"
use = "the rule for a standing verdict and what the digest covers"
changed = ""

[[reuse]]
need = "the files that differ from HEAD or are untracked"
found = "tomlctl/src/gate/run_list.rs dirty_listing"
did = "called"

[[reuse]]
need = "leave out the flow's own files"
found = "tomlctl/src/gate/run_list.rs excluded, over flow::tracking::excluded"
did = "called"

[[reuse]]
need = "run git with input on its stdin"
found = "tomlctl/src/git_stdin.rs output_with_input"
did = "called"

[[reuse]]
need = "which premises can be checked"
found = "tomlctl/src/plan/probes.rs premise_skip_reason and task_skip_reason"
did = "called"

[[reuse]]
need = "a digest of file contents that takes in no commit"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/run-milestone.md"
summary = "The Build the args section still says the launch-args call fails when a premise has no verdict recorded at the current HEAD"
why = "The call now refuses on changed files and never on the commit, so the sentence describes a refusal that no longer exists"
proposal = "Task 28 holds this file and rewrites the launch step; reword the sentence there and link plan-probes.md, When a premise verdict stands"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 21"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_next::/) + test(/^plan_probes::/) + test(/^plan_emit::launch_/) + test(/^tasks::schema::/) + test(/run_list::tests::.*digest/) + test(/^plan::probes/)'"
result = "pass"
```

## What changed

- `gate/run_list.rs`: `content_digest` hashes path and blob id. It starts from the files of `HEAD`,
  drops those `dirty_listing` names, and gives each of those still on disk the id `git hash-object`
  prints, so line-ending filters apply as on a commit. The base is `HEAD` and not the index, because
  the working tree is what counts when the two differ. A link is hashed by its target's name.
- `plan/probes.rs`: the emitted premise script prints the digest; the record keeps it only when the
  digest is the same then. `premises_to_run` is the one rule. It shares `checkable_premises` with the
  record, which held the same walk over rows and premises. The digest is computed only when a
  verdict with a `tree` has to be compared.
- `plan/next.rs` and `plan/emit.rs` ask that rule; `checkable` and the comparison with `HEAD` are gone.
- `tasks/`: `Probe` has an optional `tree`, read, written, shown and accepted back as an unchanged echo
  on a premise only. `plan/store.rs` changed in one test fixture.

## Worth knowing

- A `fails` or `broken` verdict stands by the same rule. One caused by something outside the tree, such
  as a missing tool, is not asked for again until a file changes; running the premises by hand
  still replaces it.
- Verdicts recorded before this change have no `tree`, so each pending premise is asked for once more.
- An unignored file written inside the repository between the emit and the record, the script or its
  capture included, leaves the verdicts without a digest. The reference page says to keep both outside.
- A file's mode is not part of the digest, as the detail asked for path and blob id alone.

The hand-run tests cover the test files changed here beyond the accept checks: 170 passed.
