Status: done — both worker agents' Checks now run through tomlctl plan task-check, with the block kept byte-identical

```toml run-note
files_touched = ["claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md"]

[[deviations]]
what = "The hand-run compile-check fallback is keyed to whether `tomlctl plan task-check --list` shows a check of kind lint or narrow over the worker's files, since the call's own output names only checks that did not pass"
why = "The detail keys the fallback on the call's output, but the compact result object lists no passing check; --list prints every check with its kind and runs none"
means = "detail: when the call's output lists no check of kind lint or narrow"

[[deviations]]
what = "The note's [[checks]] rule records the task check once, as its command with pass or fail, plus any hand-run compile check and narrow test, never the call's checks one by one"
why = "The call records each outcome under the run directory and plan run notes reads them from there; listing them again in the note would duplicate the record"
means = "detail: edit the note's checks rule so the block agrees with itself"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 20"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

The same edits were made to the `plan-worker-procedure` shared block in `claude/agents/plan-worker-deep.md` and `claude/agents/plan-worker-lite.md`:

- Procedure step 2: when the harness cut the view's output and saved it to a file, the worker reads that file whole before any edit.
- Procedure step 7: a reproducer row runs the task check before its first edit, and Checks says how.
- The `done` bullet: the task check exits 0, and each check run by hand passes or fails only on files the worker does not hold.
- Asking the orchestrator, step 1: `.claude/ui-capture.toml` stays the example of a write. The refusal of stores only tomlctl writes now names the exception: the three project configs `.claude/ui-capture.toml`, `.claude/generated.toml` and `.claude/gates.toml`.
- Checks, rewritten:
  - It runs one fenced call, `tomlctl plan task-check --slug <slug> --task <n>`, in a Bash call with a 600000 ms timeout.
  - The call applies formatting itself, so formatting is never edited by hand and a formatter is never run in write mode.
  - `fail` or `timeout` on the worker's own files is fixed and the call is run again. `noise`, and `not_run` for the lock or the budget, are written in the note and left.
  - `done` only when the call exits 0.
  - Nothing the call runs is run by hand. That includes a narrow check a project names for a kind of file, which the project now declares in `.claude/gates.toml`.
  - A test the worker wrote or changed that no accept check selects is still run narrowly by hand and listed in the note.
  - The compile check is now only a fallback, used when `--list` shows no lint or narrow check over the worker's files.
  - The reproducer's two runs become two calls.
  - Kept as they were: the look and capture exception, the sibling and transient failure rules, the `target/debug` binary note and the search rule.
  - Removed: the per-file format rule taken from CLAUDE.md, the which-checks-by-owner sentences (including "never one marked `Run by: gate`"), the old reproducer paragraph and the CLAUDE.md narrow-check paragraph.
- The note's `[[checks]]` rule is updated to match.

`.claude/gates.toml` does not exist yet; another row in this milestone creates it. Until then, `--list` for this task showed only the two worker accept checks. So the detail's requested `cli::dispatch::tests` run was made by hand, as the detail asks. It passed: 56 tests.
