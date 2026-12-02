Status: done — the implement pre-flight calls lane-check --preflight and the drain's lane check carries the flow-docs rule

```toml run-note
files_touched = [
  "claude/skills/implement-v2-engine/references/run-milestone.md",
  "claude/skills/implement-v2-engine/references/drain.md",
]

[[deviations]]
what = "The pre-flight's lane-check call passes `--milestone <any>`: the invocation's --milestone when given, otherwise the first id of the schedule's milestone rows."
why = "Step 1 runs before step 2 picks the milestone, and `--preflight` needs a declared milestone only to load the store (load_milestone_store in tomlctl/src/plan/emit.rs); its lane is flow-wide (lane_check in tomlctl/src/plan/lane.rs). Moving the tree check after the pick was the alternative, but it would reorder pre-flight against the stale-row reset and the empty-pick report."
means = ""

[[deviations]]
what = "The pre-flight still drops out_of_lane paths under the UI capture `out` by hand."
why = "tree_lane in tomlctl/src/plan/lane.rs exempts the backlog, inputs and linked review stores and the granted unapplied paths, but knows nothing of .claude/ui-capture.toml, so that one exemption stays the engine's, as drain.md already does for the run-mode check."
means = ""

[[checks]]
command = "grep -q -- '--preflight' claude/skills/implement-v2-engine/references/run-milestone.md"
result = "pass"

[[checks]]
command = "grep -q 'elaborating' claude/skills/implement-v2-engine/references/drain.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/implement-v2-engine/references/run-milestone.md`, step 1, "The working tree": the `plan drift --uncommitted --get uncommitted_files` and `tasks list --where-missing commit` pair, with its by-hand list of exemptions, is replaced by one `tomlctl plan emit lane-check --slug <slug> --milestone <any> --preflight` call. The started-row definition is kept, since drain.md and other references cite it, now with the folder-entry rule and the unapplied granted paths folded in. The section says how to read each list: a non-empty `out_of_lane` (after dropping capture-`out` paths) stops the engine and names each path with its `rows`, the user disposing of it; `other_flows` and `elaborating` each get one informing line of the report. The old promise that `docs/flows/<slug>/` is never listed is replaced by the D1 rule. Keys are not restated; the section links the tomlctl skill's `references/plan-engine.md`. File is 301 lines.

`claude/skills/implement-v2-engine/references/drain.md`, step 3, "The lane check": the printed shape gains `elaborating` and links plan-engine.md for the keys; a sentence states that a folder entry owns every path beneath it; "Out-of-lane edits" now says only `.claude/flows/<slug>/` and `docs/flows/<slug>/notes/run/` are never listed, and that an unowned edit to the rest of `docs/flows/<slug>/` is out of lane unless an overlapping plan session (elaboration or plan review) puts it under `elaborating`, which `clean` ignores and the report names in one informing line. File is 347 lines.

The row was marked `in-progress` after the edits rather than before them; no other worker held these files.
