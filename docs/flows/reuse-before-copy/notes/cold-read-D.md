Verdict: a worker could carry milestone D out as written; no point stops it, and one false premise (task 181, F233) needs a corrected clause.

```toml sources
read_at = "9522599a4111975897aa3d54f4f1c1ffaf98670d"
dirty = []

[[source]]
path = "claude/skills/plan-engine/scripts/fanout-check.sh"
line = 124
claim = "the paths a HEAD move may touch are the excludes, the notes, this flow's store, its run notes and the backlog store; other flows' directories are not among them"

[[source]]
path = "claude/skills/plan-engine/scripts/fanout-check.sh"
line = 84
claim = "other flows with an open run are left out of the status, diff and untracked captures only"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-executor.md"
line = 42
claim = "the lens tells the executor to list and open the milestone's other tasks"

[[source]]
path = "claude/skills/review-lenses/methods/dry-run.md"
claim = "step 1 forbids reading other tasks"

[[source]]
path = "claude/skills/review-lenses/lenses/contrarian.md"
line = 64
claim = "advisories over the cap of three are named in the coverage note"

[[source]]
path = "claude/skills/review-method/SKILL.md"
line = 195
claim = "a rule-out is a candidate judged deliberate or harmless"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1949
claim = "an existing case expects a shell to be found in a Windows path with backslashes"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1582
claim = "lex ends a single-quoted run at the next quote, with no case for the escaped form"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1354
claim = "Nesting knows the escaped quote"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1078
claim = "apply_base behaves as F504 says"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 431
claim = "a command whose targets are all new is marked skip before its log is read, as F505 says"

[[source]]
path = "tomlctl/src/plan/gate/verdict.rs"
line = 173
claim = "round_outcome behaves as F196 says"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 33
claim = "the setup tier F194 documents exists"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 29
claim = "ids widen to 16 digits, as F189 says"

[[source]]
path = "tomlctl/src/backlog/schema.rs"
line = 94
claim = "the evidence audit's four prose fields, as F512 says"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 423
claim = "the stored form of a capture state's name; a Rust function no script can call"

[[source]]
path = "tomlctl/src/flow/active.rs"
line = 398
claim = "upsert_entry replaces the first row only, as task 188 says"
```

## Unactionable points

None.

## False premises

1. **Task 181, F233.** Claim: "with any `--exclude`, HEAD may also move through commits touching only those paths and the run notes", where "those paths" is the list just given, which includes "both flow directories of every other slug with an open plan run". The script does not allow that. `tolerated` (`claude/skills/plan-engine/scripts/fanout-check.sh:124-125`) holds the excludes, the note paths, `.claude/flows/<slug>`, `docs/flows/<slug>/notes/run` and the backlog store with its sidecar. Other flows' directories are added to `specs` only (line 84), so uncommitted writes there are ignored, while a commit touching them still fails the check. Correction: say that a HEAD move may touch the same paths less the other flows' directories. The task tells the worker to read both arrays and says the code decides, so this is likely to be caught, but the text given is wrong as it stands.

## Check commands

- **Worker-run accept checks, tasks 163 to 187, and `test ! -e claude/config/statusline.fish`.** Each was run as written. Every one exited 1 and printed nothing. That is right for a forward check before its change, and each quoted text was found or missing for the stated reason. None is vacuous.
- **`tomlctl review reproduce-status --flow reuse-before-copy --milestone D --slug reuse-before-copy --expect gone`** (tasks 163 to 186, gate-run). Exit 1, printing `"ok":false` with `"verdict":null` for the findings shown. It passes only once the reproduce step has recorded verdicts, so no worker can turn it green.
- **`tomlctl review anchor <id> --slug reuse-before-copy`**, for every finding premise in the 26 views. All exited 0 with `"gone":false`.
- **The three `git grep` premises of tasks 187 and 188** were not rerun; the symbols they name were read in the code and are there.
- **`cargo nextest` checks** (tasks 169, 170, 187, 188) were not run, since they build. `workflow_scripts_logic_passes_under_node` exists in `tomlctl/src/cli/dispatch/tests/lint.rs`. The tests named by tasks 187 and 188 are for those tasks to write.
- **Task 182's refused command.** `tomlctl review show F155 --slug reuse-before-copy --template '{id}: {summary}'` exits 2, asking for `--for <ROLE>`. With `--for orchestrator` it exits 0.
- **Task 173's list of verbs without `--verify-integrity`** matches what `tomlctl capabilities --get commands` prints.
- **Task 185's classifier form**, `git log -n 50 --format=%s | rg -cP '<conventional-commits regex>'`, printed 50. In the table on the detection page the regex has `\|` for each `|`, which must be unescaped before use.

## Seen, but not stopping a worker

- **Task 164.** After F276 the executor's body holds it to the dry-run method, which forbids reading other tasks. Its lens still tells it to list and open the milestone's other tasks (`lenses/plan-executor.md:42`). No finding names that probe and the constraint says to change no other rule, so a worker leaves it, and the two texts go on disagreeing.
- **Task 165.** F163 sends each cleared item to the rule-out file. The second contrarian bullet (`contrarian.md:64`) is about advisories over the cap, which were not cleared, so they fit no rule-out. By the finding's own wording they become a count.
- **Task 170.** The precedent `call tomlctl/src/plan/milestone.rs` names a Rust function that a script cannot call. The detail gives the working route, `SLUG` in the workflow-base block, so the entry misleads but does not block.
- **Task 186.** The precedent `call statusline/src/render/full.rs` has no caller, since the task only deletes the script.
- **Task 187.** The text `lex` gives for a word has its backslashes removed, and an existing case expects a shell to be found in `C:\tools\pwsh.exe` (`audit.rs:1949`). Reading the words by their offsets in the line keeps it passing.

## Coverage

- **Tasks:** the worker views and file lists of 163 to 188, all 26. Each cites `design/direction.md#milestone-d`, which its view prints. The milestone holds no surfaces and no `ui_states`. Only tasks 169 and 170 share files, and 170 needs 169.
- **Files:** the passages each finding cites in the tasks' files, not every file whole. Code read: the gate record, outcome and list-runner code, the backlog evidence and id code, the flow registry, the command audit and the shell reader, the eight Workflow scripts' shared blocks, and `fanout-check.sh`.
- **Not checked:** whether edits to the pages keep the `cli::dispatch::tests` gate green, and whether the script tests pass after tasks 169 and 170. Both need a build, which the milestone gate runs.
