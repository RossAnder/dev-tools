Status: done — flow review head follows follow-up commits, pre-flight uses capabilities --require, convert prose points at the schema, method states advisory duplicate settling

```toml run-note
files_touched = ["claude/skills/review-v2-engine/SKILL.md", "claude/skills/review-v2-engine/references/triage-and-close.md", "claude/skills/review-v2-method/SKILL.md"]

[[deviations]]
what = "Follow-up commits are found with `git log <newest-stamp>..HEAD -- <scope files>` and filtered per commit with `git show --name-only`; the commits named in the scope line by short sha and subject"
why = "The detail fixes the rule but not the commands; these are the git reads the surrounding bullet already uses (git show --name-only per stamp)"
means = "detail leaves the mechanism open"

[[checks]]
command = "grep -q 'capabilities --require' claude/skills/review-v2-engine/SKILL.md"
result = "pass"

[[checks]]
command = "grep -q 'review schema finding' claude/skills/review-v2-engine/references/triage-and-close.md"
result = "pass"

[[checks]]
command = "grep -q 'backlog.toml' claude/skills/review-v2-engine/SKILL.md && grep -q -i 'advisory duplicate' claude/skills/review-v2-method/SKILL.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl capabilities --require <full list incl. tasks_show_ref,review_same_as_advisory,capabilities_require>"
result = "pass"
```

## What changed

- `claude/skills/review-v2-engine/SKILL.md`: Stage 0's capability check is now one `tomlctl capabilities --require` call with the former 19 features plus `tasks_show_ref`, `review_same_as_advisory` and `capabilities_require`; the halt text says what the verb prints and that an older binary refusing the flag halts the same way. Stage 1's stamped-flow bullet gains a **Follow-up commits** paragraph (D3): commits after the newest stamp that touch the stamped files, less those touching only `.claude/flows/<slug>/`, `docs/flows/<slug>/` and `.claude/backlog.toml`, make `head` HEAD, join the commit list and scope, and are named in the opening scope line.
- `claude/skills/review-v2-engine/references/triage-and-close.md`: the Convert paragraph (D17) says to leave `summary` out so it defaults from the advisory, and to keep written fields within `tomlctl review schema finding --kind <kind>`'s caps (checked: it prints `maxLength` 160 for `summary`).
- `claude/skills/review-v2-method/SKILL.md`: the `same_as` section says an advisory duplicate takes no verdict and `review resolve` settles it from its target's status alone (D2), matching `tomlctl/src/review/resolve.rs`'s module doc.

The installed binary already advertises all 22 features (`capabilities --require` printed `{"ok":true}`). The dispatch-tests gate passed (56 tests).
