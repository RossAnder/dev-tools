Status: done — the root CLAUDE.md points at the engine skills, the hook and gate-stamp.sh instead of restating them

```toml run-note
files_touched = ["CLAUDE.md"]

[[deviations]]
what = "The rerun-after-pulling rule and the flow-preflight pointer are stated once, in Developer setup, not in each engine section"
why = "One statement serves every flow command; a line per section would repeat it four times"
means = "the detail's list of facts each engine section keeps"

[[deviations]]
what = "Two later sections were trimmed: the stale-binary sentence in Task store, and the hook's path list in the nextest bullet of Build & test"
why = "Each repeated a fact this edit moved to Developer setup or to the hook"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 24"
result = "pass"
```

## What changed

`CLAUDE.md` only, from 5,677 words to about 3,490 (`wc -w`).

- **Developer setup** keeps the two git config commands, the gotchas and the supply-chain warning. The walk through the hook and the step table is now a pointer to `.githooks/pre-commit` and `scripts/gate-stamp.sh`, with the rule on how a plan writes a milestone gate kept. The linking paragraph points at the header of `scripts/link-claude.sh`.
- **Review, Planning, Implement, Apply** are one paragraph each: the command's purpose, the owning skill, and what a session needs before loading it.
- Flow agent tiers, Build discipline and Build tuning are untouched.

## Facts kept because no other file was found to state them

- The review agents sit outside the `lite`/`deep` buckets but follow the bucket rules.
- A Workflow script linked by a symbolic link is found by its name.
- The Claude Code version at which the reload behaviour of a linked `SKILL.md` was probed, and that the behaviour holds when the skill is invoked again.

I looked for the removed facts in the engine skills and their references, the carriers, the `tomlctl` references, the hook and the scripts, by reading the main files and searching for the less obvious facts. It was not a sentence-by-sentence audit.
