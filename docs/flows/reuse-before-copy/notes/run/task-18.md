Status: done — finders name the existing code a fix rests on and say call or improve; the duplication lens keeps the better version

```toml run-note
files_touched = [
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-lenses/lenses/duplication.md",
  "claude/skills/research-methods/references/codebase-review.md",
  "claude/skills/tomlctl/references/review.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 18"
result = "pass"
```

## What changed

- `claude/skills/review-method/SKILL.md`: the `fix`, `edit`, `owner` and `owner_concern` rows point at a new heading, "The code a fix rests on", above the `owner` paragraph. It names the two ways to use existing code, forbids `as X does` about logic, and says what the fix task gets. No field name, cap or accepted value changed.
- `claude/skills/review-lenses/lenses/duplication.md`: the first `change` edit form keeps the better version; the probe on `owner` says the home is that of the version kept. No link added.
- `claude/skills/research-methods/references/codebase-review.md`: the Architecture and DRY note links to `shared-code.md` and drops the sentence that page now covers.
- `claude/skills/tomlctl/references/review.md`: the `owner` entry in the field catalogue says it is also for existing code a fix uses, and that `review schedule` makes it `extend` or `call`.
