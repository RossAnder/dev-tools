# tomlctl — plan milestone reference

The three `plan milestone` verbs that write a flow's milestones into its task store: `plan milestone
add` (a new `[[milestones]]` row), `plan milestone update` (a change to one) and `plan milestone drop`
(one no longer wanted), with the gates,
gate metadata, base-tree declarations, ordering, UI states, deferral and the success criteria each milestone serves. Each
takes the required `--slug` and the write bundle described in [plan.md](plan.md), which also holds
every other `plan` verb. The check classes that read these keys are
[plan-check.md](plan-check.md)'s. A milestone's surfaces are
[plan-surface.md](plan-surface.md)'s. Where the keys sit in
`tasks.toml` is [tasks-store.md](tasks-store.md).

## Contents

- [`plan milestone add`](#plan-milestone-add)
- [`plan milestone update`](#plan-milestone-update)
- [`plan milestone drop`](#plan-milestone-drop)

## `plan milestone add`

Writes one `[[milestones]]` row, with the goal as its `rationale`, which is the id `tasks add
--milestone` validates against. An id already stored is refused. On an audited store `--reason` is required, blank is refused, and the call appends a
`[[changes]]` row with `field = "*"` carrying that reason.

```bash
tomlctl plan milestone add --slug <slug> --id <id> --goal '<text>' [--gate '<command>']... [--external-gate '<command>']... [--gate-probe '<gate> :: <probe>']... [--gate-rerun '<gate> :: <template>']... [--gate-lock '<gate> :: <path>']... [--base-link <path>]... [--base-copy <path>]... [--base-overlay <path>]... [--base-cleanup '<command>'] [--baseline-gate '<command>']... [--ui yes|no] [--after <id>]... [--before <id>] [--ui-state <name>]... [--ui-control <name>]... [--ui-describe '<name> :: <text>']... [--serves <ids>] [--support '<text>'] [--defer --reason '<text>']
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--id` | id | The milestone's id, trimmed: an ASCII letter or digit followed by ASCII letters, digits and `-`. Anything else, such as `v1.2`, `a_b`, a leading `-` or a blank value, is refused with `kind=validation`. | required |
| `--goal` | text | What the milestone delivers. | required |
| `--gate` | command, repeatable | Command that must pass at the milestone's drain. | none |
| `--external-gate` | command, repeatable | A gate whose effect reaches outside the working tree, such as a deploy or an install. Appended to `gates` after the `--gate` commands, in the order given, and recorded in `external_gates`; a command given both as `--gate` and `--external-gate` is stored once, marked. [`plan emit gate-list`](plan-engine.md#plan-emit-gate-list) prints marked commands under `held`. | none |
| `--gate-probe` | `<gate> :: <probe>`, repeatable | Stores a [gate probe](plan-probes.md#gate-probes), split at the first ` :: `. `<gate>` must equal one of the milestone's gates; no separator, an empty side, or a probe equal to its gate is refused. | none |
| `--gate-rerun` | `<gate> :: <template>`, repeatable | Stores in `gate_reruns` the command that reruns only the named failed tests of `<gate>`, split at the first ` :: `. The template takes the placeholders [`gate rerun`](gate.md#gate-rerun) lists. `<gate>` must equal one of the milestone's gates, as `--gate-probe` requires; no separator, an empty side, or a second template for the same gate is refused. | none |
| `--gate-lock` | `<gate> :: <path>`, repeatable | Stores in `gate_locks` a repo-relative lock file `<gate>` takes, which `tomlctl gate reap` may remove once its recorded holder is dead. `<gate>` must equal one of the milestone's gates; an absolute path, one with a `..` part, or a pair given twice is refused. A gate may take several locks: give one pair per lock, and `plan emit gate-list` prints them all, in this order, as that gate's `locks`. | none |
| `--base-link` | path, repeatable | Stores in `base_links` a repo-relative directory, such as `node_modules`, that the base tree links from the main tree instead of installing. An absolute path, one with a `..` part, the repository itself, written `.` or `./`, or one given twice is refused. A path `git ls-files` shows tracked files under, in the repository the verb runs in, is refused with `kind=validation` naming `--base-overlay`, since the base tree's checkout already holds it; outside a git work tree that check is skipped. | none |
| `--base-copy` | path, repeatable | Stores in `base_copies` a repo-relative untracked or ignored file, such as `.env`, that the base tree copies from the main tree, under the `--base-link` path rule. | none |
| `--base-overlay` | path, repeatable | Stores in `base_overlays` a repo-relative directory whose git-ignored files the base tree takes from the main tree, for a folder that also holds tracked files, under the `--base-link` path rule. | none |
| `--base-cleanup` | command | Stores in `base_cleanup` the command run after a base rerun to clean up what it left behind, trimmed; an empty value stores nothing. | none |
| `--baseline-gate` | command, repeatable | A gate proved by running it on the unchanged tree before approval, stored in `baseline_gates`. It must equal one of the milestone's gates, or the call is refused. `plan check` reports `plan/baseline-gate-unproved` until a proof stands for it. | none |
| `--ui` | `yes` \| `no` | The milestone's UI call, `yes` when it adds or reshapes a UI surface. A `yes` milestone with no `--ui-state` is reported as `plan/ui-capture-missing`. | unset |
| `--after` | id, repeatable | An earlier milestone this one must run after, stored as `after`. It must name a milestone stored before this one, or `plan check` reports `plan/milestone-after-unknown` or `plan/milestone-after-forward`. | none |
| `--before` | id | A stored milestone this one must run before. The new `[[milestones]]` row is stored directly ahead of it, so each `--after` must name a milestone stored before it, and the new id is appended to its `after` list, which [`plan emit schedule`](plan-engine.md#plan-emit-schedule) then honours. Refused with `kind=validation` when the id names no stored milestone, names the milestone being added, names a dropped milestone, or names a milestone with rows that are all `done` with a `commit` stamp. On an audited store the `after` edit gets its own `[[changes]]` row, `ref = "milestone:<id>"` and `field = "after"`, carrying the call's `--reason`. | none |
| `--ui-state` | name, repeatable | A capture state the milestone's visual pass judges, stored in `ui_states`. A name is lowercase letters, digits and `-`, starting with a letter or digit, at most 64 characters; a malformed or repeated name is refused. | none |
| `--ui-control` | name, repeatable | A planted-defect state the inspector must fail, stored in `ui_controls`, under the same name rule. A name that is also a `--ui-state` is refused. | none |
| `--ui-describe` | `<name> :: <text>`, repeatable | What the state or control `<name>` shows, with its route and fixture, stored in `ui_describe` and split at the first ` :: `. A control's text is written like a clean state's. A later value for the same name replaces the earlier one; a malformed name or an empty text is refused. A name in neither list is stored and reported as `plan/ui-describe-unknown`. | none |
| `--serves` | ids, comma-separated | The brief's success criteria the milestone works towards, such as `S1,S3`, stored as `serves`. Each id is `S` and a number and is given once; any other value, or a repeat, is refused with `kind=validation`. `plan check` reports `plan/serves-unknown` for an id no Success criteria bullet opens with. | none |
| `--support` | text | What kind of support work the milestone is, in one line, when it serves no criterion directly; stored as `support`. A milestone with neither `serves` nor `support` is reported as `plan/milestone-unserved`, a warning the user settles. | none |
| `--defer` | — | Sets `elaboration = "deferred"`, so the milestone's tasks are elaborated just before it runs. Needs `--reason`. | `upfront` |
| `--reason` | text | Why it is deferred, and why it was added on an audited store, which requires it. | `""` |

Prints `{"ok":true,"id":"A"}`.

## `plan milestone update`

Changes a milestone stored in `[[milestones]]`. An unknown id is `kind=not_found`, and a call changing none of goal, gates, gate probes, gate metadata,
after, UI states, controls or descriptions, serves, support, deferral or elaboration is refused, as is any change to a dropped milestone. On an audited store it needs
`--reason`, and appends one `[[changes]]` row per changed field with `ref = "milestone:<id>"`,
`field` being `goal` or the stored key the flag sets, such as `base_overlays` or `defer_reason`. A
list field's `old` and `new` are compact JSON, such as `["a","b"]`. `--ui-state`, `--ui-control` and
`--ui-describe` are refused on a milestone holding [surfaces](plan-surface.md#a-surface).

```bash
tomlctl plan milestone update --slug <slug> --id <id> [--goal '<text>'] [--gate '<command>']... [--external-gate '<command>']... [--clear-gate] [--gate-probe '<gate> :: <probe>']... [--gate-rerun '<gate> :: <template>']... [--gate-lock '<gate> :: <path>']... [--base-link <path>]... [--base-copy <path>]... [--base-overlay <path>]... [--base-cleanup '<command>'] [--baseline-gate '<command>']... [--baseline-proof '<gate> :: <verdict>']... [--ui yes|no] [--after <id>]... [--clear-after] [--ui-state <name>]... [--ui-control <name>]... [--ui-describe '<name> :: <text>']... [--clear-ui] [--serves <ids>] [--support '<text>'] [--defer] [--elaborated] [--reason '<text>']
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--id` | id | The milestone's id. | required |
| `--goal` | text | Replaces the goal, stored as the milestone row's `rationale`; this flag is how that rationale is edited. | keeps it |
| `--gate` | command, repeatable | Replaces the whole gate list and the whole `external_gates` list with what this call gives, so `--gate` alone leaves no gate marked. Without `--external-gate`, refused with `kind=validation` when a stored external gate is not among the commands given, naming each as an `--external-gate` to repeat; a command given here that was external is kept, unmarked. | keeps it |
| `--external-gate` | command, repeatable | A gate marked external, stored as on `plan milestone add`. With or without `--gate`, replaces the whole gate list and the whole `external_gates` list. Without `--gate`, refused with `kind=validation` when a stored unmarked gate is not among the commands given, naming each as a `--gate` to repeat. To change one kind of gate, restate the other kind beside it. | keeps it |
| `--clear-gate` | — | Empties the gate list and `external_gates`; `plan check` then reports `plan/milestone-no-gate`. Refused with `kind=validation` alongside `--gate` or `--external-gate`. | keeps it |
| `--gate-probe` | `<gate> :: <probe>`, repeatable | Replaces the whole probe list, checked against the gates this call leaves; a pair already stored keeps its verdict. | keeps it |
| `--gate-rerun` | `<gate> :: <template>`, repeatable | Replaces the whole `gate_reruns` list, each entry checked against the gates this call leaves, under the rules of `plan milestone add`. | keeps it |
| `--gate-lock` | `<gate> :: <path>`, repeatable | Replaces the whole `gate_locks` list, each entry checked against the gates this call leaves. | keeps it |
| `--base-link` | path, repeatable | Replaces the whole `base_links` list, under the tracked-path refusal of `plan milestone add`. | keeps it |
| `--base-copy` | path, repeatable | Replaces the whole `base_copies` list. | keeps it |
| `--base-overlay` | path, repeatable | Replaces the whole `base_overlays` list. | keeps it |
| `--base-cleanup` | command | Replaces `base_cleanup`; an empty value clears it. | keeps it |
| `--baseline-gate` | command, repeatable | Replaces the whole `baseline_gates` list, each entry checked against the gates this call leaves. | keeps it |
| `--baseline-proof` | `<gate> :: <verdict>`, repeatable | Records the verdict of a baseline gate's proof run on the unchanged tree, split at the first ` :: `, upserted by gate. The verdict is `pass`, `fail`, or `null-control :: <task id>` (the whole value `<gate> :: null-control :: <task id>`), which names a task of the milestone holding an accept entry. A gate that is no baseline gate of the milestone is refused. A `fail` proof stands for `plan check` only once a user-stated or confirmed decision names the gate's command. | keeps them |
| `--ui` | `yes` \| `no` | Sets the milestone's UI call, as on `plan milestone add`. | keeps it |
| `--after` | id, repeatable | Replaces the whole `after` list with the ids given, each a milestone stored before this one. | keeps it |
| `--clear-after` | — | Empties the `after` list. Refused with `kind=validation` alongside `--after`. | keeps it |
| `--ui-state` | name, repeatable | Replaces the whole `ui_states` list, under the name rule of `plan milestone add`, and drops from `ui_describe` each name the call leaves in neither list. | keeps it |
| `--ui-control` | name, repeatable | Replaces the whole `ui_controls` list, with the same pruning of `ui_describe`. A name that is also a state the call leaves is refused. | keeps it |
| `--ui-describe` | `<name> :: <text>`, repeatable | Sets the description of `<name>` in `ui_describe`, under the rules of `plan milestone add`, after a replaced list's pruning; the names not given keep theirs. | keeps it |
| `--clear-ui` | — | Empties both lists and `ui_describe`. Refused alongside `--ui-state`, `--ui-control` or `--ui-describe`. | keeps them |
| `--serves` | ids, comma-separated | Replaces the whole `serves` list, under the id rule of `plan milestone add`; an empty value clears it. | keeps it |
| `--support` | text | Replaces `support`; an empty value clears it. | keeps it |
| `--defer` | — | Sets `elaboration = "deferred"` and `defer_reason`. Needs `--reason`. No flag moves a milestone back to `upfront`. | keeps it |
| `--elaborated` | — | Sets `elaboration = "elaborated"` on a milestone currently `deferred`, keeping `defer_reason`. Needs `--reason`. Refused on an `upfront` or already `elaborated` milestone, and alongside `--defer`. | keeps it |
| `--reason` | text | Why it is deferred or elaborated, and why it changed on an audited store. | `""` |

Prints `{"ok":true,"id":"A"}`.

## `plan milestone drop`

Takes a milestone the user no longer wants out of the flow in one write. Its rows are removed, none of which a worker may have held, and its `[[milestones]]` row stays with `elaboration = "dropped"`, so the id is never reused and the goal and the reason stay readable. The row keeps the removed task ids as `dropped_rows` and their files as `dropped_files`, which is how `plan check` tells a record that named them from one naming work that never existed. Refused with `kind=validation` when `--reason` is blank, the milestone is already dropped, a worker has held one of its rows, or a row of another milestone needs, couples to or has an `after:` premise on one of its rows (the error names each, so re-point them first), and `kind=not_found` for an unknown id. On an audited store each changed field gets a `[[changes]]` row carrying the reason. Each milestone whose `after` names the dropped one gains, in its place, the milestones the dropped one waited on that are stored before it, with a `[[changes]]` row each on an audited store.

```bash
tomlctl plan milestone drop --slug <slug> --id <id> --reason '<text>'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--id` | id | The milestone to drop. | required |
| `--reason` | text | Why it is no longer wanted, kept on the milestone as `drop_reason`. | required |

The same call then reopens each backlog item a removed row was to close, with `--reason` as its rationale. An item that another row of the flow still closes, that is promoted to another flow, or that is no longer `promoted` stays as it is. The drop stands when the backlog cannot be written: the call still exits 0 and names the items under `warnings`, to reopen with [`backlog triage --reopen`](backlog.md#backlog-triage) once the backlog is repaired.

Prints `{ok, id, dropped_rows, dropped_files, backlog, reopened, plan_refs, warnings}`: `backlog` lists the backlog items the removed rows were to close, `reopened` those of them this call reopened, and `plan_refs` each plan record (`task`, `kind`, `id`, `field`) that still names a removed row, for the orchestrator to correct. `warnings` is empty unless the backlog could not be written, and then holds one `{kind: "backlog", ids, reason}` with the items that stay claimed, or every item the call meant to reopen when the backlog cannot be read.
