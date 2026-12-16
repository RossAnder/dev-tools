Status: done — one-line check, left-label parameter and doc comment fix in milestone.rs

```toml run-note
files_touched = ["tomlctl/src/plan/milestone.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 32"
result = "pass"
```

## What changed
tomlctl/src/plan/milestone.rs: parse_ui_describe refuses a multi-line text; parse_gate_pairs takes a `left` label used in its messages (callers pass "gate" / "state or control"); doc comments fixed on ui_name_well_formed and check_ui_names; unit test assertion added. plan.rs help strings left unchanged (optional).
