Verdict: Twenty-two duplicates touch `tomlctl/src/tasks`, all in shipped code; six already behave differently: comparing two `files` entries (`tomlctl/src/tasks/schema.rs:798`), an audit row's actor and reason (`tomlctl/src/tasks/add.rs:409`), a missing milestone (`tomlctl/src/tasks/ready.rs:35`), a missing task (`tomlctl/src/tasks/update.rs:1758`), a check's report (`tomlctl/src/tasks/dispatch.rs:259`) and a list of ids (`tomlctl/src/tasks/update.rs:1279`).

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = [
  "tomlctl/src/flow/doctor.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/layout.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/target.rs",
  "tomlctl/src/review/tier.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/graph.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/ready.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/surfaces.rs",
  "tomlctl/src/tasks/update.rs",
]

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 798
claim = "normal_path folds backslashes and a leading ./ and calls itself the form files entries are compared in"

[[source]]
path = "tomlctl/src/generated.rs"
line = 329
claim = "path_key calls itself the one key two paths are compared by, over canonical_path"

[[source]]
path = "tomlctl/src/plan/claims.rs"
line = 31
claim = "owns compares canonical paths and lets a folder entry own what is beneath it"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 738
claim = "A decision's reach compares two rows' files by normal_path equality, so a folder entry never matches a file in it"

[[source]]
path = "tomlctl/src/tasks/add.rs"
line = 409
claim = "add-many stores the audit row's reason and actor untrimmed"

[[source]]
path = "tomlctl/src/tasks/update.rs"
line = 980
claim = "update trims the audit row's reason and actor"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 35
claim = "change is a constructor of an audit row, for a milestone"

[[source]]
path = "tomlctl/src/tasks/closure.rs"
line = 68
claim = "tasks closure refuses an unknown milestone as validation and lists the known ones"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 923
claim = "milestone_index refuses an unknown milestone as not found"

[[source]]
path = "tomlctl/src/tasks/show.rs"
line = 137
claim = "tasks show refuses an unknown ref as not found"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 243
claim = "plan check sorts every finding together, the backlog ones included"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1518
claim = "drop_dependents walks the edges its own comment says tasks closure --down walks"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 33
claim = "plan next declares the milestone state words again"

[[source]]
path = "tomlctl/src/layout.rs"
line = 104
claim = "flow_data_root finds the repository root of a flow store by its .claude folder"
```

```toml duplicates
[[duplicate]]
what = "Whether two files entries name the same path: some compare normal_path texts, others canonical paths with folders owning what is beneath them"
copies = ["tomlctl/src/tasks/schema.rs:798", "tomlctl/src/generated.rs:329", "tomlctl/src/plan/claims.rs:31", "tomlctl/src/plan/view.rs:738", "tomlctl/src/plan/view.rs:782", "tomlctl/src/plan/check.rs:666", "tomlctl/src/review/tier.rs:407"]
home = "tomlctl/src/plan/claims.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Writing an audit row and asking for its reason: the date, the default actor and the trimming"
copies = ["tomlctl/src/tasks/add.rs:221", "tomlctl/src/tasks/add.rs:409", "tomlctl/src/tasks/update.rs:980", "tomlctl/src/tasks/update.rs:996", "tomlctl/src/tasks/remove.rs:256", "tomlctl/src/tasks/remove.rs:316", "tomlctl/src/tasks/remove.rs:346", "tomlctl/src/tasks/remove.rs:358", "tomlctl/src/plan/milestone.rs:35", "tomlctl/src/plan/milestone.rs:626", "tomlctl/src/plan/milestone.rs:947", "tomlctl/src/plan/surface.rs:133"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Refusing a milestone the store does not hold, as not found in some places and as validation in others, in five wordings"
copies = ["tomlctl/src/tasks/ready.rs:35", "tomlctl/src/tasks/closure.rs:68", "tomlctl/src/tasks/add.rs:802", "tomlctl/src/plan/milestone.rs:932", "tomlctl/src/plan/milestone.rs:1360", "tomlctl/src/plan/milestone.rs:568", "tomlctl/src/plan/check.rs:133", "tomlctl/src/plan/emit.rs:79", "tomlctl/src/plan/probes.rs:214", "tomlctl/src/plan/target.rs:266"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Refusing a task ref or id the store does not hold, as not found in some places and as validation in others"
copies = ["tomlctl/src/tasks/show.rs:137", "tomlctl/src/tasks/update.rs:1600", "tomlctl/src/tasks/update.rs:1758", "tomlctl/src/review/tier.rs:363", "tomlctl/src/review/tier.rs:406", "tomlctl/src/plan/probes.rs:218", "tomlctl/src/plan/run_duplicates.rs:377"]
home = "tomlctl/src/tasks/schema.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Sorting, grading and printing the findings of a check and exiting by them; one verb sorts the backlog findings in, the other prints them last"
copies = ["tomlctl/src/tasks/dispatch.rs:259", "tomlctl/src/plan/check.rs:80", "tomlctl/src/tasks/check.rs:57", "tomlctl/src/tasks/backlog_refs.rs:64", "tomlctl/src/plan/check.rs:243"]
home = "tomlctl/src/tasks/finding.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Reading a comma-separated list of task ids, blank entries skipped in one copy and refused in the other"
copies = ["tomlctl/src/tasks/update.rs:419", "tomlctl/src/tasks/update.rs:1279"]
home = "tomlctl/src/tasks/update.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Which rows a row waits on: its needs and its coupling together"
copies = ["tomlctl/src/tasks/graph.rs:218", "tomlctl/src/tasks/check.rs:131", "tomlctl/src/tasks/show.rs:334", "tomlctl/src/tasks/remove.rs:181", "tomlctl/src/tasks/remove.rs:280", "tomlctl/src/plan/emit.rs:1528"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Printing a spec's accept entries and premises and a row's fields as JSON, key by key"
copies = ["tomlctl/src/tasks/show.rs:205", "tomlctl/src/tasks/show.rs:223", "tomlctl/src/tasks/show.rs:257", "tomlctl/src/tasks/show.rs:316", "tomlctl/src/tasks/snapshot.rs:276", "tomlctl/src/tasks/snapshot.rs:384"]
home = "tomlctl/src/tasks/show.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading an array of tables out of a store, absent as empty and a malformed one refused with its place"
copies = ["tomlctl/src/tasks/schema.rs:1332", "tomlctl/src/tasks/schema.rs:1352", "tomlctl/src/tasks/schema.rs:1429", "tomlctl/src/tasks/schema.rs:1837", "tomlctl/src/tasks/surfaces.rs:203", "tomlctl/src/tasks/surfaces.rs:311", "tomlctl/src/plan/schema.rs:1010", "tomlctl/src/plan/schema.rs:2151", "tomlctl/src/review/store.rs:1099"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Keeping a stored probe on an entry re-issued unchanged, and dropping probes before a comparison, once for accepts and once for premises"
copies = ["tomlctl/src/tasks/update.rs:750", "tomlctl/src/tasks/update.rs:768", "tomlctl/src/tasks/update.rs:1809", "tomlctl/src/tasks/update.rs:1821"]
home = "tomlctl/src/tasks/update.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The refusal of a status or effort outside its vocabulary"
copies = ["tomlctl/src/tasks/update.rs:1376", "tomlctl/src/tasks/add.rs:838", "tomlctl/src/tasks/schema.rs:746", "tomlctl/src/tasks/schema.rs:777"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading a file's bytes, none when it does not exist"
copies = ["tomlctl/src/tasks/snapshot.rs:217", "tomlctl/src/plan/request.rs:573"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Gathering the milestone ids in store order for the graph's groups"
copies = ["tomlctl/src/tasks/closure.rs:52", "tomlctl/src/tasks/check.rs:529", "tomlctl/src/tasks/snapshot.rs:94"]
home = "tomlctl/src/tasks/graph.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The refusal of a field no review edit reaches"
copies = ["tomlctl/src/tasks/update.rs:1734", "tomlctl/src/tasks/update.rs:1747", "tomlctl/src/tasks/update.rs:1565"]
home = "tomlctl/src/tasks/update.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Walking every task that transitively waits on one, over needs and coupling"
copies = ["tomlctl/src/tasks/graph.rs:271", "tomlctl/src/plan/emit.rs:1518"]
home = "tomlctl/src/tasks/graph.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The words for a milestone's state in the schedule"
copies = ["tomlctl/src/tasks/milestones.rs:19", "tomlctl/src/tasks/milestones.rs:23", "tomlctl/src/plan/next.rs:33", "tomlctl/src/plan/checkpoint.rs:36", "tomlctl/src/plan/checkpoint.rs:38"]
home = "tomlctl/src/tasks/milestones.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Making a task spec that holds nothing but its ref"
copies = ["tomlctl/src/tasks/update.rs:712", "tomlctl/src/tasks/add.rs:373"]
home = "tomlctl/src/tasks/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Finding a row, a spec or a finding link by its ref, written out beside the store's own lookups"
copies = ["tomlctl/src/tasks/schema.rs:628", "tomlctl/src/tasks/schema.rs:651", "tomlctl/src/tasks/update.rs:1595", "tomlctl/src/tasks/update.rs:1790", "tomlctl/src/tasks/snapshot.rs:259", "tomlctl/src/plan/emit.rs:986", "tomlctl/src/plan/emit.rs:994", "tomlctl/src/plan/emit.rs:1482", "tomlctl/src/plan/view.rs:634", "tomlctl/src/plan/milestone.rs:382", "tomlctl/src/plan/lane.rs:630", "tomlctl/src/plan/probes.rs:771"]
home = "tomlctl/src/tasks/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Finding the repository root above a flow's store by counting folders"
copies = ["tomlctl/src/layout.rs:104", "tomlctl/src/tasks/snapshot.rs:156", "tomlctl/src/plan/progress.rs:90"]
home = "tomlctl/src/layout.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "The file name of the plan store"
copies = ["tomlctl/src/lib.rs:85", "tomlctl/src/tasks/store.rs:74", "tomlctl/src/tasks/remove.rs:81", "tomlctl/src/plan/store.rs:32", "tomlctl/src/plan/progress.rs:28", "tomlctl/src/review/runs.rs:419", "tomlctl/src/flow/doctor.rs:298"]
home = "tomlctl/src/lib.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Joining ids or quoted names into a sentence, and the words for no task"
copies = ["tomlctl/src/tasks/finding.rs:25", "tomlctl/src/tasks/finding.rs:38", "tomlctl/src/tasks/finding.rs:57", "tomlctl/src/tasks/graph.rs:112", "tomlctl/src/tasks/graph.rs:403", "tomlctl/src/tasks/check.rs:189", "tomlctl/src/tasks/backlog_refs.rs:94", "tomlctl/src/plan/view.rs:1287", "tomlctl/src/plan/run_duplicates.rs:374", "tomlctl/src/plan/check/surfaces.rs:92", "tomlctl/src/plan/check/surfaces.rs:127"]
home = "tomlctl/src/tasks/finding.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Building the ref a milestone's audit trail is keyed on from its prefix and id"
copies = ["tomlctl/src/plan/lane.rs:183", "tomlctl/src/plan/milestone.rs:45", "tomlctl/src/review/target.rs:47"]
home = "tomlctl/src/tasks/schema.rs"
class = "passed-over"
shipped = true
older = true
```

## Answer

Twenty-two, worst first; the block above has every copy and home, the records below say which copy is better.

- **Six already differ.** Two rules decide whether `files` entries match, so a decision can miss a task that holds the folder. `add-many` stores an audit actor and reason untrimmed where `update` trims them. A missing milestone or task ref is `not_found` from one verb and `validation` from another. `tasks check` prints backlog findings last, `plan check` sorts them in. A blank in an id list passes in `ids` and is refused in `needs`.
- **Eight are one rule written twice or more**: what a row waits on, a spec's JSON, reading arrays of tables, probes on re-issued entries, a word outside a vocabulary, an optional file, the milestone order and the review field refusal.
- **Eight pass over a helper that exists**: the graph's downward walk, the milestone state words, an empty spec, lookups by ref, the repository root, the plan store's name, the list joiners and a milestone's trail key.
- Most belong in `tomlctl/src/tasks/schema.rs`. The first needs a decision before any edit.
- **Moving lines.** Milestone C's workers were editing this folder while I read it. Unknown row keys and the strict read flags are left out, being the work of its open task 106.

## Findings

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:798` `normal_path`; `tomlctl/src/generated.rs:329` `path_key`; `tomlctl/src/plan/claims.rs:31` `owns`
- **Source**: the three doc comments; `plan/view.rs:738` and `:782`; `plan/check.rs:666`; `review/tier.rs:407`
- **Evidence-grade**: high for the difference, medium for how often it bites
- **Finding**: needs-plan: two rules say whether two `files` entries meet; settle on the one in `claims.rs`
- **Details**: `normal_path` leaves `src//a.rs` and `src/./a.rs` alone and compares whole texts. `owns` compares canonical paths and gives a folder everything beneath it. In `bind_names` a path bind uses `owns` while a task bind, a few lines up, uses `normal_path` equality, so a decision bound to a task holding `src/` does not reach a row holding `src/a.rs`. `owns` is the better copy. `dropped_files` and `Bind::Path` are stored or parsed in the `normal_path` form, and digests are built over it, so those move with care.
- **Counter**: the exact match in `view.rs` is meant to be narrower than ownership; no comment there says so.
- **Instances**: the seven in the block are the comparisons; searched `normal_path\(`, `canonical_path\(`, `path_key\(`. Other `normal_path` calls only build a path or a digest. Complete for comparisons in `tasks`, `plan` and `review`, by reading the hits.
- **Impact on plan / report**: the first to fix, and the one that needs a decision on folders and letter case

- **Library/API or file**: `tomlctl/src/tasks/add.rs:409` `RowExtras::land`; `tomlctl/src/tasks/update.rs:996` `record_changes`; `tomlctl/src/tasks/remove.rs:346` `retire`; `tomlctl/src/plan/milestone.rs:35` `change`
- **Source**: the four bodies; `rg 'store is audited|DEFAULT_ACTOR'`
- **Evidence-grade**: high
- **Finding**: one audit row, built in four places, with the reason asked for in six
- **Details**: `update` trims `reason` and `actor` before storing. `add` tests them trimmed and stores them as given, so `" me "` is a second actor. `change` is the best shape, a constructor that takes the values and stamps the time, but it adds the milestone prefix itself. Home: a constructor and a `require_reason` on `Store` in `schema.rs`. The positional forms of `add` and `update` keep their own words, since they have no reason channel.
- **Counter**: a reader that trims both fields would hide the difference; `snapshot.rs` `change_json` prints them as stored.
- **Instances**: the twelve in the block; complete for `tomlctl/src`
- **Impact on plan / report**: one new helper, four files

- **Library/API or file**: `tomlctl/src/tasks/ready.rs:35`; `tomlctl/src/tasks/closure.rs:68`; `tomlctl/src/plan/milestone.rs:923` `milestone_index`
- **Source**: `rg 'names no milestone in the store|no milestone|names no stored milestone|unknown milestone'`
- **Evidence-grade**: high
- **Finding**: put one `unknown_milestone` beside `unknown_task` in `schema.rs` and choose one kind for it
- **Details**: `milestone_index` answers `not_found`, while `ready`, `closure`, `plan check`, `plan emit` and `plan probes` answer `validation`. `closure` is the better wording, since it lists the ids that exist. `ready` also accepts a milestone that only a row names and no entry declares, which `closure` refuses.
- **Counter**: a kind some caller branches on; the tests I read assert only the words `no milestone`.
- **Instances**: the ten in the block. Left out: `after` naming no milestone (`milestones.rs:108`, `plan/check.rs:1051`), which speaks of a stored field.
- **Impact on plan / report**: changes the `kind` some verbs report, so name it in the run note

- **Library/API or file**: `tomlctl/src/tasks/show.rs:137`; `tomlctl/src/tasks/update.rs:1758` `review_current`; `tomlctl/src/tasks/update.rs:1600` `review_edit`
- **Source**: `rg 'no task with ref|no task holds this ref|names no task in the store'`
- **Evidence-grade**: high
- **Finding**: `unknown_task` covers an id only, so each caller words a missing ref itself
- **Details**: `show` gives `not_found`, `review_current` gives `validation` for the same case, and `review_edit` uses other words again. `show.rs` is the better copy, as it matches the kind `unknown_task` gives for an id. `probes.rs:218` and `run_duplicates.rs:377` word a missing id although `unknown_task` exists.
- **Counter**: `tier.rs` returns a plain string as a reason, so it can take the words and not the error.
- **Instances**: the seven in the block; complete for these wordings
- **Impact on plan / report**: do it together with the milestone refusal

- **Library/API or file**: `tomlctl/src/tasks/dispatch.rs:259`; `tomlctl/src/plan/check.rs:80` `run`
- **Source**: both bodies; the sort at `tasks/check.rs:57`, `tasks/backlog_refs.rs:64` and `plan/check.rs:243`
- **Evidence-grade**: high
- **Finding**: grading, rendering, printing and exiting are the same lines twice, and the sort is there three times
- **Details**: `tasks check` appends the backlog findings after its own sort, so they print last. `plan check` sorts everything once, which puts `backlog/` first. That single sort at the end is the better way. Home: `finding.rs`, which already owns the shape and the severities.
- **Counter**: a reader relying on the backlog findings coming last in `tasks check`; I found none.
- **Instances**: the five in the block; complete
- **Impact on plan / report**: small; the order of `tasks check` output changes

- **Library/API or file**: `tomlctl/src/tasks/update.rs:419` in `batch_row`; `tomlctl/src/tasks/update.rs:1279` `parse_ids`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: `"ids":"1,,2"` is read as two ids, `needs=1,,2` is refused
- **Details**: `parse_ids` is the better copy, since a blank between commas is more likely a slip than meant. `batch_row` can call it and add the line.
- **Counter**: someone relies on a trailing comma in `ids`.
- **Instances**: two; `agents/correlate.rs:298` reads ids out of free text and is apart
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/graph.rs:218` `Graph::build`, and five more
- **Source**: `rg 'chain\(.*coupling|coupling\.contains'`
- **Evidence-grade**: high
- **Finding**: add `TaskRow::waits_on`, the distinct ids of `needs` and `coupling`
- **Details**: The rule that both lists are edges is written six times, so a third kind of edge would have to be added in each. `show.rs:330` `deps` is the better copy, as it drops repeats. `graph.rs` works on `Node`, which copies the two lists and can use the same helper.
- **Counter**: `plan/holders.rs:212` follows `needs` alone, on purpose, and is no copy.
- **Instances**: the six in the block; complete
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/snapshot.rs:276` `spec_json` and `:384` `row_json`; `tomlctl/src/tasks/show.rs:205` `spec_json` and `:316` `summary`
- **Source**: the four bodies
- **Evidence-grade**: medium
- **Finding**: build the snapshot's entries on `accept_json`, `premises_json` and `summary`, and add its extra keys
- **Details**: A new accept field has to be added in both files. `show.rs` is the better base, since `update.rs` compares through it too. The snapshot comment says why its shape differs: it always prints `run_by`, `covered_by` and `states`, and adds `owner` and `probeable`. Those stay as additions.
- **Counter**: the snapshot's key order is relied on; JSON readers do not, and I did not read glimpse's tests for it.
- **Instances**: the six in the block
- **Impact on plan / report**: keeps the snapshot's output as it is

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:1837` `sub_tables`; `tomlctl/src/plan/schema.rs:2151` `nested`; `tomlctl/src/review/store.rs:1099` `nested`; `tomlctl/src/tasks/surfaces.rs:311` `Reader::tables`
- **Source**: the bodies named in the block
- **Evidence-grade**: high
- **Finding**: one reader of an array of tables that hands each entry and its place to a parser
- **Details**: `review/store.rs` `nested` is the better copy: it takes the parser and names a bad entry by its index. `gate_probes`, `baseline_proofs`, `gate_pairs` and `surfaces_from_toml` in this folder all write the same steps out. Error words would settle on one form.
- **Counter**: `plan/run_note.rs` returns strings and gathers faults, so it is left out.
- **Instances**: the nine in the block; incomplete (≥9), since readers of worker notes and config files were only skimmed
- **Impact on plan / report**: touches three stores, so give it a task of its own

- **Library/API or file**: `tomlctl/src/tasks/update.rs:750` `keep_probes` and `:768` `keep_premise_probes`; `:1809` and `:1821` in `spec_value`
- **Source**: the bodies
- **Evidence-grade**: high
- **Finding**: the same rule for accepts and premises, written out for each type
- **Details**: The copies are equal. An `unprobed` method on `Accept` and on `Premise`, with one generic function over it, leaves one version of the rule.
- **Counter**: a trait costs more lines than it saves; `unprobed` alone already removes four literals.
- **Instances**: four; complete
- **Impact on plan / report**: optional

- **Library/API or file**: `tomlctl/src/tasks/update.rs:1376` `vocabulary_err`; `tomlctl/src/tasks/add.rs:838`; `tomlctl/src/tasks/schema.rs:746` and `:777`
- **Source**: `rg 'unknown (effort|status)'`
- **Evidence-grade**: high
- **Finding**: move `vocabulary_err` to `schema.rs` and let it take the subject
- **Details**: `vocabulary_err` is the better copy, since it serves both fields. `add` names the task by title because it has no id yet. The two readers in `schema.rs` raise an untagged error, which should stay so for a damaged store.
- **Counter**: none of the four words has drifted yet.
- **Instances**: four; `agents/schema.rs:619` and `plan/records.rs:135` word other stores' fields alike and could follow
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/snapshot.rs:217` `read_raw`; `tomlctl/src/plan/request.rs:573` `read_if_present`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: two equal functions; keep one in `io.rs`
- **Details**: They differ in nothing but the name, and `read_if_present` is the clearer one. `plan/target.rs:454` could use it too.
- **Counter**: none found.
- **Instances**: two, plus the near one named
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/closure.rs:52`; `tomlctl/src/tasks/check.rs:529`; `tomlctl/src/tasks/snapshot.rs:94`
- **Source**: `rg 'graph\.groups\('`
- **Evidence-grade**: high
- **Finding**: every caller of `Graph::groups` builds the same list of ids first
- **Details**: Let `groups` take the milestones, or give `Store` the ordered ids. The copies are equal; `snapshot.rs` is the shortest.
- **Counter**: the graph is kept free of the store's types; an iterator of ids keeps it so.
- **Instances**: three; complete outside tests
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/update.rs:1734` `review_stored_form` and `:1747` `review_current`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: let `ReviewTarget::parse` return the refusal
- **Details**: Two copies are word for word the same. The third, at `:1565`, is the better one, as it lists the fields that are accepted.
- **Counter**: `:1565` puts the task and field in front of its words, so it adds its own context.
- **Instances**: three; complete
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/plan/emit.rs:1518` `drop_dependents`; `tomlctl/src/tasks/graph.rs:271` `closure_down`
- **Source**: the comment on `drop_dependents`, which names the same edges
- **Evidence-grade**: medium
- **Finding**: walk the dependents with the graph, not by hand
- **Details**: `closure_down` is the better copy, being the tested engine every other verb uses. It returns an error on a cycle or a dangling edge, where the loop in `emit.rs` carries on.
- **Counter**: launch args must be built for a store whose graph is broken; I did not trace whether an earlier step refuses one.
- **Instances**: two; `plan/holders.rs:212` is apart, as said above
- **Impact on plan / report**: check that counter first

- **Library/API or file**: `tomlctl/src/tasks/milestones.rs:19`; `tomlctl/src/plan/next.rs:33`; `tomlctl/src/plan/checkpoint.rs:36`
- **Source**: `rg 'const (DONE|UNSTAMPED|UNELABORATED)'`
- **Evidence-grade**: high
- **Finding**: make the state constants visible to the plan and use them there
- **Details**: `MilestoneState::state` is a bare text, compared with words declared again in two files. A renamed state would silently never match. The constants in `milestones.rs` are the better copy, as they are what is stored in the field.
- **Counter**: none; the same words for a task's status are a different vocabulary.
- **Instances**: the five in the block; complete for `tomlctl/src/plan`
- **Impact on plan / report**: small, and worth doing early

- **Library/API or file**: `tomlctl/src/tasks/update.rs:712` `empty_spec`; `tomlctl/src/tasks/add.rs:373`
- **Source**: both bodies
- **Evidence-grade**: high
- **Finding**: use one `TaskSpec::new(ref)`, like `MilestoneSpec::new`
- **Details**: `empty_spec` is the better copy, as it has a name. Moved to `schema.rs`, both callers use it.
- **Counter**: none; the compiler catches a missing field, so the cost is only the repetition.
- **Instances**: two in shipped code; several tests build a spec by hand
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/schema.rs:628` `find_ref` and `:651` `spec_for`; `tomlctl/src/tasks/update.rs:1595` and `:1790`
- **Source**: `rg` for closures comparing `r#ref`
- **Evidence-grade**: high
- **Finding**: call the lookups that exist, and add one for finding links
- **Details**: The store's own methods are the better copies. `finding_links` has no lookup, so five places search it themselves. Some take the first link and some take all of them, so the new helper should return every one.
- **Counter**: `probes.rs:663` needs a mutable entry and stays.
- **Instances**: the twelve in the block; complete for these forms
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/layout.rs:104` `flow_data_root`; `tomlctl/src/tasks/snapshot.rs:156`; `tomlctl/src/plan/progress.rs:90`
- **Source**: `rg 'ancestors\(\)\.nth|flow_data_root'`
- **Evidence-grade**: medium
- **Finding**: ask `flow_data_root` rather than count four or three folders up
- **Details**: `flow_data_root` is the better copy: it looks for the `.claude` folder and answers none for a path outside a flow. Counting gives an unrelated folder for a store named by `--file` elsewhere.
- **Counter**: `progress.rs` checks its answer against `flow_dir` afterwards, so only the snapshot can use a wrong root.
- **Instances**: three; `backlog/schema.rs:400` counts from another store and is close
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/lib.rs:85` `SNAPSHOT_INPUTS`; `tomlctl/src/tasks/store.rs:74`; `tomlctl/src/tasks/remove.rs:81`
- **Source**: `rg '"plan\.toml"'`
- **Evidence-grade**: high
- **Finding**: name `plan.toml` once
- **Details**: `snapshot.rs` already takes the name from `SNAPSHOT_INPUTS`, which is the better way, though a named constant would read better than an index.
- **Counter**: lists that spell out several stores, such as `plan/approve.rs:41` and `store_guard.rs:169`, may read better with the literals.
- **Instances**: the seven in the block; those lists are left out
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/tasks/finding.rs:38` `join_ids`, `:57` `quoted_list`, `:25` `NO_TASK`
- **Source**: `rg 'u32::to_string|"no task"'`
- **Evidence-grade**: high
- **Finding**: use the joiners and the constant where lists are still put together by hand
- **Details**: The helpers in `finding.rs` are the better copies, since they also say what an empty list reads as. `view.rs` `id_list` is `join_ids` with an empty text for none.
- **Counter**: none.
- **Instances**: the eleven in the block; `backlog_refs.rs` repeats the literal at 113, 129 and 144 too
- **Impact on plan / report**: small

- **Library/API or file**: `tomlctl/src/plan/lane.rs:183` `milestone_ref`; `tomlctl/src/plan/milestone.rs:45`; `tomlctl/src/review/target.rs:47`
- **Source**: `rg 'MILESTONE_REF_PREFIX'`
- **Evidence-grade**: high
- **Finding**: move `milestone_ref` beside the prefix in `schema.rs`
- **Details**: `lane.rs` has the only named form, so it is the better copy.
- **Counter**: the text in `review/target.rs` names a record in a finding, and could change apart from the trail's key.
- **Instances**: three; complete
- **Impact on plan / report**: small

Coverage: read the non-test part of all 22 files of the folder in full, the owners entries touching it (their list was cut at 9,000 characters, so the last ones were not seen), the C duplicate note, and every function cited outside the folder. Tests in the folder were not compared with each other, so a repeated fixture may be missed. No build or test was run. Lines were read again shortly before writing, but the working tree was being edited. Ruled out: `slug::dedupe_refs` beside `unique_ref`, documented as different; the status and effort lists in `capabilities.rs`, held to the vocabularies by a test; `plan/emit.rs` `EXECUTORS` beside the one in `add.rs`, a smaller set with its own meaning; the loops over a milestone's rows, a single filter; the started tests of `plan/drift.rs` and `remove.rs`, wider on purpose; `FenceState`, already shared; `plan/note_sources.rs:195`, which also trims a worker's text; `glimpse`'s status colours. Already fixed or being fixed by milestone C: starting a worker's row, `lf`, unknown row keys and the strict read flags.
