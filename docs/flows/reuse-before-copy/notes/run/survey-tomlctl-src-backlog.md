Verdict: Twenty-three duplicates, all in shipped code; five already behave differently, and two of those are faults a user can hit: `backlog seen` and `backlog edit` store tags that `backlog add` would clean (`tomlctl/src/backlog/seen.rs:134`, `tomlctl/src/backlog/edit.rs:182`), and one hand-edited id stops `backlog check` while `backlog list` passes it over (`tomlctl/src/backlog/check.rs:436`).

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = [
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/cluster.rs",
  "tomlctl/src/backlog/compact.rs",
  "tomlctl/src/backlog/convert.rs",
  "tomlctl/src/backlog/edit.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/backlog/fields.rs",
  "tomlctl/src/backlog/focus.rs",
  "tomlctl/src/backlog/query.rs",
  "tomlctl/src/backlog/relate.rs",
  "tomlctl/src/backlog/schema.rs",
  "tomlctl/src/backlog/seen.rs",
  "tomlctl/src/backlog/target.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/capabilities.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/flow/list.rs",
  "tomlctl/src/flow/resolve.rs",
  "tomlctl/src/gate/run_dir.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/items/ndjson.rs",
  "tomlctl/src/ledgers.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/open.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/time.rs",
]

[[source]]
path = "tomlctl/src/backlog/fields.rs"
line = 251
claim = "Given::settled trims list entries and drops blank ones; line 187 refuses `context`, line 212 lists the content fields"

[[source]]
path = "tomlctl/src/backlog/seen.rs"
line = 134
claim = "said drops blank entries and trims none; the batch id is read at line 180"

[[source]]
path = "tomlctl/src/backlog/edit.rs"
line = 182
claim = "Amendments are stored as given; the batch id is read at 294 and refused twice at 298; validation_err is at 124, the array builder at 154, the field list at 322, the preview-or-write at 370"

[[source]]
path = "tomlctl/src/backlog/query.rs"
line = 347
claim = "evidence_files reads an unusable id as no directory; relation_targets is at 357, touches at 220, area_matches at 188"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 436
claim = "evidence_count fails on an unusable id; on_same_ground is at 165, nested at 178, Row::list at 195"

[[source]]
path = "tomlctl/src/backlog/cluster.rs"
line = 107
claim = "collect_strings takes a relation as text or as an array"

[[source]]
path = "tomlctl/src/backlog/triage.rs"
line = 702
claim = "The first unknown row key is refused in words of its own; rewrite is at 245, the gone-row record at 408, the batch id at 711 and 715, the preview-or-write at 790"

[[source]]
path = "tomlctl/src/items/ndjson.rs"
line = 92
claim = "unknown_keys names every unknown key; check_row_keys is at 114, row_string at 142"

[[source]]
path = "tomlctl/src/inputs.rs"
line = 356
claim = "A batch id named twice is refused without its first line; the old kind names are at 105"

[[source]]
path = "tomlctl/src/backlog/relate.rs"
line = 324
claim = "dismiss writes the dismissed status, date and reason by hand; validation_err is at 72"

[[source]]
path = "tomlctl/src/backlog/evidence.rs"
line = 73
claim = "dir_for refuses an id that is not one path component; list reads at 168"

[[source]]
path = "tomlctl/src/plan/open.rs"
line = 174
claim = "The same component test and the same message; a list read at 191"

[[source]]
path = "tomlctl/src/backlog/convert.rs"
line = 41
claim = "RETIRED_KINDS and the old field names at 32 and 33"

[[source]]
path = "tomlctl/src/backlog/add.rs"
line = 671
claim = "`context` is refused in words of its own; string_array is at 429"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 169
claim = "LIVE_STATUSES; ROW_STATUSES is at 159, the old field names at 63 and 77, is_empty_json at 619, a list builder at 305"

[[source]]
path = "glimpse/src/surface.rs"
line = 1260
claim = "is_queue_live spells the live statuses; queue_order at 1270 repeats the queue's order"

[[source]]
path = "tomlctl/src/backlog/focus.rs"
line = 68
claim = "ordered sorts by focus then id; queue_order at 204 does so again; the gone-row record is at 230, the preview-or-write at 426"

[[source]]
path = "tomlctl/src/ledgers.rs"
line = 171
claim = "A third copy of the empty-JSON test; the gone-row record is at 212"

[[source]]
path = "tomlctl/src/items/mod.rs"
line = 136
claim = "is_empty_json, private; StaleOp is at 195"

[[source]]
path = "tomlctl/src/backlog/target.rs"
line = 82
claim = "Resolver::new walks the flow folders and records unreadable context files"

[[source]]
path = "tomlctl/src/flow/list.rs"
line = 172
claim = "enumerate_flows does the same walk with the same skipped record"

[[source]]
path = "tomlctl/src/flow/resolve.rs"
line = 500
claim = "A third walk, which leaves unreadable files out silently"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 49
claim = "overlaps and owns (31) compare repo paths by whole components"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 95
claim = "fingerprints_of reads a list field"

[[source]]
path = "tomlctl/src/tasks/backlog_refs.rs"
line = 170
claim = "A list field of a backlog row read as strings"

[[source]]
path = "tomlctl/src/review/store.rs"
line = 1031
claim = "strings_of, the general form of that read"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 1818
claim = "str_array, the owned form of that read"

[[source]]
path = "tomlctl/src/convert.rs"
line = 66
claim = "The home of str_field, item_str and put_text"

[[source]]
path = "tomlctl/src/gate/run_dir.rs"
line = 633
claim = "toml_strings builds an array of strings"

[[source]]
path = "tomlctl/src/agents/schema.rs"
line = 597
claim = "The same builder inline"

[[source]]
path = "tomlctl/src/capabilities.rs"
line = 46
claim = "The backlog statuses spelt out beside ROW_KINDS taken by name"

[[source]]
path = "tomlctl/src/backlog/compact.rs"
line = 190
claim = "toml_date turns a civil date into a TOML date"

[[source]]
path = "tomlctl/src/time.rs"
line = 66
claim = "today_toml_date holds the same conversion"
```

```toml duplicates
[[duplicate]]
what = "Cleaning the tags and evidence a call gives: `add` trims them and drops blank ones, `seen` only drops blank ones, `edit --add-tag` does neither"
copies = ["tomlctl/src/backlog/fields.rs:251", "tomlctl/src/backlog/seen.rs:134", "tomlctl/src/backlog/edit.rs:182"]
home = "tomlctl/src/backlog/fields.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The evidence files of one backlog id: one copy reads an unusable id as having none, the other fails the whole command"
copies = ["tomlctl/src/backlog/query.rs:347", "tomlctl/src/backlog/check.rs:436"]
home = "tomlctl/src/backlog/evidence.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Reading a batch row's id and refusing one named twice: the copies differ on a blank id, a wrong type and whether the first line is named"
copies = ["tomlctl/src/backlog/edit.rs:294", "tomlctl/src/backlog/triage.rs:711", "tomlctl/src/backlog/seen.rs:180", "tomlctl/src/inputs.rs:352"]
home = "tomlctl/src/items/ndjson.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Refusing an unknown key of a batch row: triage names the first one only, in its own words"
copies = ["tomlctl/src/items/ndjson.rs:92", "tomlctl/src/backlog/triage.rs:702"]
home = "tomlctl/src/items/ndjson.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The ids a row's relation fields name: `cluster` takes text or an array in any of them, `show` only the form each field should have"
copies = ["tomlctl/src/backlog/cluster.rs:107", "tomlctl/src/backlog/query.rs:357"]
home = "tomlctl/src/backlog/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether a row's area, or a file its evidence names, is, contains or lies under a given path"
copies = ["tomlctl/src/backlog/check.rs:165", "tomlctl/src/backlog/query.rs:220"]
home = "tomlctl/src/backlog/normalise.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Moving a row to dismissed: clear what the status does not own, then write status, date and reason"
copies = ["tomlctl/src/backlog/triage.rs:245", "tomlctl/src/backlog/relate.rs:324"]
home = "tomlctl/src/backlog/triage.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Refusing a backlog id that is not a single path component, message included"
copies = ["tomlctl/src/backlog/evidence.rs:73", "tomlctl/src/plan/open.rs:174"]
home = "tomlctl/src/backlog/evidence.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Which statuses are live, and the order of the focus queue"
copies = ["tomlctl/src/backlog/schema.rs:169", "tomlctl/src/backlog/focus.rs:68", "tomlctl/src/backlog/focus.rs:204", "glimpse/src/surface.rs:1260", "glimpse/src/surface.rs:1270"]
home = "tomlctl/src/backlog/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Walking the flow folders, projecting each context.toml and recording the unreadable ones"
copies = ["tomlctl/src/flow/list.rs:172", "tomlctl/src/backlog/target.rs:82", "tomlctl/src/flow/resolve.rs:500"]
home = "tomlctl/src/flow/list.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The old backlog kind names that are still accepted"
copies = ["tomlctl/src/backlog/convert.rs:35", "tomlctl/src/inputs.rs:105"]
home = "tomlctl/src/backlog/convert.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The stale record of a row that is gone: on `id`, the id expected, null found"
copies = ["tomlctl/src/backlog/triage.rs:408", "tomlctl/src/backlog/focus.rs:230", "tomlctl/src/ledgers.rs:212"]
home = "tomlctl/src/items/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Refusing the retired `context` key and pointing at `problem`"
copies = ["tomlctl/src/backlog/fields.rs:187", "tomlctl/src/backlog/add.rs:671"]
home = "tomlctl/src/backlog/fields.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether one repository path is, contains or lies under another, by whole components"
copies = ["tomlctl/src/plan/claims.rs:31", "tomlctl/src/plan/claims.rs:49", "tomlctl/src/backlog/check.rs:178", "tomlctl/src/backlog/query.rs:188", "tomlctl/src/backlog/query.rs:231"]
home = "tomlctl/src/plan/claims.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Whether a JSON value counts as empty: null, empty text or an empty array"
copies = ["tomlctl/src/items/mod.rs:136", "tomlctl/src/backlog/schema.rs:619", "tomlctl/src/ledgers.rs:171"]
home = "tomlctl/src/items/mod.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Reading a stored row's list field as strings"
copies = ["tomlctl/src/review/store.rs:1031", "tomlctl/src/tasks/schema.rs:1818", "tomlctl/src/backlog/check.rs:195", "tomlctl/src/backlog/ids.rs:95", "tomlctl/src/backlog/query.rs:222", "tomlctl/src/backlog/query.rs:359", "tomlctl/src/backlog/evidence.rs:168", "tomlctl/src/plan/open.rs:191", "tomlctl/src/tasks/backlog_refs.rs:170"]
home = "tomlctl/src/convert.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Building a TOML array from strings"
copies = ["tomlctl/src/backlog/add.rs:429", "tomlctl/src/backlog/edit.rs:154", "tomlctl/src/backlog/schema.rs:305", "tomlctl/src/gate/run_dir.rs:633", "tomlctl/src/agents/schema.rs:597"]
home = "tomlctl/src/convert.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Building a validation error that names the backlog store"
copies = ["tomlctl/src/backlog/edit.rs:124", "tomlctl/src/backlog/relate.rs:72"]
home = "tomlctl/src/backlog/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Turning a civil date into a TOML date"
copies = ["tomlctl/src/time.rs:66", "tomlctl/src/backlog/compact.rs:190"]
home = "tomlctl/src/time.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The statuses a backlog row may take, spelt out for `capabilities`"
copies = ["tomlctl/src/backlog/schema.rs:159", "tomlctl/src/capabilities.rs:46"]
home = "tomlctl/src/backlog/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The names of the retired fields `dedup_id` and `context`"
copies = ["tomlctl/src/backlog/schema.rs:63", "tomlctl/src/backlog/schema.rs:77", "tomlctl/src/backlog/convert.rs:32", "tomlctl/src/backlog/convert.rs:33"]
home = "tomlctl/src/backlog/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Running a change on the preview document under `--dry-run` and in one locked write otherwise, then reporting which"
copies = ["tomlctl/src/backlog/edit.rs:370", "tomlctl/src/backlog/focus.rs:426", "tomlctl/src/backlog/triage.rs:790"]
home = "tomlctl/src/backlog/schema.rs"
class = "other"
shipped = true
older = true

[[duplicate]]
what = "Listing the content fields and the caller's other keys for a refusal"
copies = ["tomlctl/src/backlog/fields.rs:212", "tomlctl/src/backlog/edit.rs:322"]
home = "tomlctl/src/backlog/fields.rs"
class = "other"
shipped = true
older = true
```

## Answer

Twenty-three duplicates, all in shipped code, numbered below in the order of the block, worst first.

- **Already differ (1 to 5):** cleaning tags and evidence, the evidence files of an id, a batch row's id, an unknown batch key, and the ids a relation names.
- **Written twice (6 to 13):** a row on the same ground, the move to dismissed, the one-component id, live statuses and queue order, the walk over flows, the old kinds, the gone-row record, and the refusal of `context`.
- **A helper passed over (14 to 21):** path overlap, the empty-JSON test, reading and building string lists, the store's validation error, a TOML date, the status list and two field names.
- **Smaller (22, 23):** preview or write, and the list of content fields.

Numbers 1, 2 and 5 were reproduced on a throwaway store with the installed `tomlctl` 0.35.0.
Numbers 6 and 14 touch the same lines and belong in one change.
Left out, because unfinished rows of milestone C hold them: git and `is_not_found` in `add.rs` and `convert.rs` (row 104, whose edit landed during this survey), unknown keys in `seen.rs` and `check.rs` and the JSON readers in `fields.rs` (row 106), and the source pointer in `evidence.rs` (row 108). Those rows were running, so lines may move.

## Findings

**1. Cleaning tags and evidence**

- **Library/API or file**: `tomlctl/src/backlog/fields.rs:251` `Given::settled`; `tomlctl/src/backlog/seen.rs:134` `said`; `tomlctl/src/backlog/edit.rs:182` `apply_to_row`
- **Source**: `add --tag " alpha" --tag ""`, then `seen --tag " alpha" --tag ""`, then `edit --add-tag " beta" --add-tag ""` stored `["alpha", " alpha", " beta", ""]`
- **Evidence-grade**: high
- **Finding**: One tag is stored twice, and a blank one is stored, depending on the verb.
- **Details**: `settled` is the better copy: it trims and drops blanks, and `add`, `edit --tags` and `--set` all pass through it. `tag` filters and `check`'s shared-tag test compare exactly, so ` alpha` is missed. Lift the list part of `settled` into a function, call it from `Edit::new` for all three amendments, and delete `said`.
- **Counter**: `--remove-tag` must still be able to remove a stored tag with outer spaces, so trim the removals only if the stored entries are compared trimmed.
- **Impact on plan / report**: fix row; `fields.rs`, `seen.rs`, `edit.rs`.

**2. Evidence files of an id**

- **Library/API or file**: `tomlctl/src/backlog/query.rs:347` `evidence_files`; `tomlctl/src/backlog/check.rs:436` `evidence_count`
- **Source**: with a stored id `a/b`, `backlog check` exits 1 with `backlog id "a/b" is not a single path component`; `backlog list --has-evidence` exits 0
- **Evidence-grade**: high
- **Finding**: `check` guards only an empty id, so one hand-edited row stops every probe that shows it.
- **Details**: `evidence_files` is the better copy, and its comment gives the reason: one such row must not fail the listing. Move it to `evidence.rs`; `check` then takes its length.
- **Counter**: No verb mints such an id, so only a hand edit reaches this.
- **Impact on plan / report**: fix row; `query.rs`, `check.rs`, `evidence.rs`.

**3. A batch row's id**

- **Library/API or file**: `tomlctl/src/backlog/edit.rs:294`, `tomlctl/src/backlog/triage.rs:711`, `tomlctl/src/backlog/seen.rs:180`, `tomlctl/src/inputs.rs:352`
- **Source**: the four bodies; `{"id":5}` gives "must be a string, got number" from `seen` and "needs a non-empty string `id`" from `triage`
- **Evidence-grade**: high
- **Finding**: Three copies refuse a blank id and `inputs` does not; two name the first line of a repeated id and `inputs` does not.
- **Details**: `seen.rs` is the better reader, since it names the wrong type. `edit.rs` and `triage.rs`, equal word for word, hold the better repeat rule. Put `row_id` and a small first-line map beside `row_string` in `ndjson.rs`. `seen` allows repeats on purpose and takes the reader alone.
- **Counter**: The `inputs` words are asserted by its tests, which would move with it.
- **Impact on plan / report**: fix row.

**4. Unknown key of a triage row**

- **Library/API or file**: `tomlctl/src/backlog/triage.rs:702` `parse_batch`; `tomlctl/src/items/ndjson.rs:114` `check_row_keys`
- **Source**: a row with keys `tke` and `x` is refused for `tke` only
- **Evidence-grade**: high
- **Finding**: `triage` builds by hand what `check_row_keys(line, &row, &ROW_KEYS)` does in one call.
- **Details**: The helper is the better copy: it names every stray key. Row 106 moves the other readers and does not name this one. `backlog edit` and `backlog add` stay apart: the first names the verb that owns a key, the second takes any field a row stores.
- **Counter**: Row 106 may pick it up before it closes; look again first.
- **Impact on plan / report**: one-line fix row.

**5. The ids a relation names**

- **Library/API or file**: `tomlctl/src/backlog/cluster.rs:107` `collect_strings`; `tomlctl/src/backlog/query.rs:357` `relation_targets`
- **Source**: with `related = "a/b"` as text, `cluster --by relations` links the two rows and `show` lists no neighbour
- **Evidence-grade**: high
- **Finding**: The two reads disagree on a relation stored in the other form.
- **Details**: `collect_strings` is the better one, since it loses no link. Put one `relation_ids(row, field)` beside `RELATION_FIELDS` in `schema.rs`.
- **Counter**: `relate` writes only the proper forms, so only a hand edit or an unchecked write shows it.
- **Impact on plan / report**: fix row, low urgency.

**6 and 14. Same ground, and path overlap**

- **Library/API or file**: `tomlctl/src/backlog/check.rs:165` `on_same_ground` and `:178` `nested`; `tomlctl/src/backlog/query.rs:220` `touches` and `:188` `area_matches`; `tomlctl/src/plan/claims.rs:31` `owns` and `:49` `overlaps`
- **Source**: the six bodies, and `canonical_path` at `tomlctl/src/generated.rs:312`
- **Evidence-grade**: high
- **Finding**: `check` and `list --touching` each gather a row's area and evidence paths and compare them; the comparison is `claims::overlaps` again.
- **Details**: They agree today. `on_same_ground` is the better gathering, as it takes several paths. Put a row's paths in one function in `normalise.rs`, and compare through `claims`. `area_matches` keeps its rule that an empty prefix matches all.
- **Counter**: `canonical_path` keeps a leading `/` and `path_components` drops it, so an area stored as `/src` would stop matching `src`; strip it first.
- **Impact on plan / report**: one fix row for both.

**7. The move to dismissed**

- **Library/API or file**: `tomlctl/src/backlog/relate.rs:324` `dismiss`; `tomlctl/src/backlog/triage.rs:245` `rewrite`
- **Source**: both bodies; both call `clear_for_transition`, then insert status, date and reason
- **Evidence-grade**: high
- **Finding**: `relate` repeats what `rewrite` does for `Transition::Dismiss`.
- **Details**: `rewrite` is the better copy, being the one every transition uses. `dismiss` keeps its early return for a row already dismissed, then calls it.
- **Counter**: `rewrite` is private to `triage.rs` and must become visible to its siblings.
- **Impact on plan / report**: fix row.

**8. An id of one path component**

- **Library/API or file**: `tomlctl/src/backlog/evidence.rs:73` `dir_for`; `tomlctl/src/plan/open.rs:174` `backlog_rows`
- **Source**: both conditions and messages
- **Evidence-grade**: high
- **Finding**: The guard that keeps an id from walking out of its folder is written twice, message included.
- **Details**: The copies are equal. `evidence.rs` documents why the separators are tested, so keep that one and split the test out of `dir_for`.
- **Counter**: None found; the message is the same text.
- **Impact on plan / report**: fix row.

**9. Live statuses and queue order**

- **Library/API or file**: `tomlctl/src/backlog/schema.rs:169` `LIVE_STATUSES`; `tomlctl/src/backlog/focus.rs:68` and `:204`; `glimpse/src/surface.rs:1260` and `:1270`
- **Source**: the bodies; glimpse's comment says "the order tomlctl's queue uses"
- **Evidence-grade**: high
- **Finding**: glimpse spells `open` and `promoted`, and sorts by focus then id, as tomlctl does.
- **Details**: The tomlctl copy is the better one, since the store is written by it. `lib.rs:70` to `73` already exports the kinds, needs and tiers, so export `is_live` too. Within `focus.rs`, `queue_order` can sort through `ordered`.
- **Counter**: The two-key sort in glimpse works on its own row type and may stay when `is_live` is shared.
- **Impact on plan / report**: fix row.

**10. The walk over flows**

- **Library/API or file**: `tomlctl/src/flow/list.rs:172`, `tomlctl/src/backlog/target.rs:82`, `tomlctl/src/flow/resolve.rs:500`
- **Source**: the three loops
- **Evidence-grade**: high
- **Finding**: Each reads every `context.toml` into a `FlowProjection`; two record the unreadable ones in the same `{path, reason}` shape.
- **Details**: `list.rs` is the better copy: it refuses an unmigrated repository, and it can verify sidecars. `SkippedFlow` says it is shaped as `flow list` reports it. `target.rs` needs only slug and status from it, and also drops an invalid slug.
- **Counter**: `resolve.rs` compiles globs and is silent on purpose, so it may take the walk and drop the skips.
- **Impact on plan / report**: fix row; the largest of the list.

**11, 13 and 21. Old names**

- **Library/API or file**: `tomlctl/src/backlog/convert.rs:32` to `:46`; `tomlctl/src/inputs.rs:105`; `tomlctl/src/backlog/schema.rs:63` and `:77`; `tomlctl/src/backlog/fields.rs:187`; `tomlctl/src/backlog/add.rs:671`
- **Source**: the constants and both refusals
- **Evidence-grade**: high
- **Finding**: The four old kinds, the two old field names and the refusal of `context` each stand twice.
- **Details**: `RETIRED_KINDS` is the better kind list, being named. `convert.rs` can use `FIELD_DEDUP_ID` and `FIELD_CONTEXT`. The refusals say one thing in two wordings; keep the one in `fields.rs`, which every `--set` and `edit` row already shows.
- **Counter**: How an old kind is mapped is no copy: only the conversion turns `bug` into `defect`, as the `tomlctl` skill's `backlog.md` states.
- **Impact on plan / report**: one small fix row.

**12. The gone-row record**

- **Library/API or file**: `tomlctl/src/backlog/triage.rs:408`, `tomlctl/src/backlog/focus.rs:230`, `tomlctl/src/ledgers.rs:212`
- **Source**: the three struct literals
- **Evidence-grade**: high
- **Finding**: What a stale record says of a missing row is a rule that glimpse reads, and it is written three times.
- **Details**: The copies are equal. Add `StaleOp::gone(id)` at `items/mod.rs:195`.
- **Counter**: None found.
- **Impact on plan / report**: fix row.

**15 to 20. Helpers passed over**

- **Library/API or file**: as in the block; anchors `tomlctl/src/backlog/schema.rs:619`, `tomlctl/src/backlog/check.rs:195`, `tomlctl/src/backlog/add.rs:429`, `tomlctl/src/backlog/relate.rs:72`, `tomlctl/src/backlog/compact.rs:190`, `tomlctl/src/capabilities.rs:46`
- **Source**: the bodies; `rg 'filter_map\(TomlValue::as_str\)'` and `rg 'map\(TomlValue::String\)'` over `tomlctl/src`
- **Evidence-grade**: high
- **Finding**: Six small helpers are written again where one could be called.
- **Details**:
  - 15: the comment at `schema.rs:616` says the original is private; make it visible.
  - 16: `strings_of` in `review/store.rs` is the best, borrowed and lazy; move it beside `item_str` in `convert.rs`.
  - 17: `string_array` in `add.rs` is as good as any; move it there too.
  - 18: `edit.rs` takes any text, so keep that one, in `schema.rs`.
  - 19: split the conversion out of `today_toml_date`.
  - 20: write `ROW_STATUSES`, as the lines above do with `ROW_KINDS`.
- **Counter**: A test already pins 20, so it cannot drift unseen.
- **Instances**: 16 and 17 as in the block, plus single inline uses at `inputs.rs:464` and `:499` and `review/triage.rs:509` and `:825`; complete for `tomlctl/src` by those two searches.
- **Impact on plan / report**: fix rows, grouped by file.

**22 and 23. Smaller ones**

- **Library/API or file**: `tomlctl/src/backlog/edit.rs:370`, `tomlctl/src/backlog/focus.rs:426`, `tomlctl/src/backlog/triage.rs:790`; `tomlctl/src/backlog/fields.rs:212`, `tomlctl/src/backlog/edit.rs:322`
- **Source**: the bodies
- **Evidence-grade**: high
- **Finding**: Three verbs carry the same dozen lines to preview or write, and two refusals build the same field list.
- **Details**: The copies are equal. A helper in `schema.rs` taking the closure once would end the `expect` in each. `add`, `add-many` and `compact` build other envelopes and stay.
- **Counter**: Three closures of different result types may read no better behind one generic function.
- **Impact on plan / report**: cleanup at most.

Coverage: read the shipped part of every file in `tomlctl/src/backlog` (`dispatch.rs` in part, a mechanical fan-out; the test modules only by search), plus the outside copies named above. Ran `tomlctl owners list --touching tomlctl/src/backlog` (one entry, folding text to one line, which `evidence.rs` already calls), and the probes of 1 to 5. No build or test was run. Ruled out: mapping an old kind on `add` and on conversion (documented as different); the whole-word searches in `reconcile.rs:346`, `add.rs:441`, `plan/request.rs` and `review/schedule.rs` (different boundaries for different things); three `git check-ignore` runs (different answers on failure); a flow's claim on an item in `triage.rs`, `reconcile.rs` and `tasks/backlog_refs.rs` (each reports something else); glimpse's undo list of touched fields (it records what to put back); setup repeated in tests.
