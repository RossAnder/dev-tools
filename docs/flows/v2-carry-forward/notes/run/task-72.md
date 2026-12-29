Status: done — the five test changes are in place and the task check exits 0

```toml run-note
files_touched = ["tomlctl/tests/plan_emit.rs", "tomlctl/tests/plan_next.rs"]

[[reuse]]
need = "fixtures for a link to a finding the review store lacks"
found = "tomlctl/tests/plan_emit.rs seed_apply_rows, seed_review, link, defect, reproduce_units"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 72"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/a_linked_finding_the_store_lacks_still_owes_reproduce|reproduce_units_refuse_a_link_to_a_finding_the_store_lacks|commit_notes_list_the_newest_attempts_not_run_checks/)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_next.rs`: deleted `finding_links_with_no_reproduction_give_reproduce` and `a_reproduction_other_than_gone_gives_settle`. Added `a_linked_finding_the_store_lacks_still_owes_reproduce` in their place.

`tomlctl/tests/plan_emit.rs`: added `reproduce_units_refuse_a_link_to_a_finding_the_store_lacks`. `commit_notes_list_the_newest_attempts_not_run_checks` now compares the whole `tasks` array, and the two tests it takes in are deleted. Deleted `base_overlay_absent_leaves_the_base_object_as_it_was` and `gate_list_visual_is_absent_without_ui_states`.
