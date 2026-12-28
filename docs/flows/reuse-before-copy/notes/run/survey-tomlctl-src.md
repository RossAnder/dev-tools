Verdict: 41 duplicates in shipped code, five of which already behave differently: the registry's own write pipeline, which writes into an unmigrated repository that `mutate_doc` refuses (`tomlctl/src/flow/active.rs:392`), what counts as a code fence (`tomlctl/src/plan/run_note.rs:156`), how a config's path glob is read (`tomlctl/src/review/survey.rs:355`), reading a flow's brief (`tomlctl/src/review/target.rs:79`) and which environment names the home folders (`tomlctl/src/review/catalogue.rs:2116`).

```toml sources
read_at = "1abdb14d04d9dc7f246386a2ac399207f58a175b"
dirty = [
  "glimpse/src/setup.rs",
  "glimpse/src/transcript.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/agents/transcript.rs",
  "tomlctl/src/backlog/edit.rs",
  "tomlctl/src/backlog/schema.rs",
  "tomlctl/src/backlog/seen.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/config_fields.rs",
  "tomlctl/src/convert.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/flow/doctor.rs",
  "tomlctl/src/flow/init.rs",
  "tomlctl/src/flow/resolve.rs",
  "tomlctl/src/flow/schema.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/gate/run_dir.rs",
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/gate/runner/cargo.rs",
  "tomlctl/src/gate/runner/cheap.rs",
  "tomlctl/src/gate/runner/js.rs",
  "tomlctl/src/gate/runner/mod.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/integrity.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/layout.rs",
  "tomlctl/src/ledgers.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/plan/authored.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/records.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/schema_request.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/repo_files.rs",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/catalogue.rs",
  "tomlctl/src/review/cells/mod.rs",
  "tomlctl/src/review/cells/propose.rs",
  "tomlctl/src/review/cover.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/stats.rs",
  "tomlctl/src/review/store.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/review/target.rs",
  "tomlctl/src/review/triage.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/surfaces.rs",
  "tomlctl/src/time.rs",
]

[[source]]
path = "tomlctl/src/flow/active.rs"
line = 392
claim = "mutate_active takes the lock, guards, reads, rechecks and writes by itself, and never calls layout::check_store_path when the registry is missing"

[[source]]
path = "tomlctl/src/io.rs"
line = 1081
claim = "mutate_doc is the shared write pipeline, and calls check_store_path before it takes the lock"

[[source]]
path = "tomlctl/src/flow/init.rs"
line = 117
claim = "bootstrap_seeded_store is a third lock, guard and recheck sequence without the layout check"

[[source]]
path = "tomlctl/src/flow/doctor.rs"
line = 495
claim = "The registry prune writes the pipeline out once more"

[[source]]
path = "tomlctl/src/layout.rs"
line = 211
claim = "check_store_path refuses a store path in a repository with flow data and no stamp"

[[source]]
path = "tomlctl/src/plan/run_note.rs"
line = 156
claim = "fence_open refuses a fence indented more than three spaces; string date reading of fetched_at is at line 428"

[[source]]
path = "tomlctl/src/tasks/markdown.rs"
line = 32
claim = "opens_fence accepts a fence at any indent"

[[source]]
path = "tomlctl/src/generated.rs"
line = 73
claim = "path_glob folds case, stops `*` at `/`, ignores a leading `./`, and says every config reads a glob so"

[[source]]
path = "tomlctl/src/review/survey.rs"
line = 355
claim = "Signal globs are built with a bare Glob::new; list_tracked is at 563 and line_count at 636"

[[source]]
path = "tomlctl/src/review/target.rs"
line = 79
claim = "brief_value refuses a brief that is not UTF-8"

[[source]]
path = "tomlctl/src/plan/target.rs"
line = 441
claim = "brief_text reads the same brief lossily; current is at 249 and record_digest at 384"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 64
claim = "A second lossy brief_text"

[[source]]
path = "tomlctl/src/review/catalogue.rs"
line = 2116
claim = "claude_dir reads only CLAUDE_CONFIG_DIR through the invocation's environment; within is at 1314"

[[source]]
path = "tomlctl/src/agents/transcript.rs"
line = 150
claim = "from_env reads USERPROFILE and HOME through the invocation's environment"

[[source]]
path = "tomlctl/src/plan/checkpoint.rs"
line = 124
claim = "all_upstream follows the direct milestone order to its end"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 1804
claim = "The same walk as a closure; milestone_scope writes it a third time at 144"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 64
claim = "upstream inserts each `after` as named, without following it"

[[source]]
path = "tomlctl/src/plan/gate/verdict.rs"
line = 491
claim = "Reads the direct sets as all that comes before a milestone"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 765
claim = "PlanMilestoneAddArgs; PlanMilestoneUpdateArgs at 910 declares the same flags again"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 1005
claim = "The first of three blocks that drop entries of a removed gate; add is at 581 and update at 704"

[[source]]
path = "tomlctl/src/plan/records.rs"
line = 167
claim = "decide; contract at 317 and handover_set at 607 repeat its batch loop"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 120
claim = "The vocabulary macro; records at 1010, nested at 2151, mint_id at 890"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 19
claim = "The str_enum macro, which writes the same three functions and also ALL and Ord"

[[source]]
path = "tomlctl/src/plan/gate/blocks.rs"
line = 258
claim = "Repeats gate::run_dir::parse_ids word for word"

[[source]]
path = "tomlctl/src/gate/run_dir.rs"
line = 728
claim = "parse_ids; typed readers at 637 to 668 and the bounds of timeout_s, retry and rerun_max_s at 358 to 418"

[[source]]
path = "tomlctl/src/union_find.rs"
line = 5
claim = "The shared root and union"

[[source]]
path = "tomlctl/src/review/stats.rs"
line = 1203
claim = "cluster_root is union_find::root under another name"

[[source]]
path = "tomlctl/src/integrity.rs"
line = 51
claim = "hex_lower, which three gate sites write by hand"

[[source]]
path = "tomlctl/src/review/mod.rs"
line = 207
claim = "distinct_ids, already the one reader for triage and apply"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 616
claim = "Its own comment says it is the same predicate as the private one in items"

[[source]]
path = "claude/skills/tomlctl/references/gates-config.md"
line = 44
claim = "Documents case folding and `*` stopping at `/` for config globs"

[[source]]
path = "tomlctl/tests/layout_stamp.rs"
line = 67
claim = "States that an unmigrated repository is refused at every store verb, and does not cover flow active add"
```

```toml duplicates
[[duplicate]]
what = "The write pipeline of a store: lock, guard, verify, read or seed, edit, recheck, write; the copies outside io.rs leave out the layout-stamp check"
copies = ["tomlctl/src/io.rs:1081", "tomlctl/src/flow/active.rs:392", "tomlctl/src/flow/init.rs:117", "tomlctl/src/flow/doctor.rs:495"]
home = "tomlctl/src/io.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Which line opens and closes a fenced code block: one copy refuses a fence indented more than three spaces, the other takes any indent"
copies = ["tomlctl/src/plan/run_note.rs:156", "tomlctl/src/plan/run_note.rs:174", "tomlctl/src/tasks/markdown.rs:32", "tomlctl/src/tasks/markdown.rs:46"]
home = "tomlctl/src/tasks/markdown.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "How a path glob in a project config is read: folded case and `*` stopping at `/` in one place, neither in the review's configs"
copies = ["tomlctl/src/generated.rs:73", "tomlctl/src/review/survey.rs:355", "tomlctl/src/review/fields.rs:1394", "tomlctl/src/review/catalogue.rs:1761", "tomlctl/src/review/catalogue.rs:2076"]
home = "tomlctl/src/generated.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Reading a flow's brief as text with CRLF as LF: one copy refuses a brief that is not UTF-8, two read it lossily"
copies = ["tomlctl/src/review/target.rs:79", "tomlctl/src/plan/target.rs:441", "tomlctl/src/plan/view.rs:64"]
home = "tomlctl/src/plan/store.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Reading CLAUDE_CONFIG_DIR, CODEX_HOME, USERPROFILE and HOME to find the Claude and Codex folders; one copy skips the invocation's environment for the last two"
copies = ["tomlctl/src/review/catalogue.rs:2116", "tomlctl/src/agents/transcript.rs:55", "tomlctl/src/agents/transcript.rs:150", "glimpse/src/config.rs:695", "glimpse/src/transcript.rs:38", "glimpse/src/setup.rs:517", "xtask/src/migrate_transcripts.rs:90"]
home = "tomlctl/src/agents/transcript.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Following the direct milestone order to every milestone upstream"
copies = ["tomlctl/src/plan/checkpoint.rs:124", "tomlctl/src/plan/check.rs:144", "tomlctl/src/plan/check.rs:1804"]
home = "tomlctl/src/tasks/milestones.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Opening a lock file and retrying it until the timeout, once exclusive and once shared"
copies = ["tomlctl/src/io.rs:1416", "tomlctl/src/io.rs:1510"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Whether a canonical path lies under the repository's .claude folder"
copies = ["tomlctl/src/io.rs:1334", "tomlctl/src/io.rs:1604", "tomlctl/src/io.rs:1767", "tomlctl/src/io.rs:2167"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The flags of a milestone, their help, and turning them into checked values, for add and again for update"
copies = ["tomlctl/src/cli/types/plan.rs:765", "tomlctl/src/cli/types/plan.rs:910", "tomlctl/src/plan/milestone.rs:581", "tomlctl/src/plan/milestone.rs:704"]
home = "tomlctl/src/cli/types/plan.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Dropping the entries keyed on a gate the new gate list no longer holds"
copies = ["tomlctl/src/plan/milestone.rs:1005", "tomlctl/src/plan/milestone.rs:1032", "tomlctl/src/plan/milestone.rs:1059"]
home = "tomlctl/src/plan/milestone.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Looking up the current value of a record target, once to return it and once to digest it"
copies = ["tomlctl/src/plan/target.rs:249", "tomlctl/src/plan/target.rs:384"]
home = "tomlctl/src/plan/target.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "A closed set of words as an enum with its list, as_str and parse: two macros and five hand-written enums"
copies = ["tomlctl/src/plan/schema.rs:120", "tomlctl/src/review/fields.rs:19", "tomlctl/src/tasks/schema.rs:709", "tomlctl/src/tasks/schema.rs:753", "tomlctl/src/agents/schema.rs:274", "tomlctl/src/agents/schema.rs:296", "tomlctl/src/agents/schema.rs:315"]
home = "tomlctl/src/vocabulary.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading an optional array of tables from a store, with an error that names the key and the index"
copies = ["tomlctl/src/plan/schema.rs:1010", "tomlctl/src/plan/schema.rs:2151", "tomlctl/src/review/store.rs:565", "tomlctl/src/review/store.rs:1099", "tomlctl/src/tasks/schema.rs:1429", "tomlctl/src/tasks/schema.rs:1837", "tomlctl/src/tasks/schema.rs:1873", "tomlctl/src/tasks/surfaces.rs:203", "tomlctl/src/agents/schema.rs:627"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Splitting git's NUL-separated output into paths, two of the copies being the same listing of tracked files"
copies = ["tomlctl/src/gate/base.rs:396", "tomlctl/src/gate/run_list.rs:523", "tomlctl/src/plan/task_check.rs:793", "tomlctl/src/repo_files.rs:77", "tomlctl/src/review/runs.rs:572", "tomlctl/src/review/runs.rs:611", "tomlctl/src/review/bounds.rs:275", "tomlctl/src/review/cells/mod.rs:89", "tomlctl/src/review/survey.rs:563", "tomlctl/src/flow/tracking.rs:382"]
home = "tomlctl/src/git_stdin.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The package launchers such as npx and pnpm exec, and stepping over one and its flags"
copies = ["tomlctl/src/gate/runner/cheap.rs:28", "tomlctl/src/gate/runner/cheap.rs:58", "tomlctl/src/gate/runner/js.rs:60", "tomlctl/src/gate/runner/js.rs:228"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading a typed key of a TOML table, with the bounds of timeout_s, retry and rerun_max_s written in both the gates config and a run's list file"
copies = ["tomlctl/src/config_fields.rs:23", "tomlctl/src/config_fields.rs:34", "tomlctl/src/gate/run_dir.rs:637", "tomlctl/src/gate/run_dir.rs:358", "tomlctl/src/gates_config.rs:306"]
home = "tomlctl/src/config_fields.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Applying a batch of plan records: refusing ids under --new, upserting each row, and reporting ids and updated"
copies = ["tomlctl/src/plan/records.rs:167", "tomlctl/src/plan/records.rs:317", "tomlctl/src/plan/records.rs:607"]
home = "tomlctl/src/plan/records.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "What an unchanged, stale or refused judgement does to a triage outcome, before the lock and again inside it"
copies = ["tomlctl/src/review/triage.rs:862", "tomlctl/src/review/triage.rs:928"]
home = "tomlctl/src/review/triage.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading the id of a backlog batch row, and refusing a second row with the same id"
copies = ["tomlctl/src/backlog/edit.rs:294", "tomlctl/src/backlog/triage.rs:703", "tomlctl/src/backlog/seen.rs:180"]
home = "tomlctl/src/items/ndjson.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Minting a plan record's id one past the highest row and the high-water mark"
copies = ["tomlctl/src/plan/schema.rs:890", "tomlctl/src/plan/schema_request.rs:122"]
home = "tomlctl/src/plan/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Writing a spec's accept entries and premises as JSON"
copies = ["tomlctl/src/tasks/show.rs:223", "tomlctl/src/tasks/show.rs:257", "tomlctl/src/tasks/snapshot.rs:276"]
home = "tomlctl/src/tasks/show.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The pattern of a flow slug"
copies = ["tomlctl/src/flow/init.rs:36", "tomlctl/src/flow/init.rs:50", "tomlctl/src/agents/correlate.rs:258", "tomlctl/src/agents/correlate.rs:263", "tomlctl/src/agents/correlate.rs:272"]
home = "tomlctl/src/flow/init.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The file names tasks.toml, plan.toml and agents.toml, spelt out where layout.rs names only context.toml and review.toml"
copies = ["tomlctl/src/lib.rs:85", "tomlctl/src/io.rs:861", "tomlctl/src/io.rs:913", "tomlctl/src/store_guard.rs:166", "tomlctl/src/agents/schema.rs:35", "tomlctl/src/plan/store.rs:32", "tomlctl/src/plan/progress.rs:28", "tomlctl/src/plan/approve.rs:40", "tomlctl/src/flow/init.rs:180", "tomlctl/src/flow/doctor.rs:297", "tomlctl/src/tasks/store.rs:74", "tomlctl/src/tasks/remove.rs:81", "tomlctl/src/review/runs.rs:419", "tomlctl/src/review/cover.rs:145", "tomlctl/src/review/cells/propose.rs:222", "tomlctl/src/review/target.rs:31"]
home = "tomlctl/src/layout.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Which characters make a path a glob"
copies = ["tomlctl/src/generated.rs:149", "tomlctl/src/generated.rs:261", "tomlctl/src/design/mod.rs:515", "tomlctl/src/gate/run_list.rs:1712", "tomlctl/src/agents/audit.rs:421"]
home = "tomlctl/src/generated.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading the bytes of a file that may be missing"
copies = ["tomlctl/src/tasks/snapshot.rs:217", "tomlctl/src/plan/request.rs:573", "tomlctl/src/inputs.rs:183", "tomlctl/src/ledgers.rs:86"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Reading a file as lossy text with CRLF as LF"
copies = ["tomlctl/src/plan/authored.rs:158", "tomlctl/src/plan/target.rs:452", "tomlctl/src/review/add.rs:670", "tomlctl/src/review/query.rs:547"]
home = "tomlctl/src/io.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Writing an optional list of texts or tables into a TOML table, left out when empty"
copies = ["tomlctl/src/tasks/surfaces.rs:326", "tomlctl/src/tasks/surfaces.rs:332", "tomlctl/src/review/store.rs:1164", "tomlctl/src/review/store.rs:1177", "tomlctl/src/plan/schema_request.rs:224"]
home = "tomlctl/src/tasks/schema.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Trimming the ids given on the command line, and dropping blanks and repeats"
copies = ["tomlctl/src/review/mod.rs:207", "tomlctl/src/review/reproduce.rs:311", "tomlctl/src/review/select.rs:73", "tomlctl/src/plan/request.rs:743"]
home = "tomlctl/src/cli/types/shared.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Bytes as lowercase hex, twice inside the same 16-digit digest of a canonical path"
copies = ["tomlctl/src/integrity.rs:51", "tomlctl/src/gate/run_list.rs:466", "tomlctl/src/gate/base.rs:142", "tomlctl/src/gate/run.rs:160"]
home = "tomlctl/src/integrity.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Whether a repo-relative path is a folder or lies under it"
copies = ["tomlctl/src/plan/claims.rs:31", "tomlctl/src/review/catalogue.rs:1314", "tomlctl/src/review/query.rs:492", "tomlctl/src/review/bounds.rs:494", "tomlctl/src/gate/run_list.rs:473", "tomlctl/src/flow/tracking.rs:69", "tomlctl/src/gate/runner/cargo.rs:543"]
home = "tomlctl/src/generated.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Matching a path against a git :(glob) pathspec, a plain entry covering what is under it"
copies = ["tomlctl/src/review/cells/mod.rs:107", "tomlctl/src/review/query.rs:472"]
home = "tomlctl/src/review/cells/mod.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Whether a JSON value counts as empty"
copies = ["tomlctl/src/items/mod.rs:136", "tomlctl/src/backlog/schema.rs:619", "tomlctl/src/ledgers.rs:171"]
home = "tomlctl/src/convert.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Removing a file that may be missing"
copies = ["tomlctl/src/gate/run.rs:245", "tomlctl/src/gate/run_list.rs:1869", "tomlctl/src/plan/critique.rs:644"]
home = "tomlctl/src/io.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Reading the ids file beside a gate log"
copies = ["tomlctl/src/gate/run_dir.rs:728", "tomlctl/src/plan/gate/blocks.rs:258"]
home = "tomlctl/src/gate/run_dir.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Counting a file's lines, an unterminated last one included"
copies = ["tomlctl/src/review/survey.rs:636", "tomlctl/src/review/runs.rs:618"]
home = "tomlctl/src/review/survey.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Finding and joining the groups of a union-find"
copies = ["tomlctl/src/union_find.rs:5", "tomlctl/src/review/stats.rs:1203"]
home = "tomlctl/src/union_find.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Whether a shell word is a VAR=value assignment"
copies = ["tomlctl/src/gate/runner/mod.rs:1523", "tomlctl/src/agents/audit.rs:1208"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Quoting a word for a shell, bare when nothing in it is special"
copies = ["tomlctl/src/gate/runner/mod.rs:1533", "tomlctl/src/plan/task_check.rs:712"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Folding backslashes and dropping a leading ./ from a path"
copies = ["tomlctl/src/tasks/schema.rs:798", "tomlctl/src/plan/note_sources.rs:195"]
home = "tomlctl/src/tasks/schema.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Reading a date that is native or quoted"
copies = ["tomlctl/src/time.rs:84", "tomlctl/src/plan/run_note.rs:428"]
home = "tomlctl/src/time.rs"
class = "passed-over"
shipped = true
older = true

[[duplicate]]
what = "Reading status, branch and scope from a context.toml"
copies = ["tomlctl/src/flow/schema.rs:112", "tomlctl/src/flow/resolve.rs:384"]
home = "tomlctl/src/flow/schema.rs"
class = "passed-over"
shipped = true
older = true
```

## Answer

Fix the five that differ first; the first is a fault today, and the glob one needs the user's word because it changes what a project's config matches.

1. **Store writes.** Move `flow active`, `flow init` and the doctor's prune onto the pipeline in `io.rs`. `flow active add` wrote into an unmigrated scratch repository, and the next call then refused it.
2. **Fences, config globs, the brief, the home folders.** One reader each, in the homes the block names.
3. **Rules written twice.** Worst are the milestone order walk (three copies, and `plan/gate/verdict.rs:491` reads the set without walking it), the lock loop, the milestone flags, and the word enums and table readers of the four stores.
4. **Helpers passed over.** Fourteen small moves, each a call to a function that exists. They are cheap, and safe to do in one pass per folder.

The working tree was being edited while I read. Fix tasks 104 and 112 of this flow were running, so I left out what they hold (git calls, `lf`, the latest implement run, a proposal's date) and what tasks 103 to 111 had just merged. Re-read an anchor before using it. Other survey notes exist for the backlog, plan, review and tasks folders, so expect overlap.

## Findings that differ

- **Library/API or file**: `tomlctl/src/flow/active.rs:392`, `mutate_active`
- **Source**: scratch repository with `.claude/flows/a/tasks.toml` and no stamp, installed `tomlctl`: `flow active add --slug a` printed `{"ok":true,...}` and wrote `active-flow.toml`; `flow active add --slug b` then failed with `holds flow stores but no .claude/layout.toml stamp`
- **Evidence-grade**: high
- **Finding**: The registry has its own copy of the store write pipeline, and it skips the layout check when the registry file does not exist yet.
- **Details**: `io::mutate_doc` (`io.rs:1081`) calls `layout::check_store_path` before the lock and is the better copy. `mutate_active` can be `mutate_doc` with `OnMissing::Create(empty_doc())`. `bootstrap_seeded_store` (`flow/init.rs:117`) and the prune (`flow/doctor.rs:495`) are the other two; the prune reads an existing file, so it is refused by `read_toml_with_source`. `tests/layout_stamp.rs:67` claims the refusal for every store verb but does not try this one.
- **Counter**: Wrong if registering a flow in an unmigrated repository is wanted; I found no comment, test or document saying so.
- **Impact on plan / report**: a fix with a test, not only a merge.

- **Library/API or file**: `tomlctl/src/tasks/markdown.rs:32`, `opens_fence`
- **Source**: `tomlctl/src/plan/run_note.rs:156`; `tomlctl/src/plan/check.rs:412`
- **Evidence-grade**: high
- **Finding**: A fence indented four or more spaces is a fence to the heading scanners and plain text to the note reader.
- **Details**: `FenceState` serves the brief, design files, design passages and the review catalogue. The note's copy is the better one: it holds the indent to three, as `atx_heading` already does for headings. Keep `FenceState` as the interface, take the note's two predicates under it, and have `opens_fence` hand back the info string so `find_block` can use it.
- **Counter**: Wrong if a document relies on a deeper fence, as inside a list; then a `#` line in such a block would start to read as a heading, so check the stored briefs first.
- **Impact on plan / report**: small, one home.

- **Library/API or file**: `tomlctl/src/generated.rs:73`, `path_glob`
- **Source**: `tomlctl/src/review/survey.rs:355`, `tomlctl/src/review/fields.rs:1394`, `tomlctl/src/review/catalogue.rs:2076`; `claude/skills/tomlctl/references/gates-config.md:44`
- **Evidence-grade**: medium, since I read the code and did not run two globs side by side
- **Finding**: needs-plan. The review's signal, routing and scope globs are case-sensitive and let `*` cross `/`, while `path_glob` says every config reads a glob the other way.
- **Details**: `path_glob` is the better copy, being the documented rule. Moving the review onto it narrows a `src/*.rs` to one level and folds case, so a project's own review config can match differently. `flow/resolve.rs:540` also reads a flow's `scope` with a bare `Glob::new`, where the review reads the same field as a git pathspec.
- **Counter**: Wrong if the review's wider match is relied on; the `review-lenses` skill documents only `**/`, so it does not say.
- **Impact on plan / report**: ask the user, since a present config may match less.

- **Library/API or file**: `tomlctl/src/review/target.rs:79`, `brief_value`
- **Source**: `tomlctl/src/plan/target.rs:441`, `tomlctl/src/plan/view.rs:64`
- **Evidence-grade**: high
- **Finding**: A brief that is not UTF-8 is refused by the review's target reader and read with replacement characters by the digest and the view.
- **Details**: One `brief_text` belongs beside `read_brief` in `plan/store.rs`. The strict copy is the better one where an edit is written back, because a lossy read would store the replacement characters. The view needs the raw bytes too, for the approval digest.
- **Counter**: Wrong if the view must still open a broken brief; then keep one function with the choice as its argument.
- **Impact on plan / report**: no user loses anything on a UTF-8 brief.

- **Library/API or file**: `tomlctl/src/review/catalogue.rs:2116`, `claude_dir`
- **Source**: `tomlctl/src/agents/transcript.rs:55` and `:150`; `tomlctl/src/invocation.rs:199`
- **Evidence-grade**: high for the code, low for any user meeting it
- **Finding**: Seven sites read the same variables to find the same folders, and one of them ignores the invocation's environment for `USERPROFILE` and `HOME`.
- **Details**: The transcript module is the better home: it owns the two pure rules already and reads every variable through `env_var_os`. Give it `claude_dir()`, `default_claude_dir()` and `codex_home()` that glimpse and xtask call. The status line's copy of `claude_dir_from` stays, since that crate does not link tomlctl.
- **Counter**: The difference shows only while an `Invocation` overlay is installed, so an ordinary command never sees it.
- **Impact on plan / report**: low urgency, worth doing when the file is open.

## Rules written twice

Each line gives the better copy and why. All are graded high from the code at the lines in the block; the Counter for each is that the copies are meant to change apart, for which I found no comment or test, except where said.

- **Milestone order.** `all_upstream` in `plan/checkpoint.rs` is the better copy: named, documented and over the whole map. Move it beside `upstream` in `tasks/milestones.rs`. Its comment says a milestone reached only through another's `after` counts as upstream; `plan/gate/verdict.rs:491` uses the direct set, so it may name such a milestone as still to come. I inferred that and did not reproduce it.
- **Lock loop.** The copies are equal but for the try call and the wording. Keep the exclusive one, which already takes the lock path as an argument, and pass it the try function.
- **Under `.claude`.** Four checks in `io.rs` build the same canonical folder and compare. `guard_write_path` is the fullest. Lift the comparison out and keep each message where it is.
- **Milestone flags.** Update's help is the add's text with a sentence on replacing. One flattened struct of the shared flags, and one function from it to checked values, would serve both. needs-plan, since the help differs per verb. Counter: clap shows one help per field, so either the text covers both verbs or update sets its own.
- **Gate-keyed lists.** Probes, reruns and locks each repeat the same prune in one function; one generic over the entry's gate does all three.
- **Record targets.** `record_digest` answers an absent record with `None` where `current` refuses. Keep one lookup returning an option, with `current` turning `None` into its refusal.
- **Word enums.** `str_enum!` is the fuller macro (it adds `ALL` and an order); `vocabulary!` adds the trait the store readers need. Merge them in a new `tomlctl/src/vocabulary.rs` and declare the five hand-written enums with it.
- **Table readers.** `records` and `nested` in `plan/schema.rs` are the better pair: generic, and their errors name the index. `review/store.rs` adds the row's id to the label, which is worth keeping. The home is `tasks/schema.rs`, which the plan and agents schemas already import from.
- **NUL lists.** `nul_split` in `gate/base.rs` is the better copy, being named and working on bytes; it belongs in `git_stdin.rs`. The two `list_tracked` differ on purpose when git fails (one empty, one an error), so keep the error and let the cells caller default it.
- **Launchers.** `cheap.rs` holds the fuller list and `js.rs` a subset. Share the list and the step over flags; each runner keeps its test of the word that follows.
- **Typed keys.** `config_fields.rs` is the better copy: it trims, refuses blanks and names the key. Add its number and flag readers, and keep the bounds of `timeout_s`, `retry` and `rerun_max_s` once. Counter: a run's list file is written by tomlctl, so refusing blanks there could reject an empty `source`; that key needs the looser reader.
- **Record batches.** One function taking the upsert replaces three loops in `plan/records.rs`.
- **Triage steps.** The two matches in `convert` do the same to the outcome; one helper that returns whether to go on removes the second.
- **Batch ids.** `edit.rs` and `triage.rs` are equal; `seen.rs` allows a repeat on purpose, so share the id reader and keep the repeat check a second call.
- **Plan ids.** `mint_id` and `mint_request_id` are equal but for where the rows come from; pass the prefix and the ids.
- **Spec as JSON.** `show.rs` is the better home. The snapshot documents that it always writes three keys and adds two, so it should start from the shown entry and add them. Counter: the key order of the snapshot would change.
- **Slug pattern.** Keep it as a constant in `flow/init.rs` and build the three dispatch patterns from it, as the third already does with the store name.
- **Store file names.** `layout.rs` already holds two of the five names. Counter: the block's list is of shipped sites only; many tests spell the names too, which is right for tests.
- **Glob characters.** One `is_glob` beside `path_glob`.
- **Missing files.** `read_raw` in `tasks/snapshot.rs` and `read_if_present` in `plan/request.rs` are equal. Move one to `io.rs`; `inputs.rs` and `ledgers.rs` then lose their own match.
- **Lossy text.** `read_text` in `plan/authored.rs` is the better copy, since it says why a read failed; `add.rs` and `query.rs` drop the error.
- **Optional lists.** `put_tables` in `tasks/surfaces.rs` is the better copy, taking the entries and the writer; `plan/schema.rs` and `schema_request.rs` write it out by hand many times. Its `put_texts` also folds line ends, which the review's copy does not, so that stays a choice.

## Helpers passed over

- **Ids given.** `distinct_ids` is the better copy, built on `convert::distinct`. The plan cannot reach it in `review/mod.rs`, so the trimming belongs with the id list in `cli/types/shared.rs`.
- **Hex.** `hex_lower` is the better copy and says why. The gate's base folder and job name also share the digest of a canonical path; that can be one function.
- **Under a folder.** `within` in `review/catalogue.rs` is the better plain test, since it refuses an empty folder; `claims::owns` is the same over canonical forms and should call it. `generated.rs` already owns the canonical form.
- **Pathspecs.** `PathSet` is the better copy, holding many entries. `Within` needs its error for a bad `--in`, which `PathSet::new` swallows; a constructor that returns it serves both.
- **Empty JSON, removing a file, ids file, line count, date, path folding.** The copies are equal, and the block names the one to keep. For the date, `as_date` plus a check that it holds a day covers the note.
- **Union-find.** `union_find.rs` is the better copy, since its lowest index wins and the result does not depend on order. `review/stats.rs` only counts groups, so no figure changes.
- **Assignments.** The runner's is the better base; the audit also wants closed quotes, which it can add after the call.
- **Shell words.** The two sets of bare characters are the same. `plan/probes.rs:442` always quotes and refuses a NUL, so it stays.
- **context.toml.** `FlowProjection` is the better copy; `resolve.rs` reads the same keys by hand.

Coverage: read in full, none of the large files; the folder is about 169,000 lines with its tests, 215 modules besides the files at its root. I indexed every function of `tomlctl/src`, `glimpse/src`, `xtask/src` and `statusline/src`, compared all shipped `tomlctl/src` bodies by shape (whole functions, then runs of 38 tokens), listed same-named functions and repeated literals, and read the code at every line cited here. A copy that shares neither shape, name nor wording can have been missed, so this list is a floor. Checks run: the scratch repository above; `tomlctl owners list --touching tomlctl/src`; the open backlog, which holds none of these. Ruled out: TOML and JSON twins such as `set_at_path` and `navigate` (different types, documented as twins); the two slug rules of `flow` (`active.rs:294` says why the registry's is looser); the query engine's batch and streaming paths (documented mirror, sharing its pipeline); `flow list` and `flow resolve` each walking the flows (one reports bad files, one skips them); `latest_gate` in `progress.rs` (reads folders, not the store); the per-runner log patterns; the three probe recorders in `plan/probes.rs` (alike in outline, with different keys and rules); `claude_dir_from` in the status line (no link to tomlctl).
