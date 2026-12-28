Status: done — a needs_files entry with a trailing or doubled slash is passed on as written

```toml run-note
files_touched = ["claude/workflows/implement-milestone.js", "claude/workflows/tests/harness.test.mjs"]

[[reuse]]
need = "tell whether a path can name a file of the repository"
found = "tomlctl/src/plan/claims.rs escapes"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 202"
result = "pass"
```

## What changed

- `claude/workflows/implement-milestone.js`: `repoRelative` drops empty and `.` segments before it judges an entry. It refuses a leading slash, a drive letter, a URL scheme, a `..` segment and an entry that names nothing.
- `claude/workflows/tests/harness.test.mjs`: `src//a.rs` moved out of the refused cases, `https://a/b`, `.` and `./` added to them, and a test added for a folder with a trailing slash and a doubled slash.

`tomlctl/src/plan/claims.rs` was left as it is.
