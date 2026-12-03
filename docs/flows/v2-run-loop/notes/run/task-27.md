Status: done — .gitignore ignores the run directory and CLAUDE.md states the probed self-edit fact and the gate and run-state mention

```toml run-note
files_touched = [".gitignore", "CLAUDE.md"]

[[checks]]
command = "git check-ignore -q .implement-v2-runs/x/y.log"
result = "pass"
```

## What changed

- `.gitignore`: added `/.implement-v2-runs/` with a one-line comment (file is CRLF; appended in CRLF).
- `CLAUDE.md`: the self-edit sentence now says an edited linked agent or SKILL.md body does not reach a running session even when re-invoked (probed 2026-12-03, Claude Code 2.1.335), and references read on demand are live. The Implement v2 "Gate and commit" bullet gained one sentence naming `tomlctl gate` (`run`, `reap`, `base`) and the git-ignored `.implement-v2-runs/<slug>/` run state.
