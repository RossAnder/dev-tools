Status: done — /backlog and backlog-capture promote only into flows, with plan-it-now naming /plan-v2 --from

```toml run-note
files_touched = ["claude/commands/backlog.md", "claude/skills/backlog-capture/SKILL.md"]

[[deviations]]
what = "The Step 0 answer arm still declines an external: target taken from an answer's text, and now accepts only an exact flow slug"
why = "Answer text is untrusted data, and --external stores any ref unresolved, so nothing checks it against the repo. Only a flow slug can be checked, against flow list. The interactive refusal arm still offers Promote as external. The plan-path half of the old check is gone, and the allowed characters no longer include '/' or ':'."
means = "detail: --to takes a flow slug or external:"

[[deviations]]
what = "Replaced the lumina example capture (summary, area, context, evidence, flow, file names) with a tomlctl/src/gate Windows os-error-5 example"
why = "The accept check bans the word lumina in both files, and lumina leaves the repo in this milestone. The example sits under a tomlctl path that exists, so it stays realistic."
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/backlog-reconcile.md"
summary = "backlog-reconcile reference still calls render_needed a duty and tells callers to run tasks render --check before --adopt"
why = "/backlog no longer runs a render step, so that reference now disagrees with the carrier until its own task in the plan rewrites it"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 35"
result = "pass"
```

## What changed

- `claude/commands/backlog.md`:
  - Step 0 no longer names `flow-bootstrap`. It now says "dispatches no bootstrap agent".
  - The Step 0 Answers arm validates the promote target as an exact flow slug only. It no longer reads `plansDirectory` or accepts a plan path.
  - In Step 2, the `--to` follow-up value is a flow slug, or an outside reference for `--external`.
  - The refusal handling drops the seed-flow arm. It now offers three arms: pick an existing flow (any status but `complete`), promote as external, and **Plan it now**. That last arm leaves the items `open` and names `/plan-v2 --from <ids>`.
  - The `validation` arm names `complete` alone as closed and offers `--allow-closed`, another flow, or plan-it-now.
  - The whole "Bootstrapping a seed flow" section is removed.
  - Step 3's `unlinked` adopt arm writes the links straight into the canonical `tasks.toml`. It no longer runs `tasks render --check`, the render after adopting, or the `/plan-update` drift hand-off.
  - The re-promote line and the Step 6 summary no longer mention seed flows or rendering. The summary now lists the ids left open for `/plan-v2 --from`.
- `claude/skills/backlog-capture/SKILL.md`:
  - The "do not mint" bullet names review stores and plan tasks in place of ledgers and lumina work items.
  - The status vocabulary says `promoted` means claimed by a flow or by outside work.
  - "After the mint" says `--to` names a flow by slug and only `complete` is refused. Work with no flow stays `open` for `/plan-v2 --from <ids>`, and `--adopt` writes its links into `tasks.toml`.
  - The `### Seed flows` subsection is removed.
  - The lumina examples are replaced with the neutral example described in the second deviation.
  - The cheap-in-file mentions are left as they were, for milestone C.

The accept check (`rg` over both files) passes inside the task check.
