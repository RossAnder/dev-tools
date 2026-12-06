Status: done — milestones store base_overlays and base_cleanup (schema 7), gate-list prints them under base, and --base-link refuses a tracked path naming --base-overlay

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/tests/plan_milestone.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/tasks-store.md",
]

[[deviations]]
what = "Outside a git work tree, or when git cannot start, the --base-link tracked-path check is skipped rather than refused"
why = "There is no revision to compare against there, and refusing would break every --base-link call in a repo-less environment; the test sandbox is a git repo when git exists, so the check is exercised"
means = "detail: the tracked-path refusal asks git ls-files for the path in the repository the verb runs in"

[[deviations]]
what = "plan emit gate-list prints overlays and cleanup inside base only when set, keeping base as {links, copies} otherwise"
why = "The constraint that a store without the new keys prints as it does today; always printing overlays: [] would change the base object of every milestone with links or copies"
means = "detail: print them under base"

[[deviations]]
what = "--base-cleanup '' on update clears the stored command; on add an empty value stores nothing"
why = "A single-string field needs a way to be removed, and an empty value is the least surprising form; no clear flag was specified"
means = "action: set by --base-cleanup on plan milestone add and update"

[[deviations]]
what = "Added #[allow(clippy::large_enum_variant)] on PlanOp in cli/types/plan.rs"
why = "The two new fields pushed PlanMilestoneOp past clippy's large_enum_variant threshold; every other CLI op enum (Cmd, TasksOp, ItemsOp, FlowOp, BacklogOp) already carries the same allow, with the reason stated in cli/types/cmd.rs"
means = ""

[[deviations]]
what = "Shortened two paragraphs of references/plan.md (the schema stamp list after milestone add and the audited-field list of milestone update) to point at tasks-store.md and name fields by rule"
why = "Adding the flag rows took plan.md to 605 lines, over the 600-line skill_references_under_line_ceiling gate; the file is now 599, with the sibling view edit included"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan.md"
summary = "plan.md sits at 599 of the 600-line reference ceiling, with other tasks in this milestone also editing it"
why = "The next row added by any sibling task fails cli::dispatch::tests::skills::skill_references_under_line_ceiling; the milestone/emit sections are candidates to split into their own reference"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check <each edited .rs file>"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_milestone::base_/) | test(/^plan_emit::base_overlay_/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `MilestoneSpec` gains `base_overlays: Vec<String>` and `base_cleanup: String`, read and written like `base_links` and omitted while empty. `SCHEMA_VERSION` is now 7, stamped by a new `holds_v7_keys` when either key is set; the old 6 is `V6_SCHEMA_VERSION`, stamped by `holds_v6_keys` as before, so a store without the new keys keeps its stamp and bytes, and a binary knowing only 6 refuses a 7 store. A unit test covers the v7 stamp and round-trip; the v6 test now names `V6_SCHEMA_VERSION`.
- `tomlctl/src/cli/types/plan.rs`: `--base-overlay` (repeatable) and `--base-cleanup` on `plan milestone add` and `update`.
- `tomlctl/src/plan/milestone.rs`: both flags stored and audited (`base_overlays` as JSON, `base_cleanup` as text); overlay paths use the `--base-link` path rule. `check_links_untracked` runs `git -C <root> --literal-pathspecs ls-files -z -- <path>` and refuses a link with tracked files under it, naming `--base-overlay <path>`, on both add and update, before the store is locked.
- `tomlctl/src/plan/emit.rs`: the `base` object appears when any of the four base keys is set, carrying `overlays` and `cleanup` only when set.
- `tomlctl/src/plan/lane.rs`, `tomlctl/src/tasks/milestones.rs`: test helpers fill the new fields.
- Tests: `plan_milestone::base_overlay_*` (stored, stamp 7, replace/clear on update, bad paths refused) and `plan_milestone::base_link_tracked_*` (tracked folder refused on add and update naming `--base-overlay`, untracked folder accepted); `plan_emit::base_overlay_*` (printed under base, alone makes a base object, absent leaves base unchanged).
- Docs: flag rows and synopses in references/plan.md, the `base` key in references/plan-engine.md, the keys and the v7 stamp in references/tasks-store.md.

glimpse builds no `MilestoneSpec` literal (`rg MilestoneSpec glimpse/src` finds nothing), so it compiles unchanged against the library; I did not run a glimpse build.
