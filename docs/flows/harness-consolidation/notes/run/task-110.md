Status: done — glimpse's docs describe the four surfaces, milestones and the current watcher; statusline's names no lumina

```toml run-note
files_touched = ["glimpse/README.md", "glimpse/CLAUDE.md", "glimpse/Cargo.toml", "statusline/CLAUDE.md"]

[[deviations]]
what = "also corrected stale claims the detail does not list: Windows watch behaviour, who tracks inputs.toml and agents.toml, the effort mark, the latest-status-event header row and the agent chip on item rows"
why = "the action asks for docs that match the glimpse that exists, and each was checked false against the source; leaving them would have kept the section wrong"
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/theme.rs"
summary = "the theme tokens severity_critical, severity_warning, severity_suggestion and effort_warning style nothing outside theme.rs and theme/sets.rs"
why = "they are accepted and documented but changing them has no visible effect"

[[tangential]]
kind = "debt"
area = "glimpse/src/config.rs"
summary = "the item columns category and effort are accepted and offered by the column picker, but no backlog row fills them"
why = "a user can tick a column that never shows; the ItemColumn doc comments also still describe findings"

[[tangential]]
kind = "bug"
area = "glimpse/src/view/legend.rs"
summary = "the legend's Items section shows a chip for a running agent whose dispatch names the item, which item rows no longer draw"
why = "the legend explains a mark that cannot appear; items.rs row_marks draws only the saving and pending-input marks"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 110"
result = "pass"

[[sources]]
url = ""
query = "notify 9.0.0 src/windows.rs, read in the local cargo registry"
claim = "notify 9.0.0's Windows backend waits without a timeout when idle, delivers an Err when a watch fails to read or rearm, and delivers a rescan event when notifications were lost"
how_verified = "read the server loop, completion_rescan_event and handle_event in the crate source; Cargo.lock pins 9.0.0; not run on Windows"
fetched_at = 2026-12-15
version = "9.0.0"
```

## What changed

- `glimpse/README.md`: the surfaces are Tasks, Backlog, Inbox and Plan on `1` to `4`. The
  review, optimise and plan-review ledgers, their flow-less directories, `--ledger`, the
  classify form and the per-ledger status moves are gone. Tab counts, the compact labels, the
  row example, the group and sort orders, the status glyphs and the key table follow the
  source. Checkpoint is milestone, the theme key included. The live-view section names the
  three snapshot files and the `docs/flows` watch.
- `glimpse/CLAUDE.md`: the same terms in the opening, write-model and structure paragraphs.
  The watcher gotchas no longer mention ledger directories, `Wake::NewScope` or per-file
  ledger wakes, and say how a late `docs/flows` is picked up.
- `glimpse/Cargo.toml`: the description says milestones.
- `statusline/CLAUDE.md`: sibling of `tomlctl` only.

The README said Windows never reports a dead watch and that the backend wakes ten times a
second. Both described notify 8.2; the lockfile pins 9.0.0, whose source contradicts them, so
the claims were removed. It also called `inputs.toml` and `agents.toml` gitignored; that is
each clone's `tomlctl flow tracking` choice, and the README now says so.

The README quotes the Plan surface's empty line as `this flow has no plan store`. When this
was written `glimpse/src/plan_state.rs` still held the old string, which another task changes.
