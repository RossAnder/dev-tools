Status: done — `git_status` takes its paths as names, and every sidecar name the migration builds comes from `integrity::sidecar_name`

```toml run-note
files_touched = [
  "tomlctl/src/plan/worktree.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/integrity.rs",
  "tomlctl/src/migrate_support.rs",
  "xtask/src/migrate/classify.rs",
  "xtask/src/migrate/apply.rs",
  "xtask/src/migrate_transcripts.rs",
]

[[provides]]
symbol = "integrity::sidecar_name"
path = "tomlctl/src/integrity.rs"
use = "the sidecar's name for a file name or repo-relative path held as text; code outside the crate calls it as migrate_support::sidecar_name"
changed = ""

[[provides]]
symbol = "plan::worktree::git_status"
path = "tomlctl/src/plan/worktree.rs"
use = "the one read of git status, narrowed to paths when any are given"
changed = "a path is a name and never a pattern, so a caller passes it plain; one opening with `:(literal)` would now match nothing"

[[provides]]
symbol = "migrate_support::uncommitted_paths"
path = "tomlctl/src/migrate_support.rs"
use = "the changed and untracked paths of a repository at or under some paths, for code outside the crate"
changed = "a path is a name and never a pattern, so a caller passes it plain"

[[reuse]]
need = "read git status with its paths taken literally"
found = "tomlctl/src/plan/worktree.rs git_status"
did = "extended"

[[reuse]]
need = "a sidecar's name from text"
found = "tomlctl/src/integrity.rs SIDECAR_SUFFIX and sidecar_path"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 149"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::claims:: plan::lane:: plan::holders::"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_commit_paths::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/worktree.rs`: `git_status` passes `--literal-pathspecs` before `status`. A new
  test shows that `[ab].md` and the ignored contents of `[ab]/` match themselves alone, beside
  `a.md` and `a/`.
- `tomlctl/src/plan/commit_paths.rs`: the paths go to the status read plain, and the field that
  holds them is named `paths`. A linked review store's sidecar is named by `sidecar_name`.
- `tomlctl/src/integrity.rs`: `sidecar_name` is new, built on `SIDECAR_SUFFIX`.
- `tomlctl/src/migrate_support.rs`: re-exports `sidecar_name`, and `uncommitted_paths` no longer
  warns of patterns.
- `xtask/src/migrate/classify.rs`, `xtask/src/migrate/apply.rs`, `xtask/src/migrate_transcripts.rs`:
  every hand-built sidecar name calls `sidecar_name`, and the private `sidecar` is gone. The touched
  paths go to `uncommitted_paths` plain.
- `tomlctl/src/plan/claims.rs`, `lane.rs`, `holders.rs`: one line each moves from the suffix to
  `sidecar_name`.

No user of the migration or of `plan emit commit-paths` sees a change: a path holding `*`, `?` or
`[` still matches itself alone, and no sidecar path differs.

## Request

Q15 asked for `tomlctl/src/plan/claims.rs`, `tomlctl/src/plan/lane.rs` and
`tomlctl/src/plan/holders.rs`, each an old copy of the sidecar name. All three were granted.
