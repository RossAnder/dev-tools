Status: done — a repeat refreshes its target's line only when both findings name the same file

```toml run-note
files_touched = ["tomlctl/src/review/resolve.rs", "tomlctl/tests/review_resolve.rs", "claude/skills/tomlctl/references/review.md"]

[[provides]]
symbol = "apply in review::resolve"
path = "tomlctl/src/review/resolve.rs"
use = "apply a resolve outcome to a finding and its target"
changed = "a repeat from another file leaves the target's line as it was; evidence is still refreshed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 58"
result = "pass"
```

## What changed

- `tomlctl/src/review/resolve.rs`: the Repeat arm of `apply` sets the target's `line` only when the row's `file` equals the target's. `seen_in` and `evidence` are handled as before.
- `tomlctl/tests/review_resolve.rs`: added `a_repeat_in_another_file_keeps_the_targets_line`. Run before the source edit, it failed with the target's line moved from 30 to 34.
- `claude/skills/tomlctl/references/review.md`: the repeat sentence says when the line is refreshed.
