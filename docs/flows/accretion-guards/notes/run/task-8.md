Status: done — `test_lines = { per_kloc_source = N }` raises a count-style health signal by test lines against production lines

```toml run-note
files_touched = [
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/tests/review_survey.rs",
  "claude/skills/review-lenses/SKILL.md",
  "docs/design/review-system.md",
]

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/base.rs"
summary = "The crate has no shared git runner that takes stdin: `git_stdin` is private to gate/base.rs, and review survey now feeds `git cat-file --batch` its own way"
why = "A second caller that needs git with stdin has nothing to reuse, so each one adds its own"
proposal = "Move `git_stdin` to a shared module and have `read_tree` in review/survey.rs call it"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 8"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_survey::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/review/survey.rs`: `Detect` parses `test_lines`. `Repo::health` computes the count outcome as before and returns it untouched when the key is absent. Otherwise it measures each live entry's test and production lines and joins the two outcomes, either one raising the signal. A true signal records the measured lines as evidence, also when only the count raised it. Rust inline modules are found by a small lexer that blanks comments, strings and character literals and then matches braces, because raw strings in this repository often hold a `}` at column 0.
- `tomlctl/src/review/catalogue.rs`: the key is in `DETECT_KEYS`. A malformed value, a signal that is not `health`, or one with no `count` entries is refused when the vocabulary is parsed.
- `tomlctl/tests/review_survey.rs`: tests at and just below the threshold, over a window, with no commit older than the window, without `tests-touched`, and for malformed values. One unit test in `survey.rs` covers the lexer.
- `claude/skills/review-lenses/SKILL.md`, `docs/design/review-system.md`: the key is documented.

## Choices the spec left open

- **Git calls per snapshot.** File contents come from one `git cat-file --batch` per snapshot, limited to the stack's files. The ids it is given come from one `git ls-tree` before it, and a window adds one `git rev-list`. A single `git grep` or `git diff` would avoid the listing but would read the whole tree, since the entry globs use `globset` rules that git pathspecs do not share.
- **HEAD means the committed tree.** The line measure reads HEAD, while the count beside it still reads the working tree, so the two can differ when there are uncommitted edits.
- **`"*"` entries** are measured too. Their roots are the directories holding the test lines.
- **No production lines at HEAD.** A stack with test lines and no production lines raises the signal, as the formula says. A stack with no test lines never does.
- **`#[cfg(test)] mod x;`** adds nothing for the file it names unless the `tests-touched` globs match that file. Other forms, such as `cfg(all(test, ...))`, are not counted.

The new integration tests were appended to the test file with a shell heredoc rather than the Edit tool, against the file-edit rule. The file was then checked: it holds no carriage returns, and the task check formatted it.

The measure was not run on this repository itself, so the 1.14 ratio in the investigation note is not confirmed by this code.
