Verdict: Add one optional `symbol` to an owner entry, filled from the finishing worker's `[[provides]]` record (tomlctl/src/plan/schema.rs:606) and checked when read, and give planning agents the short `{concern}: {owner}` list; the record cannot say which pages, services, tables or general mechanisms an app has, and a listing made fresh from the tree covers the first three more cheaply.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "tomlctl/src/concern_owners.rs"
line = 34
claim = "The record's six keys hold a file or folder and no symbol; line 510 refuses any other key"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 606
claim = "A worker's provides record already holds symbol, path and use"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 629
claim = "One automatic writer: the owner notes of a done, committed row"

[[source]]
path = "tomlctl/src/review/reconcile.rs"
line = 122
claim = "The other automatic writer: a resolved finding that names an owner"

[[source]]
path = "tomlctl/src/review/anchor.rs"
line = 174
claim = "A whole-word symbol check is already used for review anchors"

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 124
claim = "The worker view prints the owners near a task, by file"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 250
claim = "The planner is told to run a bare owners list, only before writing rows"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 227
claim = "The challenger's prompt; the text after it lets computed signals follow as extra lines"

[[source]]
path = "claude/workflows/plan-investigate.js"
line = 112
claim = "A lens prompt holds the lens, the question and the note path, and no owner record"

[[source]]
path = "claude/agents/plan-challenger.md"
line = 25
claim = "The challenger may not read .claude/flows or docs/flows; the owner record is in neither"

[[source]]
path = ".claude/owners.toml"
claim = "The record measured: 266 entries, 131,060 bytes"
```

## Answer

1. **Name the function.** Add an optional `symbol` (a function, type or heading) beside `owner`. Keep `owner` a bare path, since every path match reads it.
2. **Who fills it.** The worker that finishes the task. It already records symbol, path and use. Matching by path alone settles 62 of 168 entries, so add one optional field to `[[provides]]` naming the concern it answers. Both automatic writers copy the symbol from there; with none, the entry stays as today.
3. **What keeps it right.** Nothing checks an entry today, not even that its file exists. When an entry is printed, look the symbol up as a whole word in its file and fall back to the file alone when it is gone. List the stale ones once, at a flow's close, for the orchestrator to correct. Expect about 3% to go stale in a week and 6 to 19% in four.
4. **Size.** Here, 266 entries print as 19.5 KB (roughly 5,000 tokens) in the short form; symbols add about 6 KB. A private project gained 55 entries (5 KB) over three feature milestones. The bare command prints 153 KB, so every reader needs the short form.
5. **Serving planners.** Put the short-form command in the investigator's body, add the list to the challenger's prompt as a computed signal, and move the planner's read from Write to before Design. This needs no new store or agent.
6. **What an app already has.** Not this record: in the private project no entry has a page, route file or migration as its owner. Listing page files, service modules with their header line, and table names from the migrations took under 10 KB there and cannot go stale.
7. **General mechanisms** show in neither. The planner has to ask, of each new service or table, which existing one has the same shape, and read the code. No record found here answers that.

## Findings

- **Library/API or file**: tomlctl/src/concern_owners.rs:34 `KEYS`
- **Source**: tomlctl/src/concern_owners.rs:34, :510; tomlctl/src/plan/view.rs:925; tomlctl/src/plan/view/usable.rs:124
- **Evidence-grade**: high
- **Finding**: needs-plan: an entry can name only a file or folder; add an optional `symbol` key rather than widening `owner` to `path::symbol`.
- **Details**: `touched` (:92) and `near` (:113) compare `owner` as a path, so a symbol inside it would have to be split off at each. The reader refuses unknown keys (:510), so an older installed tomlctl, or a glimpse built on the older library, fails on a store that holds the new key: reinstall both with the change. A task's `precedent` already accepts `<path>::<symbol>` (tomlctl/src/tasks/precedent.rs), so a planner can carry the name straight into a row.
- **Counter**: If the store must stay readable by older binaries, the name would have to go into the concern's text instead.
- **Impact on plan / report**: S5 is one key, its two writers, and the places that print an owner.

- **Library/API or file**: tomlctl/src/plan/schema.rs:606 `Provides`
- **Source**: script over the 270 task notes of `reuse-before-copy`, its `tasks.toml` and `.claude/owners.toml`
- **Evidence-grade**: high
- **Finding**: The function's name is already written down by the worker, but path matching alone cannot pick the right one often enough.
- **Details**: 129 notes hold 318 provides records. Of the 168 owner entries whose task wrote such a note, 62 have exactly one provides record on the owner file, 55 have two or more and 51 have none. The planner writes `(owns: <concern>)` before the code exists, so it cannot supply the name; the worker can.
- **Counter**: A worker may leave the new field out as it can any optional one; the share filled over the next milestone would show whether asking works.
- **Impact on plan / report**: One optional field in the worker's note block, shared by both worker agents. No new agent or stop.

- **Library/API or file**: tomlctl/src/concern_owners.rs:75 `load`
- **Source**: reading of the module; public Rust symbols at three past commits compared with the working tree, in this repository and a private project
- **Evidence-grade**: high for the missing check, medium for the rates
- **Finding**: No step checks that an owner still exists, and names go stale faster than files.
- **Details**: All 321 entries in the two records name an existing path today, though both records are under a week old. Public symbols still in the same file: 97% in both projects since 2026-12-22; 81% here and 94% there since 2026-12-01; 73% and 94% since 2026-11-01. Most lost names are nowhere else in the crate, so an automatic re-point would seldom work. The whole-word check exists (`symbol_regex`, used at tomlctl/src/review/anchor.rs:174).
- **Counter**: The rates cover all public symbols, not recorded owners, which may be steadier; a word match also passes when the name survives only in a comment.
- **Impact on plan / report**: Check at print time and fall back to the file. No re-pointing machinery.

- **Library/API or file**: claude/skills/plan-engine/references/write-and-prove.md:250
- **Source**: `tomlctl owners list | wc -c` gives 153,621; with `--template '{concern}: {owner}'`, 19,533
- **Evidence-grade**: high
- **Finding**: The planner is told to run the bare list, which prints 153 KB of JSON, most of it `paths`.
- **Details**: In this session, command outputs of 31.7 KB and 40.3 KB were cut to a 2 KB preview with the rest saved to a file, so a planner following the line may see only the first few entries. The `paths` globs are for matching, not reading. `--touching <folder>` narrows the list, and there is no search by word.
- **Counter**: A planner may have added the template unasked, or read the saved file; its transcripts were not checked.
- **Impact on plan / report**: Fix this line whatever else is decided. It is the cheapest gain here.

- **Library/API or file**: claude/workflows/plan-investigate.js:112 `lensPrompt`; claude/skills/plan-engine/references/open-and-challenge.md:227
- **Source**: both files; claude/agents/plan-challenger.md:25; claude/agents/plan-investigator.md
- **Evidence-grade**: high
- **Finding**: Neither the investigators nor the challenger is told of the record, and both can be given it without new machinery.
- **Details**: The investigator has Bash, so one line in its body with the short-form command is enough. The challenger's prompt may carry computed signals as extra lines, and the record is outside the directories it must not read. Leave out `source`, which names flows and tasks. The cost is about 5,000 tokens a reader, so at most 35,000 for six lenses and the challenger.
- **Counter**: If a list of owners makes the challenger keep the present structure more often, its blind draft loses value; only a comparison of drafts would show that.
- **Impact on plan / report**: S7 is text edits. An agent body edit takes effect from the next session.

- **Library/API or file**: .claude/owners.toml, and the same record in a private project
- **Source**: both records read in full or by script; `git ls-files` listings and `CREATE TABLE` names in the private project
- **Evidence-grade**: high for the counts, medium for the conclusion
- **Finding**: The record is a by-product of shared code and fixed copies, not an inventory, so S10 and S11 need another source.
- **Details**: Of the private project's 55 entries, 12 are test helpers, 18 lie in service modules, and none has a page, route file or migration as its owner. A fresh listing there comes to 2.5 KB for pages, 5.3 KB for service modules and 1.8 KB for tables; 17 of 24 pages and 45 of 54 service modules open with a comment saying what they are. For the brief's example of a special case beside a general one, the record names one special case, no service header mentions the mechanism, and the project's glossary describes its instances separately.
- **Counter**: Which files count as a page, service or table depends on the project's framework, so a fixed command would not carry over; the planner has to choose the listing.
- **Impact on plan / report**: Add an instruction to make the three listings before milestones are cut and before later work is detailed, and to name the nearest existing thing for each new one. Store nothing.

Coverage: read in full `usable.rs`, the owners reference, `shared-code.md` and `plan-investigate.js` up to its return; read in part `concern_owners.rs` (all but its tests), the two writers, `write-and-prove.md`, `open-and-challenge.md`, `elaborate.md` and the challenger, investigator and worker bodies. Checks run: size and growth of both records (2 entries on 2026-12-22 to 266 on 2026-12-28 here, most from a flow about removing copies), symbol matching, symbol survival, list sizes. Ruled out: filling the symbol from path matching alone (37%); re-pointing moved symbols automatically (few reappear); a stored map of the app (goes stale, and the tree gives it). Not checked: how often workers used the owners shown to them, which is the worker-view lens. No outside sources were needed.
