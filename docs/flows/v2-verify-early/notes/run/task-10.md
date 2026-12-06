Status: done — the worker view binds a decision through a shared file only via the latest earlier holder and lists the rest as one line each

```toml run-note
files_touched = ["tomlctl/src/plan/view.rs", "tomlctl/tests/plan_view.rs", "claude/skills/tomlctl/references/plan.md"]

[[deviations]]
what = "The one-line entry reads `- <id> (<class>), through task <n> and `<file>``, with the class part left out when unset, and names only the first task and file a decision came through"
why = "The detail fixes the fields but not the format; one pair per line keeps the index short, which is what the size test measures"
means = "detail: each line with the decision's id, its class, and the task and file it came through"

[[deviations]]
what = "A row whose milestone has no [[checkpoints]] entry sorts after every milestone when finding the latest earlier holder"
why = "The detail orders by milestone order then id but does not say where an unknown milestone falls; last keeps a hand-seeded row from shadowing every real holder"
means = "detail: 'Earlier' is by milestone order, then id"

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan.md"
summary = "plan.md is at 599 of the 600-line ceiling that skill_references_under_line_ceiling enforces"
why = "Any further addition by another task fails cli::dispatch::tests; the file needs splitting into a further references/*.md"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/view.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/plan_view.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^plan_view::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/plan/view.rs`: `bind_names` now returns a `Reach` (full, through a task and file, or none). A task-id bind on the row's own id and a path bind are unchanged and print in full. A task-id bind on another task X prints in full only when X is the latest row before this one, by `[[checkpoints]]` order then id, holding a file both rows hold (`latest_earlier_holder`); otherwise it yields the first shared file it came through. `decision_reach` folds a decision's entries, full winning. The worker view prints full blocks under `## Decisions binding this task` as before, then one line per remaining decision under `## Decisions reaching this task through earlier work`. Every decision the old rule printed is still named. The human and digest views do not call this code and are unchanged.
- `tomlctl/tests/plan_view.rs`: added `bind_latest_holder_older_holders_decision_is_listed_not_printed`, `bind_latest_holder_decision_is_printed_in_full`, `bind_latest_holder_keeps_a_fix_rows_decisions`, `bind_latest_holder_leaves_the_human_view_whole` and `size_hub_row`. The size test builds 21 rows holding `src/hub.rs` across two milestones and 40 decisions. It asserts that row 21's view prints in full only D20 and D40, the decisions bound to row 20, and lists the other 38. It also asserts that the view is under half the bytes of the same row's view when every decision reaches it in full, with both sizes in the assertion message. The existing `a_task_bind_reaches_a_row_on_the_bound_tasks_files` passes unchanged.
- `claude/skills/tomlctl/references/plan.md`: the `worker` bullet states the rule and the new heading. The paragraph was reflowed so the file stays under the 600-line reference ceiling (now 599).

The accept check (`plan_view::bind_latest_holder_*` and `plan_view::size_*`) is the gate's. The detail asked for the wider `^plan_view::` filter, and that run passed 53 of 53. Clippy reported one warning, in `tomlctl/src/io.rs`, a file this task does not hold.
