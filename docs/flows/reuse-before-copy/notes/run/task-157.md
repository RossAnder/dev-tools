Status: done — a decision now reaches a task through a shared folder, in both directions

```toml run-note
files_touched = ["tomlctl/src/plan/view.rs", "tomlctl/tests/plan_view.rs"]

[[deviations]]
what = "the last earlier holder is looked up for the narrower of two overlapping entries, and only a task that owns the whole of that path counts as its holder"
why = "the spec leaves open which path is shared when a folder and a file meet; looking the holder up by overlap with the folder would let a task on a sibling file displace the folder's decisions"
means = "none: a choice the spec left open"

[[reuse]]
need = "whether two `files` entries share a path"
found = "tomlctl/src/plan/claims.rs overlaps"
did = "called"

[[reuse]]
need = "whether an entry holds a path"
found = "tomlctl/src/plan/claims.rs owns"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 157"
result = "pass"
```

## What changed

- `tomlctl/src/plan/view.rs`: `bind_names` pairs the bound task's entries with the row's through `claims::overlaps`, and its path branch calls the same function in place of two `owns` calls. `latest_earlier_holder` asks `claims::owns`. `normal_path` is no longer used in the file.
- `tomlctl/tests/plan_view.rs`: tests for a folder and a file in it in both directions, a folder's holder counted in its place in the order, and a sibling file's holder taking nothing over.

## The choice

With `lib/` held first, `lib/y.rs` next and `lib/x.rs` now, the `lib/` task is still the last to hold `lib/x.rs`, so its decisions print in full. Overlap with `lib/` would have named the `lib/y.rs` task instead, which shares nothing with the row.

A row holding a folder gets in full the decisions of the last holder of each path in it, as a row listing those files one by one already does. The cost is a longer view for a row on a broad folder that many tasks worked in. The alternative, one holder for the whole folder, is shorter but reduces most of that earlier work to one line each.

The one-line form names the entry the earlier task holds, which may be the folder.
