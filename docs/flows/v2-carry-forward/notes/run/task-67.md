Status: done — all ten findings are fixed: four defects, one new `plan check` warning and five gaps in the tests

```toml run-note
files_touched = [
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/check/serves.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/backlog/evidence_ops.rs",
  "tomlctl/src/backlog/mod.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/tests/plan_checkpoint.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-check.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-probes.md",
]

[[deviations]]
what = "a word of a premise's check is also left out when it holds a backslash, or a `..` anywhere and not only one that climbs out of the repository"
why = "a backslash that survives the lexer is part of a pattern, and folding it to `/` would read `target\\.x` as a path under `target`; folding `..` would need a third copy of the lexical path folding in store_guard.rs and agents/audit.rs"
means = "leave out an empty word, one that opens with `:` and one that climbs out of the repository"

[[deviations]]
what = "a path beyond a symbolic link is not put to git"
why = "`git check-ignore` exits 128 for the whole list over one such path, checked in a scratch repository, so it would hide every other finding"
means = "leave out the words the constraint names before asking git"

[[provides]]
symbol = "plan::check::Outline::of_brief"
path = "tomlctl/src/plan/check.rs"
use = "the headings of a brief, with those inside the user's Request left out"
changed = ""

[[provides]]
symbol = "plan::check::brief_section"
path = "tomlctl/src/plan/check.rs"
use = "the text of a brief's section, by its title"
changed = ""

[[provides]]
symbol = "plan::check::sections_titled"
path = "tomlctl/src/plan/check.rs"
use = "every section of a brief with a title, each with its offset"
changed = "the brief view and a review's edit of the brief no longer find a heading that stands inside Request"

[[provides]]
symbol = "backlog::ignored_set"
path = "tomlctl/src/backlog/evidence_ops.rs"
use = "which of some paths git ignores, in one call"
changed = ""

[[provides]]
symbol = "gate::content_digest"
path = "tomlctl/src/gate/run_list.rs"
use = "the digest of what a tree holds, whatever is committed"
changed = "a file that cannot be read counts by its path, where the digest was missing before"

[[reuse]]
need = "finding the sections of a plan's brief"
found = "tomlctl/src/plan/check.rs Outline"
did = "extended"

[[reuse]]
need = "which paths git ignores"
found = "tomlctl/src/backlog/evidence_ops.rs ignored_set"
did = "called"

[[reuse]]
need = "whether a path is a flow store the digest leaves out"
found = "tomlctl/src/flow/tracking.rs excluded"
did = "called"

[[reuse]]
need = "splitting a check into shell words"
found = "tomlctl/src/gate/runner/mod.rs lex"
did = "called"

[[reuse]]
need = "a path relative to the repository root, or none outside it"
found = "tomlctl/src/io.rs relativise_under"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/worktree.rs"
summary = "`ignore_rules` in tomlctl/src/plan/worktree.rs and `ignored_set` in tomlctl/src/backlog/evidence_ops.rs both ask `git check-ignore` which of a list of paths are ignored"
why = "both fail for the whole list over one path beyond a symbolic link, and a fix to one would not reach the other"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 67"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_check::/) + test(/^plan_checkpoint::/) + test(/plan::target/) + test(/plan::check/) + test(/content_digest/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/target.rs`: `never_digested` asks only whole-plan runs whether a build digested a handover's `blocks` or `ready_check`, so a run on one milestone no longer lists the other handovers as changed. The `brief#` digests read the brief's own sections. The delta test covers the handover case, and a new test covers a removed surface seen from another milestone and a milestone that is itself gone.
- `tomlctl/src/plan/check.rs` and `check/serves.rs`: a brief's outline drops each heading after `Request` and before the last `Intent`. The empty-section check, the criteria check, the digests and `sections_titled` all use it. A brief with no `Intent` after `Request` is outlined as before.
- `tomlctl/src/plan/check.rs` also raises the warning `plan/premise-untracked-path`, one per premise of a pending row.
- `tomlctl/src/gate/run_list.rs`: a file that cannot be opened takes a fixed marker in place of a blob id.
- `tomlctl/src/plan/checkpoint.rs`: while a milestone left holds no row, every departure and item since the direction was agreed is listed under `changed`.
- `tomlctl/tests/plan_checkpoint.rs`: the fixture declares the milestones under way and being elaborated, and the tests now cover the first approval, a departure known only by the files it touched, a row added by an elaboration, one added and removed, and a move between two milestones left.
- The four reference pages say what changed for a reader.

The earlier change to `goal_change` in `checkpoint.rs` leaves the finding about a milestone with no rows as it was, so its fix still applied.

## Limits

- A later brief section holding a sub-heading titled exactly `Intent` would be taken for the end of Request, as the finding's fix words it.
- A code fence left open inside Request still hides the headings after it.
- The new warning reads the words of a check. A path inside a quoted `$( )` is not seen, and a search pattern that happens to match an ignore rule is reported.
- A path inside a submodule is likely to make `git check-ignore` fail for the whole list too. That was not tested.

A wider run of the plan, review and evidence tests, 1,810 in all, had one failure: a wrong expectation in a new test. It was corrected, and the 195 tests of the second check above then passed.
