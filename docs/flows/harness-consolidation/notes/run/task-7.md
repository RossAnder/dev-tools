Status: done — `tomlctl plan close --slug <s>` added, closing a flow whose milestones are done or empty and warning on open findings and backlog claims

```toml run-note
files_touched = ["tomlctl/src/plan/close.rs", "tomlctl/src/plan/mod.rs", "tomlctl/src/plan/dispatch.rs", "tomlctl/src/cli/types/plan.rs", "tomlctl/src/backlog/reconcile.rs", "tomlctl/src/backlog/mod.rs"]

[[deviations]]
what = "Findings warnings read the review store as raw TOML (`findings` rows' `id` and `status`) rather than through the typed review store loader"
why = "review::store is a private module and exposes no all-findings reader; plan_family returns only plan-family findings and a boolean `open`. Reading the raw rows keeps the edit inside this task's files and writes nothing. The alternative, re-exporting store::load from review/mod.rs, needed a file outside the task for no behavioural gain"
means = ""

[[deviations]]
what = "Warnings are shaped as one object per non-empty group: {kind = \"findings\", status, ids} for unverified/open/scheduled, and {kind = \"backlog\", bucket, ids} for unlinked/stalled/in-progress"
why = "The spec fixes the top-level keys but not the warning shape; grouping by status or bucket keeps the ids the spec asks for and tells the reader why each is open"
means = ""

[[deviations]]
what = "`deregistered` reports whether the registry held the slug before the close, read just before deregister runs"
why = "flow::init::deregister returns no indication and lives in a file this task does not hold; the read is outside the registry lock, so a concurrent writer could make it stale, which only affects the reported flag"
means = ""

[[deviations]]
what = "The milestone refusal recomputes the elaborating set with a local `elaborate:` prefix constant, as plan/schedule.rs does privately"
why = "schedule.rs keeps its constant private and is not this task's file"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/tests/output_options.rs"
summary = "`plan close` is a new leaf verb with no case in output_options.rs, no capability name in cli/types/mod.rs, and no row in claude/skills/tomlctl/references/plan.md"
why = "CLAUDE.md says a new leaf verb needs its output_options case; the H3 handover expects `tomlctl capabilities --require plan_close`. Those files belong to other tasks; confirm one of them adds these"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 7"
result = "pass"
```

## What changed

- `tomlctl/src/plan/close.rs` (new): `plan close`. It refuses with kind=validation when the flow has no plan.toml, and when any milestone is neither `done` nor `empty` by `tasks::milestones::schedule`, naming the first such milestone and how many of its rows are not done. Before writing, it gathers findings warnings from `<flow>/<layout::REVIEW_STORE_FILE>` (missing store: none), and backlog warnings through `backlog::reconcile::flow_claims`, but only while the flow is not yet complete. Then it sets context.toml `status = "complete"` and `updated` the way approve's `activate` does, and deregisters through `flow::init::deregister`. A flow that is already complete gets `already_closed = true` with no backlog warnings and no context write, and is still deregistered. It prints `{ok, slug, status, already_closed, deregistered, warnings}`.
- `tomlctl/src/backlog/reconcile.rs`: new read-only `pub(crate) fn flow_claims(slug, read_args)`. It returns `(id, bucket)` for each promoted row claiming the flow, using the existing `promoted_claims`, `load_flow_store` and `classify`. It never calls the adopt path. No existing behaviour changed.
- `tomlctl/src/backlog/mod.rs`: `mod reconcile` is now `pub(crate)`. This is the granted path of request Q1 (p1: granted).
- `tomlctl/src/cli/types/plan.rs`: `PlanOp::Close(PlanCloseArgs)` added, its doc comment serving as the help text. `PlanCloseArgs` holds `PlanTarget` and `WriteIntegrityArgs`.
- `tomlctl/src/plan/mod.rs` and `dispatch.rs`: `mod close` added and the variant routed. The task check applied rustfmt's import wrap to dispatch.rs.

Request Q1 asked for tomlctl/src/backlog/mod.rs, and the orchestrator granted it.

No behavioural test of the verb was added. None of the accept checks asks for one, and the integration tests' files belong to other rows.
