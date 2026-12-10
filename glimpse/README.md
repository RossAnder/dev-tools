# glimpse

A live terminal view of a flow's task graph, checkpoints and running agents, of
its review, optimise, plan-review and backlog items, and of an Inbox of your input
records and agents' questions, meant to sit in a herdr pane beside the Claude Code
session running `/implement`. Everything it draws comes from the flow's files, the
repo's ledgers and `.claude/inputs.toml`, read through tomlctl's own code compiled
into glimpse, plus the transcript tail of the agent you are looking at.

glimpse writes two things and nothing else (see [Writing](#writing)):

- **Control fields**, through forms: status dispositions with their companion
  text, review/optimise severity, effort and category, and backlog `tier` and
  focus-queue `focus`. Each write is
  compare-and-set guarded on the values glimpse showed, so one that changed
  underneath is skipped and reported, never overwritten.
- **Input records** in the git-ignored `.claude/inputs.toml`: new-item captures,
  requests, notes and answers to agent questions, which agents act on.

It never writes item content and never bumps a review, optimise or plan-review
ledger's `last_updated`.

## Install

From the repo root (a running glimpse is moved aside, not a blocker; restart it to
pick up the new build):

```
cargo xtask install tomlctl glimpse
glimpse setup --dry-run
glimpse setup
```

glimpse never runs the `tomlctl` binary: it builds snapshots, lists flows, reads
and writes ledgers and input records, and records hook events with a copy of
tomlctl's code linked in at build time. That
copy changes only when glimpse is rebuilt, so rerun `cargo xtask install glimpse`
whenever tomlctl changes, not just `cargo xtask install tomlctl`.

`glimpse setup` makes up to three edits, each only if it is not already there, and prints
what it did. `--dry-run` prints the same report and writes nothing.

- **Claude Code hooks** in `<claude dir>/settings.json` (`$CLAUDE_CONFIG_DIR`,
  else `~/.claude`): one matcher-less group each for `SubagentStart`,
  `SubagentStop` and `TeammateIdle`, in exec form and async:

  ```json
  { "hooks": [{ "type": "command", "command": "<path to glimpse>", "args": ["hook"], "async": true }] }
  ```

  An event that already has a hook whose command names glimpse and mentions
  `hook` is left alone.
- **Codex hooks** in `<CODEX_HOME>/hooks.json` (`$CODEX_HOME`, else `~/.codex`),
  only when that directory exists; otherwise setup reports `codex not found,
  skipped`. `SubagentStart` and `SubagentStop` only, since Codex has no teammates.
  Codex has no exec form and runs every hook through the session shell, so the
  entry is the async command line `<path to glimpse> hook --harness codex`, and
  setup refuses a glimpse path that would need quoting. An event already carrying
  a glimpse hook, in `hooks.json` or under `[hooks]` in `config.toml`, is left alone.
- **A herdr keybinding**, `prefix+alt+g`, appended to herdr's `config.toml` as a
  `[[keys.command]]` popup that runs `glimpse ensure-pane --focus`. It is skipped
  if the file mentions glimpse anywhere, and refused if appending it would break a
  file that parsed before. herdr's config is found the way herdr finds it:
  `$HERDR_CONFIG_PATH`, then `$XDG_CONFIG_HOME/herdr`, then `%APPDATA%\herdr` on
  Windows, then `~/.config/herdr`. After writing it, setup runs
  `herdr server reload-config`.

Each changed file is first copied to `<file>.bak-glimpse-<unix-ts>` and then
replaced atomically. Claude Code normally picks up hook edits in running
sessions; restart it only if the hooks do not fire. Codex runs a new hook only
once it is trusted: accept glimpse's hooks in the review Codex shows at its next
start.

## Usage

```
glimpse [--slug S] [--view V] [--orientation O] [--surface U] [--theme T]
                                                  open the live view
glimpse --once [--size WxH] [--snapshot FILE] [--select ID] [--ledger FILE]
               [--group F] [--sort F] [--closed]  render one frame as plain text
glimpse hook [--harness H]                        handle one hook payload on stdin
glimpse ensure-pane [--slug S] [--focus]          open or reuse this tab's glimpse pane
glimpse setup [--dry-run]                         install the hooks and keybinding
```

`glimpse --help` is the full reference. Without `--slug` glimpse opens the flow
whose `tasks.toml` changed most recently and keeps following whichever flow
changes next. Exit status is 0 on success, 1 on a runtime failure and 2 on a usage
error; `hook` always exits 0, logging even a usage error. `--harness` is
`claude-code` (the default) or `codex`. `--surface` is `tasks`, `review`,
`optimise`, `plan-review`, `backlog`, `inbox` or `plan`, the surface to open on; without
it glimpse opens on the one it was left on. `--theme` is `kanso-zen`,
`kanso-pearl`, `eggshell`, `ansi` or `mono`, the colour set to start in (see [Theme](#theme)).

`--once` renders through ratatui's test backend with no terminal and no escape
sequences, at 120x40 unless `--size` says otherwise. With `--snapshot` it draws a
saved `tasks snapshot` document instead of reading the flow's files. With
`--ledger` it shows that review, optimise, plan-review or backlog ledger file on
its surface; without `--snapshot` or `--slug` the task graph is left empty.
`--group`, `--sort` and `--closed` set the item surface's grouping, sort and
closed rows as the `g`, `S` and `c` keys would; a value the surface does not offer
is a runtime error.

## Surfaces

Seven surfaces, switched with `1`–`7`: **Tasks** (the task graph, in the views
below), **Review**, **Optimise**, **Plan-review**, **Backlog**, **Inbox** and
**Plan**. The four item surfaces list the viewed flow's `review-ledger.toml`,
`optimise-findings.toml` and `plan-review-findings.toml`, and the repo's
`.claude/backlog.toml`, and follow them live. Inbox lists `.claude/inputs.toml`
(see [Inbox](#inbox)). Plan lists a v2 flow's records (see [Plan](#plan)).

The header's second row holds the surface tabs, the current one flooded in the
accent colour: ` Tasks   Review 12 +3   Optimise 4   Plan-review   Backlog 6   Inbox 2?`.
Click a tab to switch to it. Each count is the surface's open items; a surface with
no ledger file shows no count and its tab is faded. Inbox counts the
questions waiting on an answer, marked `?` when there are any. `+N` counts the items
that appeared or changed status since you last had that surface on screen, and
clears when you switch to it; glimpse never switches surface by itself. A compact
header folds the tabs into its one row by initial, as `R12+3 O4 P B6 I2?`. Below
the tabs a row shows a source error or config warning when there is one, else, in a
pane at least 30 rows tall, the flow's latest status event; a compact header adds
only the error or warning.

An item surface opens with a facet row, `group severity · sort id · closed hidden`,
then a header row naming the columns, the sorted one marked `▲` or `▼`, then one
row per item:

```
▸● ○ R12 warning correctness small Lock held across await…  ↻ ✉ ID src/a.rs:12
```

cursor, mark, status glyph, id, severity (the kind, on Backlog), category, effort
and summary, then the saving mark, the pending-input mark, the chip of a running
agent whose dispatch names the item, and the item's `file:line` (its heading or
area where it has no file) in a column of its own, aligned down the list. A long
path keeps its end, as `…apply-pipeline/SKILL.md`; the column narrows, then drops,
before the summary falls under 20 cells. `item_columns` picks which columns show
and their order, and `C` changes them and the choice is saved: previously chosen columns
keep their order and newly ticked ones go on the end. `✉` means an
input record not yet handled names the item, in the `input_new` colour while the
newest such record is `new` and `input_acknowledged` once an agent has read it;
the item's details list those records under **Inputs**. The status glyph is `○` open, `⏸`
deferred or promoted, `✓` fixed, applied, merged, resolved or verified-clean, and
`✗` wontfix, wontapply, discarded or dismissed. An item that appears or changes
status flashes, and the cursor stays where it was.

`j`/`k` move the cursor and `Enter` opens the item's details. `Space` marks the
cursor row and moves on, `V` marks every visible row, and `Esc` clears the marks
before it closes anything. `g` cycles the grouping, each group under a
`▾ <label> (n)` header: none, severity, category, effort, file and status on
Review and Optimise; none, severity, category and status on Plan-review; none,
kind, area, tags, origin, flow, tier and status on Backlog. `S` cycles the sort: id, severity, effort,
newest, status, category, summary and area on Review and Optimise; the same less
effort on Plan-review; id, newest, last-seen, seen-count, closed, kind, status, tier,
focus, summary and area on Backlog. On Backlog, queued open and promoted rows are
pinned in queue order under a `focus` header above every group and sort. `D`
flips the direction. A click on a column header sorts by that column ascending,
a second click descending, a third returns to id ascending; the status glyph's
column has a blank title but sorts by status all the same. `c` shows or
hides the closed (done and declined) items. `/`
opens a search prompt in the facet row that narrows the list as you type. The query
splits on whitespace and every word must appear, without regard to case, in the id,
summary, file, section or area, description or context, a tag, the kind, origin or
flow. A query that reads as an id (`B-…`, a finding id such as `R12`, or four or more
hex digits) also finds closed rows whose id holds it, while `c` hides them. `Enter`
on a query that starts exactly one row's id, or the part after its `-`, closed rows
included, puts the earlier filter back and opens that row, which `Backspace` returns
from; otherwise `Enter` keeps the filter, saying how many ids it starts when more
than one. `Esc` restores the filter from before. The surface, each surface's grouping, sort and
direction, and the columns are saved on exit with the other layout choices (see
[Views and keys](#views-and-keys)).

The flow selector (`s`) also lists flows that hold a ledger but no `tasks.toml`,
marked `no tasks`; picking one shows its ledgers on the item surfaces. After a
separator come the flow-less ledgers, `.claude/reviews/<scope>.toml`,
`.claude/optimise-findings/<scope>.toml` and
`.claude/plan-review-findings/<scope>.toml`, as `review: <scope>`,
`optimise: <scope>` and `plan-review: <scope>`. Picking one shows it on its
surface in place of the flow's ledger of that kind and turns auto-flow off.

## Writing

Actions on an item surface take the marked rows, or the cursor row when none is
marked:

- `m` opens the action menu: the status moves glimpse offers, limited to those
  every target shares, then a form for the move's companion text. Declining a
  `critical` item (wontfix, wontapply, discarded or dismissed) asks first.

  | Ledger | Moves |
  |---|---|
  | Review | open → deferred, wontfix or verified-clean; deferred → open |
  | Optimise | open → deferred or wontapply; deferred → open |
  | Plan-review | open → discarded |
  | Backlog | open → dismissed or resolved; dismissed or resolved → open |

  `fixed`, `applied` and `merged` stay with the apply flows and the plan merge.
- `e` (Review and Optimise only) opens the classify form: severity, effort and
  category, prefilled with the value every target shares, else `(unchanged)`.
  Category also takes a value of your own through `other…`. On Backlog it sets
  the tier: `lite`, `deep`, `human` or `none`.
- `P`, `<`, `>` (Backlog) edit the focus queue: `P` adds the targets at the
  bottom, or removes them when all are queued; `<` / `>` move the cursor row.
- `r` files a request or note on the targets as an input record.
- `n` files a capture, a new backlog item in your words with an optional kind
  hint, area and note, from any surface.
- `u` undoes glimpse's own last write: it puts back exactly the fields that write
  changed, only where they still hold what glimpse wrote, and reports any it skips
  as changed since. An input record is undone by withdrawing it.

An open form takes every key first, so `j` or `q` typed into a field never moves
or quits; `Ctrl+C` still quits. `Tab` / `Shift+Tab` move between fields. `Enter`
opens or confirms a dropdown, otherwise submits once the required fields are
filled. `Esc` closes an open dropdown, otherwise cancels. `j`/`k` or the arrows
move inside a dropdown or checklist, and `Space` ticks a checklist option.

A submitted write marks its rows `↻` and the rows change only when the ledger's
next read shows the change; nothing is updated ahead of the file. A value that
changed since glimpse showed it is skipped, never overwritten, and the footer
names the skipped ids, as it does any error. A write is refused with
`root mismatch` when tomlctl's repo root differs from glimpse's, since the two
must agree on the lock directory. Item content, ids and every backlog field but
its triage status, `tier` and `focus` are left to agents.

## Inbox

The Inbox opens with what waits on you, under `▾ needs you (n)`: the viewed v2
flow's parked tasks, its open handovers, and the entries of its latest report that
need a person. `Enter` on one opens the record it names; these rows are read-only
and take no write. The Inbox then lists `.claude/inputs.toml`, under a facet row such as
`2 unanswered · closed hidden`. Questions awaiting your answer come next, under
`▾ questions (n)`, each marked `?` with its author, target, prompt and options.
The other records follow grouped by status: `●` new, `◐` acknowledged, `✓`
handled (with the handling agent's note after `→`) and `✗` withdrawn. `c` shows or
hides the handled and withdrawn ones. The header row names the Inbox's own columns,
id, kind, status and text; a click sorts by one as on an item surface, and `D` flips
the direction. `S` and `g` do nothing here.

`Enter` on a question opens its answer form, a pick from its options or free text
as the question asks; on any other record it opens details. `w` withdraws the
record under the cursor, after a confirmation, when it is your own and still
`new`. The store's schema, lifecycle and which carrier consumes which record are
the [`flow-contract-user-inputs`](../claude/skills/flow-contract-user-inputs/SKILL.md)
skill's.

## Plan

The Plan surface lists a v2 flow's records, read-only, in eleven sections, each
drawn as `▾ decisions (2)` and then its rows, or `none`:

- **brief**: the plan's brief.
- **decisions**: the decisions, with their reversibility and who made them.
- **contracts**: the contracts tasks are bound by.
- **handovers**: the steps left to a person, open ones first.
- **milestones**: each milestone and where its tasks stand.
- **timeline**: the run's recorded runs and gate rounds.
- **notes**: the flow's authored files, with each research note's source references.
- **changes**: the change trail of the plan's records.
- **departures**: where the run departed from the plan.
- **cost**: a total row counting each agent once, then time and tokens by milestone,
  by executor and for other agents, from the agents' records. The milestone and the
  executor rows each divide the same worker time, so they are not summed with each
  other. A worker's tokens divide among its segments by their durations. The token
  figure is fresh input, cache writes and output; cache reads, which re-read context
  already paid for at about a tenth of the input price, are shown apart as `cache`
  where the row has room, beside `in` (fresh input and cache writes) and `out`.
- **health**: the plan's probe and gate checks.

`Tab` and `Shift+Tab` move the cursor between sections here, not between views.
`Enter` opens a row's details, which show the whole record. A flow with no plan store
shows one line saying so. A v2 task's details on the Tasks surface also show its
spec, change trail and attempts.

### Following links and reading documents

Details list the records they relate to as links. `b` opens the links list; `j`/`k`
or a click choose a row and `Enter` follows it. Following a task, note, source,
commit or finding shows it in the details panel, a source with its cited line
marked and a note or other authored file as rendered markdown; a URL link copies the
address. `Backspace` returns to where the last followed link left, and `Esc` closes
the document. A cited source is shown as its author saw it, from the commit the note
recorded, or from the working tree when none was recorded, and the panel says which.

## Views and keys

Three views, cycled with `Tab` and `Shift+Tab`:

- **layers** (the default): tasks grouped by their Kahn layer, with a checkpoint
  row after the layer that completes each checkpoint. With a selection, each row is
  marked by its relation to it (`↑` needs, `↓` dependent, `⇡`/`⇣` coupling, `≈`
  shares a file) and unrelated rows are faded, all but their status mark.
- **ego**, the traversal view: the selected task in a centre card, what it waits on
  to one side and what waits on it to the other. Coupling edges are dashed. It is
  drawn from the top of the pane across its full width. Spare rows go first to a
  few rows of the task's action in the card, then to a `2 hops` list of what lies
  one step further out on each side, then (at comfortable density) back to the
  card, which shows the action's markdown lists and then its files. Horizontally
  the card takes whatever width the side columns leave.
- **diagram**: the layered graph drawn as nodes joined by routed edges, coupling
  edges dashed. A needs edge that another path of needs edges already implies is
  left out of the layout, which keeps wide graphs compact; `i` lays them out too,
  and details marks them `implied` under Needs. Tasks sharing a file with the
  selection are underlined. See [Diagram focus, zoom and fit](#diagram-focus-zoom-and-fit).

Shapes are judged in pixels, not cells: a cell is about twice as tall as it is
wide, by a factor that depends on the font. glimpse asks the terminal for its pixel
size and, when it gets no answer (most Windows terminals give none), uses
`cell_aspect`. Set that to your font's cell height over its width — about 2.5 for
Iosevka, 2.1 for Cascadia Mono — if the automatic choices below look wrong.

Each view lays its layers down the screen (vertical) or across it (horizontal).
`auto` picks horizontal when the view's width over its height, in pixels, is at
least `orientation_threshold`.

**Density** decides how the body is shared. *Comfortable* docks the details and
activity panels beside a landscape body and below a portrait one; `panel_split`
pins either side and `|` flips it. The switch point
is `panel_split_threshold`, with a margin either side so a pane resized near it
does not flicker. Drag the panel's near border with the mouse to resize it, or use
`[` and `]`; a press a cell either side of the border grabs it too. Comfortable
density leaves a blank column left of the body. *Compact* gives the view the whole body and
opens the panels as a centred modal over it, with a one-row header. `auto`, the
default, is compact while the terminal is narrower than `compact_below` columns;
`d` pins it either way and shows the choice in the footer for a moment.

Moving in the traversal view follows the arrows. Moving *across* (toward needs or
dependents) selects that side's first entry, and the card recentres on it. Moving
*along* then walks the rest of the side you just entered, and moving back across
returns to the task you came from, one crossing at a time. Before any crossing,
moving along walks the selected task's layer. The card's bottom border says which
one along walks: `layer 2 · 1/3`, or `needs of 7 · 2/2`. Selecting a task any other
way (a click, follow, or a move in another view) forgets the crossings.

In the horizontal layers view each column is as wide as the longest task cell,
within `column_max`, and only the layers that fit are drawn, scrolling to follow
the selection. `‹` and `›` on the top row mark layers off-screen to either side.

The layers view leads with what comes next: with follow on, the selection sits a
third of the way in, so twice as much of the list after it shows as before it; a
manual move scrolls only once the selection comes within a couple of rows of the
top or a third of the view from the bottom. A task's effort mark (`S`/`M`/`L`)
turns `warning` when its record holds a deviation, deferral, retry, escalation or
timed-out check, and `danger` when it failed.

A pending task's status glyph says where it stands against the frontier wherever
the task is drawn: the layers view, the ego view's labels, chips and card, the
details panel and the diagram's one-glyph zoom; every other status keeps its own
glyph. In the diagram's `[id]` and `[id title]` zooms the frontier shows as the
label's colour only. The details panel also names the state in words
(`▷ pending · ready`) and, under that line, says what keeps the task back: the file
and the task holding it for held, the blocking tasks for blocked (the stalled task
upstream when the frontier names one, else the needs not yet done), and the
running milestone for waiting.

| Mark | State | Meaning |
|---|---|---|
| `▷` | ready | dispatchable now |
| `□` | held | ready, but a running task holds one of its files |
| `○` | blocked | a need is not done yet |
| `◷` | waiting | ready or held, while an open `implement:<id>` run is executing another milestone; with no open run nothing waits |

**Paging.** `PgUp`, `PgDn`, `Home` and `End` act on whatever has focus, the first
of these that applies: the theme picker's cursor; the open legend; the flow
selector's cursor, a drawn page at a time; details that cover the body
(full-screen, or the compact modal); the cursor of an item surface or the Inbox;
on Tasks, `Home` and `End` select the first and last task by (layer, id) and `PgUp`
and `PgDn` pan the layers or diagram view a page, as the wheel does. A docked
details panel scrolls with `J`/`K`, a row at a time, and with `Shift+PgUp`,
`Shift+PgDn`, `Shift+Home` and `Shift+End`. In a form the paging keys move inside a
dropdown or checklist.

ghostty on Linux and Windows binds `Shift+PgUp`, `Shift+PgDn`, `Shift+Home` and
`Shift+End` to its own scrollback, so they never reach glimpse there. `J`/`K` still
work, or free the keys in ghostty's config:

```
keybind = shift+page_up=unbind
keybind = shift+page_down=unbind
keybind = shift+home=unbind
keybind = shift+end=unbind
```

The legend's `Keys` section lists the same keys.

| Key | Action |
|---|---|
| `h` `j` `k` `l` / arrows | move the selection; this turns follow off |
| `Tab` / `Shift+Tab` | next / previous view |
| `Enter` | details panel, then full-screen details, then close; compact opens and closes a modal |
| `PgUp` / `PgDn` | page the focused list, the legend or full-screen details (see Paging) |
| `Home` / `End` | first / last row or task |
| `J` / `K` | scroll the details panel, or the open legend, a row down / up |
| `Shift+PgUp` / `Shift+PgDn` | page the details panel |
| `Shift+Home` / `Shift+End` | details panel: top / bottom |
| `t` | activity panel for the selected task's newest running agent |
| `o` | flip the orientation |
| `\|` | dock the panels beside or below the view |
| `[` / `]` | shrink / grow the docked panel by 5% of the body, between 20% and 70%; dragging the divider does the same |
| `-` / `=` (or `+`) | narrow / widen the horizontal layers columns by 4 cells |
| `i` | diagram: lay out implied edges too, or leave them out |
| `F` | diagram focus: off, ancestry, subtree, both |
| `z` / `Z` | diagram: zoom out toward status glyphs / in toward titles (or Ctrl+wheel) |
| `x` | diagram: fit the view, or lay out every task (a drag pans) |
| `f` | toggle follow |
| `s` | flow selector; `j`/`k` move and `Enter` switches, which turns auto-flow off |
| `a` | toggle auto-flow (switch to the freshest flow as flows change) |
| `d` | cycle density: auto, compact, comfortable |
| `H` | cycle the key hints: short, full, hidden |
| `y` | copy the cursor row's id, or the selected task's (or click an id) |
| `Y` | copy the whole record the details panel shows, as plain text |
| `v` | release the mouse to select text, or take it back |
| `T` | theme picker: `j`/`k` preview, `Enter` keeps, `Esc` reverts |
| `?` | legend: every mark, colour and key, in the current theme |
| `1`–`7` | switch surface: Tasks, Review, Optimise, Plan-review, Backlog, Inbox, Plan |
| `Tab` / `Shift+Tab` | Plan: next / previous section |
| `b` | open or close the links list of the record shown in details |
| `Backspace` | back to where the last followed link left |
| `Space` | item surfaces: mark the cursor row and move to the next |
| `V` | item surfaces: mark every visible row |
| `g` | item surfaces: cycle the grouping |
| `S` | item surfaces: cycle the sort |
| `D` | item surfaces and Inbox: flip the sort direction |
| `C` | item surfaces: choose the columns |
| `c` | item surfaces and Inbox: show or hide closed items |
| `/` | item surfaces: search as you type; `Enter` opens the one id the query starts, else keeps it; `Esc` restores the one before |
| `m` | item surfaces: action menu, the status moves every target shares |
| `e` | Review and Optimise: classify severity, effort and category; Backlog: set the pickup tier |
| `P`, `<` / `>` | Backlog: add or remove targets in the focus queue; move the cursor row in it |
| `r` | item surfaces: file a request or note on the marked or cursor items |
| `n` | capture a new item into the input store |
| `u` | undo glimpse's own last write |
| `Enter` | Inbox: answer the question under the cursor |
| `w` | Inbox: withdraw your own `new` record |
| `q` / `Esc` | clear the marks, else close the topmost overlay, or quit when none is open |
| `Ctrl+C` | quit, even with a form open |

While a form is open it takes every key; see [Writing](#writing).

**Footer.** The bottom row lists the keys most useful in the current state, as many
whole hints as fit the width, most useful first, with a `…` where any were dropped.
It ends with `/ search` on item surfaces, `y/Y copy`, `v select text` while capture
is on, and `? keys`, which are dropped only once every other hint is. Over the legend, the flow selector, the theme picker, a
form or the filter prompt it lists that overlay's keys instead, without `? keys`. `H`
cycles the hints between short (one row), full (wrapped to at most three rows) and
hidden (no row). A notice takes the row for a moment in every mode, hidden
included. While an overlay is open, the header and body behind it are dimmed in
`backdrop`; the footer keeps full strength.

The legend shows a scrollbar and position when it does not fit; while it is open
the wheel scrolls it, while the flow selector or theme picker is open the wheel
moves its cursor, and no other mouse event does anything. The details scroll goes
back to the top whenever the selection changes. With mouse capture on, the wheel
scrolls whatever is under the pointer and never the selection: the details panel,
the layer list (a layer per notch across horizontal columns), the diagram, or an
item list or the Inbox, each of which stays where it was left until the selection
or cursor moves. A left click on a header tab switches to that surface; one on a
column header sorts by it; one on an item's id cell copies the id; one on a task in
any view, or on an item row, selects it. Over the diagram, Ctrl+wheel zooms and a
left drag on the background pans.

The view, a flipped orientation or panel side, the panel's share, the implied edge
toggle, the diagram's zoom and fit, the surface, each surface's grouping, sort and
direction, and the item columns are saved on exit to
`<claude dir>/glimpse/state.toml` and restored at the next start; `--view` and
`--orientation` still win. A hint mode changed with `H` and a theme kept in the
picker are saved too, but only once chosen in-app, so until then an edit to the
config's `hints` or `[theme] base` still takes effect; `--theme` and `NO_COLOR`
win over the saved theme and never replace it. Delete the file to go back to the
config's defaults. `--once` neither reads nor writes it.

**Follow** keeps the selection on the frontier: the first in-progress task by
(layer, id), else the first ready one. While an `implement:<id>` run is open in the
flow's `plan.toml`, a ready row of any other milestone waits on its milestone and
is passed over. While follow is off the header counts the
changes that arrived since. A task whose status changes is highlighted briefly
either way, in the colour of the status it changed to.

A `running` agent whose transcript has not been written for `stale_after_s` is
shown as stale.

### Copying text

`y` copies the cursor row's id on an item surface or the Inbox, or the selected
task's id on Tasks, and a click on an item's id cell copies that id; either posts
`copied <id>`. `Y` copies the whole record the details panel shows for the
selection (the task, item, Plan row or input record), as plain text with one line
per panel line, fields as `name: value`, unwrapped and uncut, and posts
`copied <id> (<n> lines)`.

On Windows the copy is written to the system clipboard directly, so it works inside
herdr or any terminal. Elsewhere, or if the clipboard stays busy, it is sent as an
OSC 52 escape, which reaches the clipboard in a terminal that accepts OSC 52 writes
(ghostty, Windows Terminal, WezTerm, kitty and alacritty among them; tmux needs
`set-clipboard`), and one that does not ignores it.

Mouse capture stops the terminal's own text selection while glimpse runs. To
select anything else:

- **`v`** releases capture until it is pressed again, and the footer then leads
  with `mouse released · v to capture`, even with the hints hidden. A session that
  started without capture shows no such line. Inside herdr a released drag goes to
  herdr's own copy-on-select (`ui.copy_on_select`, on by default); outside herdr,
  to the terminal's selection.
- **Shift+drag** selects natively without releasing capture in ghostty and Windows
  Terminal.
- **`mouse = false`** starts every session with capture off; `v` still takes it.

Without capture the wheel, clicks and the divider drag do nothing.

`GLIMPSE_EVENT_LOG=<path>` appends one line per raw mouse event,
`<ms since start> <event>`, for diagnosing a drag or a touch that glimpse misreads.
The file is emptied once it passes 1 MiB, as `hook.log` is; a file that cannot be
opened is reported once in the footer and the session runs without the log.

### Diagram focus, zoom and fit

A diagram node shows `[id]` by default. `Z` zooms in to `[id title]`, the title
cut to 24 characters, and `z` zooms out to a single status glyph per task, the
tasks a cell apart; Ctrl+wheel over the diagram does the same. `F` cycles the focus:
off, ancestry (the selection and what it needs, transitively), subtree (what needs
it) and both, each laying out only that closure of the selection.

Fit, on by default, applies when the layout overflows the view: it lays out the
largest neighbourhood of the selection that fits, whole generations out from it and
then sibling families from the next ring, and a `+n hidden` chip in `strong` counts
the tasks left out. The chip sits at the top-right corner, dropping to the
bottom-right when it would cover a node. `x` turns fit off to lay out every task, or
the whole focus closure, which the wheel, a left drag on the background, or `PgUp`
and `PgDn` then pan. With no selection nothing is left out. A click on a node
selects it.

## Configuration

`$GLIMPSE_CONFIG`, else `<home>/.config/glimpse/config.toml`, where home is
`USERPROFILE`, then `HOME`. A missing file means the defaults. Every key is
optional:

| Key | Default | Meaning |
|---|---|---|
| `orientation` | `"auto"` | `auto`, `vertical` or `horizontal` |
| `orientation_threshold` | `0.9` | width ÷ height, in pixels, at which `auto` turns horizontal |
| `panel_split` | `"auto"` | `auto`, `beside` or `below`: where comfortable density docks the panels |
| `panel_split_threshold` | `1.0` | width ÷ height, in pixels, around which `auto` moves the panels beside |
| `cell_aspect` | `2.2` | a cell's height ÷ width, used when the terminal does not report pixels |
| `split_threshold` | `2.2` | width ÷ height at which a new pane splits right rather than down |
| `pane_ratio` | `0.4` | share of the origin pane a new glimpse pane takes, between 0 and 1 |
| `poll_ms` | `500` | the fallback polling interval in milliseconds, 50 to 10000, used only while no filesystem watch can be set up or after one has been found missing changes |
| `default_view` | `"layers"` | `layers`, `ego` or `diagram` |
| `stale_after_s` | `300` | seconds of transcript silence before a running agent shows stale |
| `density` | `"auto"` | `auto`, `compact` or `comfortable` |
| `compact_below` | `90` | terminal width in columns below which `auto` density is compact |
| `panel_percent` | `40` | the docked panel's share of the body, 20 to 70 |
| `column_max` | `40` | widest a horizontal layers column grows to fit its titles, 18 to 120 |
| `mouse` | `true` | capture the mouse for wheel scrolling, click-to-select and dragging the divider |
| `item_columns` | `["status", "id", "kind", "category", "effort", "summary", "area", "tier", "rank"]` | the columns of an item surface's rows, in order: any of those names, each at most once. `kind` is a finding's severity or a backlog item's kind; `summary` takes the width the others leave; `tier` and `rank` are Backlog's pickup tier and queue place, and a saved list from before they existed hides them until `C` adds them |
| `hints` | `"short"` | `short`, `full` or `hidden`: how much of the footer's key hints shows at start, until `H` picks another |
| `[theme]` | | colour tokens and `base`, below |

Validation is strict: an unknown key, a wrong type or an out-of-range value makes
the whole file fall back to the defaults, with a warning in the header naming the
problem. The `--view`, `--orientation` and `--theme` flags override the file. The
file is only a default: every layout choice saved in `state.toml`, item columns
included, wins over its config key, while `hints` and the theme set are saved only
once chosen in the app (see [Views and keys](#views-and-keys)).

### Theme

A theme set supplies the palette and how fills and faint elements are drawn:

| Set | Palette |
|---|---|
| `kanso-zen` | the default: Kanso Zen hex colours, for a dark background |
| `kanso-pearl` | kanso.nvim's light Pearl palette, darkened where needed to read on its `#f2f1ef` background |
| `eggshell` | dev-tools' eggshell palette, switching between its dark and light variants with the system's light/dark setting (on Windows, the moment it changes): high-contrast neutral text, lighter greys for routine content, light colour tiers for glyphs and strong ones for coloured text |
| `ansi` | ANSI names only, so the terminal's own palette decides every hue; selection and chips in reverse video, faint elements dimmed |
| `mono` | no colour at all; highlights in reverse video and faint elements dimmed |

`[theme] base = "<set>"` picks the set to start in, `--theme` overrides it for
one run, and `T` opens a picker that previews each set as the cursor moves, keeps
one on `Enter` and reverts on `Esc`. With `NO_COLOR` set to a non-empty value the
set is always `mono`, whatever the flag, file or saved choice says, and the picker
does not open.

The `[theme]` table overrides colour tokens. A value is a colour — `#rrggbb`, an
ANSI name such as `red` or `light-blue`, an index `0`–`255`, or `default` for the
terminal's own — or the name of another token. Palette tokens hold colours;
element tokens name one part of the UI and default to a palette token, so you can
repaint a single feature or the whole palette:

```toml
[theme]
accent = "#E6A06B"      # everything that uses the accent
checkpoint = "info"     # just the checkpoint rows, borrowing another token
key = "#7FB4CA"         # the footer's key names

[theme.kanso-pearl]
accent = "#8A4B00"      # only while kanso-pearl is the set
```

A token's value comes from the current set's `[theme.<set>]` table, then the plain
`[theme]` table, then the set's palette, then the token's default.

| Group | Tokens |
|---|---|
| Palette | `fg` `accent` `accent_bg` `success` `danger` `warning` `info` `violet` `teal` `idle` `muted` `faint` `subtle` `highlight` `on_color` |
| Status | `status_pending` `status_in_progress` `status_done` `status_failed` `status_deferred`, and `flash_fg` for text on a status-change flash |
| Frontier | `frontier_ready` `frontier_held` `frontier_blocked` `frontier_waiting` for a pending task's mark; `frontier_blocked` defaults to `status_pending` |
| Selection | `selection_bg` `selection_mark` `unrelated`, and `selection_text` for muted and faint text on the cursor row |
| Edges | `edge` `edge_faded` `edge_needs` `edge_out` `edge_coupling` `edge_overlap` |
| Chrome | `border` `border_title` `layer_rule` `layer_label` `section` `secondary` `slug`, `strong` for emphasis (markdown bold, badges, the diagram's `+n hidden`), and `backdrop` for the frame dimmed behind an overlay |
| Tables | `table_header` for column titles, `sort_mark` for the `▲`/`▼` on the sorted one |
| Chips and rows | `checkpoint` `commit` `agent_bg` `agent_fg` `effort` `effort_warning` `effort_danger` `code` `warning_text` |
| Footer | `key` `key_label` `key_separator` `notice` |
| Items | `severity_critical` `severity_warning` `severity_suggestion`, `item_live` `item_parked` `item_done` `item_declined` for the status glyphs, `item_mark` `item_saving` `facet` `group_header`, and `item_id` `item_kind` for the dimmed id and backlog kind |
| Surface tabs | `surface_tab` `surface_tab_active`, `surface_tab_active_bg` for the current tab's fill, `tab_empty` for a tab with no ledger, and `badge` for the `+N` arrival count |
| Inbox and forms | `input_new` `input_acknowledged` `input_handled` `question` `form_label` `form_focus` `form_error` |

The token defaults are the Kanso Zen palette. `?` shows the legend in the live
theme.

## How it works

```
Claude Code / Codex hook ─► glimpse hook (records in-process) ─► .claude/flows/<slug>/agents.toml
                        │
                        └─ on a recorded start inside herdr ─► glimpse pane::ensure

.claude/flows/**, .claude/{backlog,inputs}.toml, flow-less ledger dirs
    change ─► watcher ─► poller ─► in-process snapshot, ledger and input reads ─► glimpse
                           ▲
        10 s safety tick ──┘  (every poll_ms instead, if the watch fails)

glimpse form ─► writer thread ─► tomlctl ledger facade (CAS-guarded) ─► ledger or inputs.toml
```

- **Hook.** `glimpse hook` records the payload in-process with the same code as
  `tomlctl agents record --harness <H>`: it works out the flow from the agent's
  dispatch prompt and writes the agent's row.
  On a recorded `SubagentStart` with `HERDR_PANE_ID` set, it opens the glimpse pane
  next to the Claude pane if that tab has none and no glimpse is already running
  for the repo, however it was opened. It never prints; failures go to
  `<claude dir>/glimpse/hook.log`, which is emptied once it passes 1 MiB.
- **Pane.** One pane per herdr tab, found by its `glimpse` label. A new one splits
  the origin pane without taking focus and has the launch line typed into its
  shell. `ensure-pane` (the keybinding) does the same from the active pane, and
  with `--focus` moves focus to an existing pane when it sits next to the origin;
  herdr has no focus-by-id, so a pane elsewhere in the tab is reused unfocused.
- **Live view.** One filesystem watcher covers `.claude/flows` recursively, and
  `.claude` and each existing flow-less ledger dir (`.claude/reviews`,
  `.claude/optimise-findings`, `.claude/plan-review-findings`) non-recursively; a
  ledger dir created later is added when it appears. The watch only wakes a
  poller thread; a burst of writes is gathered into one pass. The poller then
  compares the `(mtime, length)` of the viewed flow's four files and builds a
  snapshot in-process only when one moved, so in-place edits are seen as well as
  tomlctl's renames. The shown ledgers, the backlog and the input store are feeds
  fingerprinted the same way, each re-read only when its own file moved. The viewed
  flow's authored files under `docs/flows/<slug>/` are a feed too, watched
  recursively and re-statted on every scan, since an in-place save moves no
  directory mtime. A safety
  pass runs every 10 s regardless. If the watch cannot be set up, glimpse polls
  every `poll_ms` and keeps trying to watch, backing off from `poll_ms` to once a
  minute; if two passes find a change in one watched scope that its watch never
  reported, with no event from that scope between them, it gives up on the watch
  and polls every `poll_ms` for the rest of the session. Files whose bytes still hash
  to the shown revision are not rebuilt, and a status-only change repaints over
  the cached diagram layout. The activity panel's transcript is re-read once a
  second on the poller thread while the panel is open. With nothing animating the
  event loop blocks, so glimpse's own threads do no periodic work beyond the
  safety pass. On Windows the watch library's backend thread still wakes about ten
  times a second, and it drops a failed watch without reporting it, so there the
  safety pass is the only thing that notices a dead watch.
- **Document lane.** A followed note, cited source, commit or v2 review finding is read
  on demand by the poller thread, one request at a time, newest wins. It reads files and
  runs `git show` from the repo root, and only for a hex sha and a repo-relative path;
  a file over 2 MiB is refused with a reason. Nothing is written.
- **Writer.** Every write runs on one serial writer thread, in the order you made
  them, because a call into tomlctl's ledger facade can wait up to 30 s for the
  ledger lock. The facade writes through tomlctl's locked mutation path, which
  keeps the integrity sidecars current, and checks each target against the values
  glimpse showed before writing it. glimpse never edits a ledger, `backlog.toml`
  or `inputs.toml` any other way, so beside the orchestrator it is the one other
  writer of those files.

`agents.toml` is local telemetry and gitignored, as is `inputs.toml`; the
execution record remains the durable history.
