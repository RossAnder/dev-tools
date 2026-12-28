//! The global output options across every leaf command `tomlctl capabilities`
//! lists. Each command has at least one case here, and the leaf set and the
//! case set must agree, so a new command cannot ship without one. Every case
//! runs plain, under `-q` (nothing on stdout, same exit status) and under
//! `--lines` (one JSON value per line, in the case's declared shape); each JSON
//! case also runs `--select` and `--get` on a key its fixture guarantees. A
//! text case must refuse `--lines` instead. A JSON read also runs the
//! report-shaping globals: a wildcard `--get`, `--omit`, `--max-chars`,
//! `--rows`, `--header` and a global `--where`.
//!
//! The cases run as one test per command group. Each group builds a fixture
//! tree its reads share; each write invocation gets its own copy.

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common;
use common::{
    TASKS_SLUG, cli, git_available, git_command, implement_runs_dir, sandbox, seed_ledger_in,
    stage_tasks_flow, write_tasks_store,
};

const LEDGER: &str = ".claude/rows.toml";
const JSON_DOC: &str = ".claude/data.json";
const BLOCK_FILE: &str = "doc.md";
const PLANS_DIR: &str = "docs/plans";
const REVIEW_REPORT: &str = ".claude/review-report.md";
/// Where `gate base add` puts its tree: absent from the fixture, so `gate
/// base remove` has nothing to remove and `add` has a place to go.
const BASE_TREE: &str = "base-tree";
/// The run directory `gate run` makes and `gate reap` reads, absent from the
/// fixture.
const GATE_RUN_DIR: &str = "gate-run";
/// A run directory `gate run-list` runs: one command that passes.
const GATE_LIST_DIR: &str = "gate-list-run";
/// A libtest log `gate extract` reads, and the ids file `gate rerun` fills
/// its template from.
const GATE_LOG: &str = "gate.log";
const GATE_LOG_TEXT: &str = "test a::b ... FAILED\ntest result: FAILED. 0 passed; 1 failed\n";
const GATE_IDS: &str = "gate.ids";
/// A capture directory `capture check` passes: one grid and no `capture.json`,
/// whose absence is a line of evidence.
const CAPTURE_DIR: &str = "capture-out";
/// A test pair `plan emit surface-args` reads without a flow.
const TEST_PAIR: &str = "pairs/07";
/// What a critic wrote of a surface or a pair, by the letters it was shown.
const CRITIC_NOTE: &str = "It reads well.\n\n```toml ui-critique\nbetter = \"a\"\norder = [\"a\"]\n\n[[candidate]]\nletter = \"a\"\ndull = false\nparticular = \"none\"\nbolder = \"\"\n```\n";
/// A design home `design check` passes with or without git: it has no glob.
const DESIGN_HOME: &str = "document = \"docs/DESIGN.md\"\ngrade = \"forming\"\ngraded_on = 2026-01-31\nreason = \"half looked at\"\n";

/// A ledger fixture for the generic readers and writers.
const LEDGER_FIXTURE: &str = r#"schema_version = 1
last_updated = 2026-01-01

[[items]]
id = "R1"
status = "open"
file = "src/a.rs"
symbol = "alpha"
summary = "alpha leaks"
severity = "warning"
category = "quality"

[[items]]
id = "R2"
status = "open"
file = "src/a.rs"
symbol = "alpha"
summary = "alpha leaks"
severity = "warning"
category = "quality"

[[items]]
id = "R3"
status = "open"
file = "src/b.rs"
depends_on = ["R1"]
sweep = ["fn gamma"]

[[items]]
id = "R4"
status = "open"
file = "src/gone.rs"
"#;

const TASKS_FIXTURE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[items]]
id = 1
ref = "first"
title = "First"
effort = "S"
status = "pending"
files = ["src/a.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 2
ref = "second"
title = "Second"
effort = "S"
status = "pending"
files = ["src/b.rs"]
needs = [1]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 3
ref = "third"
title = "Third"
effort = "S"
status = "done"
files = ["src/a.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

const BLOCK_DOC: &str =
    "# doc\n\n<!-- SHARED-BLOCK:demo START -->\nshared\n<!-- SHARED-BLOCK:demo END -->\n";

/// The built-in and project lens catalogue layers, inside the fixture so no
/// `review` case reads the developer's claude dir. No subcommand may share a
/// name with one of the [`PATH_ARGS`].
const BUILTIN: &str = "builtin-catalogue";
const PROJECT_LENSES: &str = ".claude/review-lenses";

const REVIEW_VOCABULARY: &str = r#"[signals."lang:rust"]
kind = "stack"
meaning = "Rust sources"
[signals."lang:rust".detect]
files = ["**/*.rs"]

[concerns.logic]
meaning = "wrong output for a nameable input"
families = ["code"]

[routing]
executable = ["**/*.rs"]
tests = ["**/tests/**"]
"#;

const CORRECTNESS_LENS: &str = r#"+++
id = "correctness"
status = "stable"
families = ["code"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["logic"]
activation = "floor"
slice = "per-subsystem"
+++
## Question
Does it compute the right thing?

## Owns
`logic` — wrong output.

## Probes — code
- off-by-one in ranges

## Does not flag
- confirmations
"#;

/// Run `U1`, carrying one undecided judged signal, with `C1` sealed over
/// `src/a.rs`, holding the open escalation `C1:1`, and `C2` still assigned over `src/b.rs`; `F1` is a confirmed open defect and `F2` an unverified
/// cleanup. `F1` was reproduced `gone`, `F3` is scheduled to an apply-flow task that no longer exists,
/// and `F4` is an open defect blocked on evidence.
/// `{base}` and `{builtin}` are filled in by the fixture.
const REVIEW_STORE: &str = r#"schema_version = 3
last_updated = 2026-10-13

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "standard"
started = "2026-10-13T04:32:04Z"
base = "{base}"
changed_lines = 2
signals = [{ name = "trust-boundary", source = "judged", roots = ["src"], evidence = ["src/a.rs"] }]

[runs.catalogue]
builtin = "{builtin}"
project = ".claude/review-lenses"

[[cells]]
id = "C1"
run = "U1"
wave = 1
slice = ["src/a.rs"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "read every line"

[[cells.bound]]
concern = "correctness"
hash = "9c1e0123456789abcdef"
path = "lenses/correctness.md"

[[cells.escalations]]
n = 1
wave = 1
text = "does the caller in src/b.rs pass the old limit?"
status = "open"

[[cells]]
id = "C2"
run = "U1"
wave = 1
slice = ["src/b.rs"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "assigned"

[[cells.bound]]
concern = "correctness"
hash = "9c1e0123456789abcdef"
path = "lenses/correctness.md"

[[findings]]
id = "F1"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
summary = "alpha is wrong"
severity = "major"
failure_scenario = "input x fails"
fix = "guard x"
effort = "small"
counter = "none found"
grade = "high"
evidence = ["src/a.rs:1"]
anchor = "code|src/a.rs|@1"
status = "open"
first_seen = 2026-10-13

[[findings]]
id = "F2"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "cleanup"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
summary = "rename alpha"
effort = "trivial"
edit = "rename alpha"
direction = "change"
old = "fn alpha"
anchor = "code|src/a.rs|@1"
status = "unverified"
first_seen = 2026-10-13

[[findings]]
id = "F3"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
summary = "alpha leaks"
severity = "minor"
failure_scenario = "input y leaks"
fix = "close y"
effort = "small"
counter = "none found"
grade = "high"
evidence = ["src/a.rs:1"]
anchor = "code|src/a.rs|@1"
status = "scheduled"
apply_flow = "apply-fixture"
apply_task = "retired-fix"
first_seen = 2026-10-13

[[findings]]
id = "F4"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
summary = "alpha caches"
severity = "minor"
blocked_on = "evidence"
blocked_missing = "whether the cache is shared"
anchor = "code|src/a.rs|@1"
status = "open"
first_seen = 2026-10-13

[[verdicts]]
finding = "F1"
run = "U1"
by = "verifier"
verdict = "confirmed"
citation = "src/a.rs:1"
rationale = "read it"

[[reproductions]]
finding = "F1"
flow = "apply-fixture"
milestone = "A"
round = 1
task = "add-guard"
verdict = "gone"
by = "verifier"
citation = "src/a.rs:1"
at = 2026-10-14
"#;

/// Plan verbs get flow slugs of their own, apart from the tasks flow: `PLAN_SLUG` is a committed draft that
/// `plan check` passes, `READY_SLUG` the same draft with its run closed, which
/// `plan approve` needs, and `APPROVED_SLUG` an approved plan with drift.
const PLAN_SLUG: &str = "plan-fixture";
const READY_SLUG: &str = "plan-ready";
const APPROVED_SLUG: &str = "plan-approved";
const APPLY_SLUG: &str = "apply-fixture";
/// A plan whose every row is done and committed, which `plan close` accepts.
const CLOSE_SLUG: &str = "plan-closable";
/// Flows with an open `implement:A` run: one nothing was requested in, one
/// holding an open request, one holding a ruled one.
const REQUEST_ADD_SLUG: &str = "request-add";
const REQUEST_OPEN_SLUG: &str = "request-open";
const REQUEST_RULED_SLUG: &str = "request-ruled";
const REQUEST_PAYLOAD: &str = r#"{"paths":[{"path":"src/new.rs","why":"a caller needs it"}]}"#;
/// A flow whose milestone `A` declares the UI state `list-full`, which is what
/// `plan run visual --accept` checks a payload's states against.
const VISUAL_SLUG: &str = "visual-accept";
/// A flow whose milestone `A` holds the surface `guard-panel`.
const SURFACE_SLUG: &str = "surface-fixture";
const SURFACE_ROW: &str = r#"{"milestone":"A","id":"guard-panel","job":"see whether the guard holds","states":[{"name":"held","shows":"a guard"}]}"#;
const LOOK_PAYLOAD: &str = r#"{"answer":"land","why":"land it","surfaces":[{"id":"guard-panel","answer":"land","blockers":[]}]}"#;
/// A note of `PLAN_SLUG` whose duplicate check found none.
const DUPLICATES_NOTE: &str = "docs/flows/plan-fixture/notes/run/duplicates-A.md";
const PROBE_CAPTURE: &str = "probe-capture.tsv";
const PLAN_FILE: &str = "src/plan.rs";

/// A launch's transcript directory: one agent ran a whole-crate test, which
/// `agents audit` reports by default, and a recursive grep, which it does not.
const TRANSCRIPTS: &str = "transcripts";
const TRANSCRIPT: &str = concat!(
    r#"{"message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test --all"}}]}}"#,
    "\n",
    r#"{"message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"grep -rn guard src"}}]}}"#,
    "\n",
);

const PLAN_BRIEF: &str = "## Intent\nStop the retry storm.\n\n## Non-goals\nNo new helper.\n\n\
                          ## Scope budget\nOne file.\n\n## Success criteria\nA retry waits.\n";

/// `D1` gives `plan gate` a row, the open `investigate` run is what `plan run
/// finish` and `plan run abandon` close, the closed `implement:A` run is what
/// `plan emit lane-check` reads, `H1` is what `plan handover done` marks, and
/// `H2` is what `plan handover reopen` reopens.
const PLAN_STORE: &str = r#"schema_version = 1

[binding]
branch = "feat/retry"
scope = ["src/**"]

[[decision]]
id = "D1"
decision = "Use the helper."
provenance = "agent-assumed"
door = "two-way"
binds = ["1"]

[[run]]
step = "investigate"
workflow = "plan-investigate"
args_hash = "beef"
run_id = "wf_1"
started = 2026-11-05T12:00:00Z
finished = ""

[[run]]
step = "implement:A"
run_id = "wf_0"
started = 2026-11-05T11:00:00Z
finished = 2026-11-05T11:30:00Z
outcome = "ok"
tasks = [1]

[[handover]]
id = "H1"
reason = "restart"
action = "Run cargo install --path tomlctl, then restart the session."
when = "after merge"
done_when = "tomlctl --version prints the new version"
source_task = 1
done = false

[[handover]]
id = "H2"
reason = "attended"
action = "Watch the first run."
when = "after merge"
done_when = "the run finishes"
source_task = 1
done = true
"#;

/// `writes_build = false` with no probe is a warning, so `plan check` has a row
/// to report while still exiting 0, and the row is what `plan probes` covers.
const PLAN_TASKS: &str = r#"schema_version = 8
last_updated = 2026-11-05

[[specs]]
ref = "add-guard"
outcome = "the guard holds"
accept = [{ behaviour = "a retry waits", check = "grep -q guard src/plan.rs", kind = "forward", positive = "", writes_build = false }]
executor = "lite"

[[milestones]]
id = "A"
rationale = "the guard"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/plan.rs"]
"#;

/// Where a command's rows sit, mirroring the emitter it goes through.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// One value: `--lines` prints it as one compact line.
    One,
    /// Rows are this field of the report object.
    Field(&'static str),
    /// The report is the row array.
    Top,
    /// Not JSON: refuses `--lines`.
    Text,
}

struct Case {
    argv: &'static [&'static str],
    stdin: &'static str,
    shape: Shape,
    /// A field every row (or the single value) carries in the fixture.
    key: &'static str,
    write: bool,
    /// Runs on its own copy of the fixture; set for every write.
    isolated: bool,
    git: bool,
    /// The report carries the time of the call, so runs a second apart differ
    /// there; `run` replaces that stamp with [`CALL_TIME`].
    clock: bool,
    /// The stderr text of the command's refusal of `--lines`, for a command
    /// that refuses it.
    refuses_lines: Option<&'static str>,
}

const fn read(argv: &'static [&'static str], shape: Shape, key: &'static str) -> Case {
    Case {
        argv,
        stdin: "",
        shape,
        key,
        write: false,
        isolated: false,
        git: false,
        clock: false,
        refuses_lines: None,
    }
}

const fn write(argv: &'static [&'static str], key: &'static str) -> Case {
    Case {
        argv,
        stdin: "",
        shape: Shape::One,
        key,
        write: true,
        isolated: true,
        git: false,
        clock: false,
        refuses_lines: None,
    }
}

const TEXT_REFUSAL: &str = "does not apply to this command's text output";

const fn text(argv: &'static [&'static str]) -> Case {
    read(argv, Shape::Text, "").refuses_lines(TEXT_REFUSAL)
}

impl Case {
    const fn stdin(mut self, stdin: &'static str) -> Self {
        self.stdin = stdin;
        self
    }

    const fn refuses_lines(mut self, message: &'static str) -> Self {
        self.refuses_lines = Some(message);
        self
    }

    /// A write whose envelope carries per-row results in `field`.
    const fn rows(mut self, field: &'static str) -> Self {
        self.shape = Shape::Field(field);
        self
    }

    const fn git(mut self) -> Self {
        self.git = true;
        self
    }

    const fn clock(mut self) -> Self {
        self.clock = true;
        self
    }

    /// A read whose fixture the command may change, so it runs on a copy.
    const fn isolated(mut self) -> Self {
        self.isolated = true;
        self
    }
}

const S: &str = TASKS_SLUG;

/// `{B1}` and `{B2}` stand for the two backlog ids the fixture mints.
fn cases() -> Vec<Case> {
    use Shape::*;
    vec![
        read(&["parse", LEDGER], One, "schema_version"),
        read(&["get", LEDGER, "items.0"], One, "id"),
        text(&["get", LEDGER, "items.0.id", "--raw"]),
        write(&["set", LEDGER, "last_updated", "2026-02-02"], "ok"),
        write(&["set-json", LEDGER, "meta", "--json", r#"{"a":1}"#], "ok"),
        read(&["validate", LEDGER], One, "ok"),
        read(&["items", "list", LEDGER], Top, "id"),
        read(&["items", "get", LEDGER, "R1"], One, "id"),
        read(&["items", "get", LEDGER, "R1,R2"], Top, "id"),
        read(
            &["blocks", "verify", BLOCK_FILE, "--block", "demo"],
            Field("blocks"),
            "name",
        ),
        read(&["capabilities"], One, "version"),
        read(&["flow", "active", "list"], One, "active"),
        write(&["flow", "active", "add", "--slug", "other"], "slug"),
        write(&["flow", "active", "remove", "--slug", S], "removed"),
        write(&["flow", "active", "touch", "--slug", S], "slug"),
        read(&["flow", "resolve"], One, "slug"),
        read(&["flow", "doctor"], One, "ok").isolated(),
        read(&["flow", "list"], Field("flows"), "slug"),
        read(&["flow", "tracking"], One, "mode"),
        write(&["flow", "tracking", "--set", "local"], "mode").git(),
        read(&["json", "get", JSON_DOC, "a"], One, "b"),
        text(&["json", "get", JSON_DOC, "a.b", "--raw"]),
        write(&["json", "set", JSON_DOC, "a.b", "--json", "2"], "path"),
        write(&["json", "unset", JSON_DOC, "a.b"], "path"),
        write(
            &[
                "backlog",
                "add",
                "--summary",
                "a brand new capture",
                "--kind",
                "debt",
            ],
            "id",
        ),
        write(&["backlog", "add-many", "--ndjson", "-"], "id")
            .rows("rows")
            .stdin(concat!(
                r#"{"summary":"third thing","kind":"debt"}"#,
                "\n",
                r#"{"summary":"fourth thing","kind":"bug"}"#
            )),
        read(
            &["backlog", "check", "--summary", "probe flakes on slow CI"],
            Field("candidates"),
            "id",
        ),
        read(
            &["backlog", "check", "--ndjson", "-"],
            Field("results"),
            "verdict",
        )
        .stdin(concat!(
            r#"{"summary":"probe flakes on slow CI"}"#,
            "\n",
            r#"{"summary":"an unrelated thing"}"#
        )),
        read(&["backlog", "list"], Top, "id"),
        read(&["backlog", "show", "{B1}"], One, "item"),
        read(&["backlog", "show", "{B1},{B2}"], Top, "item"),
        read(&["backlog", "get", "{B1}"], One, "id"),
        read(&["backlog", "get", "{B1},{B2}"], Top, "id"),
        write(&["backlog", "edit", "{B1}", "--set", "problem=why it matters"], "id").rows("rows"),
        write(&["backlog", "edit", "--ndjson", "-"], "id")
            .rows("rows")
            .stdin(concat!(
                r#"{"id":"{B1}","problem":"first note"}"#,
                "\n",
                r#"{"id":"{B2}","tags":["slow"]}"#
            )),
        write(
            &["backlog", "seen", "{B1}", "--summary", "met under other words"],
            "seen_count",
        )
        .rows("rows"),
        write(&["backlog", "seen", "--ndjson", "-"], "seen_count")
            .rows("rows")
            .stdin(concat!(
                r#"{"id":"{B1}","summary":"met under other words"}"#,
                "\n",
                r#"{"id":"{B2}","evidence":["src/a.rs:1"]}"#
            )),
        write(
            &[
                "backlog",
                "relate",
                "{B1}",
                "--to",
                "{B2}",
                "--as",
                "relates-to",
            ],
            "relation",
        ),
        write(
            &[
                "backlog",
                "triage",
                "{B1}",
                "--dismiss",
                "--reason",
                "not real",
            ],
            "transition",
        ),
        read(&["backlog", "next", "--fill"], Top, "id"),
        write(&["backlog", "focus", "{B1}"], "ok"),
        read(&["backlog", "reconcile"], One, "ok"),
        read(&["backlog", "cluster"], One, "area"),
        write(&["backlog", "compact"], "remaining"),
        write(&["backlog", "evidence", "dir", "{B1}"], "dir"),
        read(
            &["backlog", "evidence", "audit"],
            Field("findings"),
            "class",
        ),
        write(
            &[
                "tasks", "add", "--slug", S, "--title", "Third", "--effort", "S", "--files",
                "src/c.rs",
            ],
            "id",
        ),
        write(
            &["tasks", "add-many", "--slug", S, "--ndjson", "-"],
            "added",
        )
        .stdin(r#"{"title":"Third","effort":"S","files":["src/c.rs"]}"#),
        write(
            &[
                "tasks",
                "update",
                "1",
                "--slug",
                S,
                "--status",
                "in-progress",
            ],
            "changed",
        ),
        write(
            &[
                "tasks",
                "update",
                "1,2",
                "--slug",
                S,
                "--status",
                "in-progress",
            ],
            "id",
        )
        .rows("results"),
        write(&["tasks", "remove", "2", "--slug", S], "ref"),
        read(&["tasks", "show", "1", "--slug", S], One, "ref"),
        read(&["tasks", "show", "1,2", "--slug", S], Top, "ref"),
        read(&["tasks", "list", "--slug", S], Top, "ref"),
        read(&["tasks", "edges", "--slug", S], Top, "kind"),
        text(&["tasks", "edges", "--slug", S, "--dot"]),
        read(&["tasks", "ready", "--slug", S], One, "ready"),
        read(
            &["tasks", "closure", "--task", "2", "--up", "--slug", S],
            One,
            "ids",
        ),
        read(&["tasks", "check", "--slug", S], Field("findings"), "class"),
        read(&["tasks", "snapshot", "--slug", S], Field("tasks"), "ref"),
        write(
            &["agents", "record", "--harness", "claude-code"],
            "recorded",
        )
        .stdin(r#"{"hook_event_name":"Notification","session_id":"s","agent_id":"a"}"#),
        read(&["agents", "list", "--slug", S], Top, "agent_id"),
        read(
            &["agents", "audit", "--transcripts", TRANSCRIPTS],
            Top,
            "agent",
        ),
        // A target dir naming a variable is denied wherever the repo root is.
        read(&["agents", "guard"], One, "hookSpecificOutput").stdin(
            r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"cargo clippy --target-dir $T"}}"#,
        ),
        read(&["inputs", "list"], Field("inputs"), "id"),
        write(&["inputs", "add", "--json", "-"], "id")
            .stdin(r#"{"kind": "note", "text": "later"}"#),
        write(&["inputs", "ack", "I1", "--by", "review"], "applied"),
        write(
            &["inputs", "handle", "I1", "--by", "review", "--note", "done"],
            "applied",
        ),
        write(&["inputs", "withdraw", "I1"], "applied"),
        write(&["inputs", "answer", "I2", "--text", "because"], "id"),
        read(&["owners", "list"], Field("owners"), "id"),
        write(&["owners", "add", "--json", "-"], "added")
            .stdin(r#"{"concern": "retries", "owner": "src/b.rs"}"#),
        write(&["owners", "remove", "O1"], "removed"),
        read(&["sweep", "--pattern", "fn "], Field("hits"), "file").git(),
        // `rev` rather than `at`: each write runs in its own copy of the
        // fixture, so the absolute `at` differs from run to run.
        write(
            &[
                "gate",
                "base",
                "add",
                "--at",
                BASE_TREE,
                "--link",
                "node_modules",
            ],
            "rev",
        )
        .git(),
        write(&["gate", "base", "remove", "--at", BASE_TREE], "removed").git(),
        // `git check-ref-format` prints nothing and needs no repository, so
        // the verb's own report is all stdout holds.
        write(
            &[
                "gate",
                "run",
                "--run-dir",
                GATE_RUN_DIR,
                "--id",
                "c1",
                "--timeout-s",
                "60",
                "--",
                "git",
                "check-ref-format",
                "refs/heads/main",
            ],
            "exit",
        )
        .git(),
        read(&["capture", "check", "--dir", CAPTURE_DIR], One, "ok"),
        read(&["design", "show", "--path", "ui/a.css"], One, "grade"),
        read(&["design", "check"], One, "ok"),
        read(&["design", "passages", "--opens", "Look"], One, "passages"),
        read(&["design", "looks"], Field("looks"), "kind").git(),
        write(&["gate", "reap", "--run-dir", GATE_RUN_DIR], "reaped"),
        write(&["gate", "run-list", "--run-dir", GATE_LIST_DIR], "counts"),
        // `extract` writes its `.ids` and `.passed` files beside the log.
        text(&["gate", "extract", "--log", GATE_LOG]).isolated(),
        text(&[
            "gate",
            "rerun",
            "--form",
            "cargo test {ids}",
            "--ids-file",
            GATE_IDS,
        ]),
        write(
            &[
                "review",
                "run",
                "start",
                "--slug",
                S,
                "--command",
                "review",
                "--family",
                "code",
                "--depth",
                "standard",
                "--base",
                "HEAD",
                "--builtin",
                BUILTIN,
                "--project",
                PROJECT_LENSES,
            ],
            "run",
        )
        .git(),
        write(
            &[
                "review",
                "run",
                "update",
                "U1",
                "--slug",
                S,
                "--set-json",
                "agents=3",
            ],
            "run",
        ),
        write(
            &[
                "review",
                "run",
                "finish",
                "U1",
                "--slug",
                S,
                "--incomplete",
                "fixture run",
            ],
            "run",
        ),
        write(&["review", "survey", "--slug", S, "--run", "U1"], "run").git(),
        write(
            &["review", "plan", "--slug", S, "--run", "U1", "--ndjson", "-"],
            "wave",
        )
        .stdin(
            r#"{"slice":["src/b.rs"],"concerns":["correctness"],"agent":"review-finder","reason":"proposed"}"#,
        ),
        write(
            &[
                "review",
                "cover",
                "C2",
                "--slug",
                S,
                "--status",
                "covered",
                "--note",
                "read every line",
            ],
            "cell",
        ),
        write(
            &[
                "review", "add", "--slug", S, "--run", "U1", "--cell", "C2", "--ndjson", "-",
            ],
            "cell",
        )
        .stdin(concat!(
            r#"{"kind":"cleanup","lens":"correctness","file":"src/b.rs","line":1,"#,
            r#""summary":"rename gamma","edit":"rename gamma","direction":"change","#,
            r#""old":"fn gamma","effort":"trivial"}"#
        )),
        write(
            &[
                "review",
                "verdict",
                "F2",
                "--slug",
                S,
                "--verdict",
                "confirmed",
                "--by",
                "verifier",
                "--citation",
                "src/a.rs:1",
                "--rationale",
                "read it",
            ],
            "ok",
        ),
        write(&["review", "resolve", "--slug", S, "--run", "U1"], "ok"),
        write(
            &["review", "triage", "F1", "--slug", S, "--dismiss", "not real"],
            "mode",
        ),
        write(
            &["review", "apply", "F1", "--slug", APPLY_SLUG, "--dry-run"],
            "ok",
        ),
        write(
            &["review", "reproduce", "--slug", S, "--ndjson", "-"],
            "ok",
        )
        .stdin(concat!(
            r#"{"finding":"F2","flow":"apply-fixture","milestone":"A","round":1,"#,
            r#""task":"add-guard","verdict":"reproduces","by":"verifier","citation":"src/a.rs:1"}"#
        )),
        write(
            &[
                "review",
                "schedule",
                "F1",
                "--slug",
                S,
                "--flow",
                APPLY_SLUG,
                "--milestone",
                "A",
            ],
            "flow",
        ),
        write(
            &["review", "reconcile", "--slug", S, "--flow", APPLY_SLUG],
            "flow",
        ),
        write(
            &[
                "review",
                "settle",
                "F4",
                "--slug",
                S,
                "--refute",
                "--citation",
                "src/a.rs:1",
            ],
            "ok",
        ),
        write(
            &[
                "review",
                "escalation",
                "record",
                "--slug",
                S,
                "--run",
                "U1",
                "--ndjson",
                "-",
            ],
            "recorded",
        )
        .stdin(r#"{"cell":"C1","text":"does the caller in src/b.rs bound the limit?"}"#),
        write(
            &[
                "review",
                "escalation",
                "fix",
                "C1:1",
                "--slug",
                S,
                "--ndjson",
                "-",
            ],
            "minted",
        )
        .stdin(
            r#"{"kind":"defect","file":"src/a.rs","line":1,"summary":"the old limit reaches src/b.rs","failure_scenario":"a caller is cut short","severity":"minor","fix":"pass the new limit","effort":"small","counter":"none read","grade":"medium","evidence":["src/a.rs:1"],"blocked_on":"evidence","blocked_missing":"whether src/b.rs passes the old limit"}"#,
        ),
        read(&["review", "anchor", "F1", "--slug", S], One, "id"),
        read(
            &["review", "reproduce-status", "F1", "--slug", S, "--expect", "gone"],
            One,
            "expect",
        ),
        read(&["review", "list", "--slug", S], Field("findings"), "id"),
        read(&["review", "run", "list", "--slug", S], Field("runs"), "id"),
        read(
            &["review", "run", "show", "U1", "--slug", S],
            Field("signals"),
            "name",
        ),
        read(
            &["review", "show", "F1,F2", "--slug", S, "--for", "orchestrator"],
            Field("items"),
            "id",
        ),
        read(&["review", "digest", "--slug", S, "--run", "U1"], One, "run"),
        read(
            &["review", "recheck-targets", "--slug", S, "--run", "U1"],
            One,
            "run",
        ),
        read(
            &[
                "review",
                "report",
                "--slug",
                S,
                "--run",
                "U1",
                "--out",
                REVIEW_REPORT,
            ],
            One,
            "path",
        )
        .isolated(),
        read(&["review", "stats", "--slug", S], One, "by"),
        read(
            &[
                "review",
                "catalogue",
                "--builtin",
                BUILTIN,
                "--project",
                PROJECT_LENSES,
            ],
            One,
            "tree_sha",
        ),
        read(
            &["review", "schema", "finding", "--kind", "defect"],
            One,
            "title",
        ),
        write(
            &[
                "plan",
                "open",
                "--slug",
                "fresh-plan",
                "--branch",
                "feat/fresh",
                "--scope",
                "src/**",
            ],
            "slug",
        ),
        write(&["plan", "decide", "--slug", PLAN_SLUG, "--ndjson", "-"], "ids").stdin(
            r#"{"decision":"Keep the guard.","provenance":"agent-assumed","door":"two-way","binds":["1"]}"#,
        ),
        write(
            &["plan", "contract", "--slug", PLAN_SLUG, "--ndjson", "-"],
            "ids",
        )
        .stdin(r#"{"kind":"invariant","claim":"Retries wait.","check":"true","tasks":[1]}"#),
        write(
            &[
                "plan",
                "handover",
                "set",
                "--slug",
                PLAN_SLUG,
                "--ndjson",
                "-",
            ],
            "ids",
        )
        .stdin(
            r#"{"reason":"restart","action":"Run cargo install --path tomlctl, then restart the session.","when":"after merge","done_when":"tomlctl --version prints the new version","source_task":1}"#,
        ),
        write(&["plan", "handover", "done", "H1", "--slug", PLAN_SLUG], "id"),
        write(
            &[
                "plan",
                "handover",
                "reopen",
                "H2",
                "--slug",
                PLAN_SLUG,
                "--why",
                "the restart was skipped",
            ],
            "id",
        ),
        write(
            &[
                "plan",
                "run",
                "start",
                "--slug",
                PLAN_SLUG,
                "--step",
                "prove",
                "--workflow",
                "plan-prove",
                "--args-hash",
                "beef",
            ],
            "ok",
        ),
        write(
            &[
                "plan",
                "run",
                "finish",
                "--slug",
                PLAN_SLUG,
                "--step",
                "investigate",
            ],
            "ok",
        ),
        write(
            &[
                "plan",
                "run",
                "skip",
                "--slug",
                PLAN_SLUG,
                "--step",
                "review",
                "--reason",
                "low risk",
            ],
            "ok",
        ),
        write(
            &[
                "plan",
                "run",
                "abandon",
                "--slug",
                PLAN_SLUG,
                "--step",
                "investigate",
                "--reason",
                "session died",
            ],
            "abandoned",
        ),
        write(
            &[
                "plan",
                "run",
                "notes",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            "task",
        )
        .rows("rows"),
        write(
            &[
                "plan",
                "run",
                "gate",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
                "--round",
                "0",
                "--ndjson",
                "-",
            ],
            "command",
        )
        .rows("commands")
        .stdin(r#"{"command":"cargo test","outcome":"pass","duration_s":3,"summary":"ok"}"#),
        write(
            &[
                "plan",
                "run",
                "report",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
                "--why",
                "gate failed",
                "--ndjson",
                "-",
            ],
            "entries",
        )
        .stdin(r#"{"kind":"gate","text":"cargo test failed"}"#),
        write(
            &[
                "plan",
                "run",
                "visual",
                "--slug",
                VISUAL_SLUG,
                "--milestone",
                "A",
                "--round",
                "1",
                "--accept",
                "--json",
                "-",
            ],
            "milestone",
        )
        .stdin(r#"{"why":"a known font issue","states":["list-full"],"backlog":"B-1"}"#),
        write(
            &[
                "plan",
                "run",
                "look",
                "--slug",
                SURFACE_SLUG,
                "--milestone",
                "A",
                "--json",
                "-",
            ],
            "id",
        )
        .rows("surfaces")
        .stdin(LOOK_PAYLOAD),
        write(
            &[
                "plan",
                "run",
                "duplicates",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
                "--source",
                "check",
                "--note",
                DUPLICATES_NOTE,
            ],
            "found",
        ),
        write(
            &[
                "plan",
                "milestone",
                "add",
                "--slug",
                PLAN_SLUG,
                "--id",
                "B",
                "--goal",
                "the rest",
            ],
            "id",
        ),
        write(
            &[
                "plan",
                "milestone",
                "update",
                "--slug",
                PLAN_SLUG,
                "--id",
                "A",
                "--goal",
                "the guard, sooner",
            ],
            "id",
        ),
        write(
            &[
                "plan",
                "milestone",
                "drop",
                "--slug",
                PLAN_SLUG,
                "--id",
                "A",
                "--reason",
                "fixture",
            ],
            "id",
        ),
        write(
            &[
                "plan",
                "surface",
                "set",
                "--slug",
                PLAN_SLUG,
                "--ndjson",
                "-",
            ],
            "id",
        )
        .rows("surfaces")
        .stdin(SURFACE_ROW),
        read(
            &["plan", "surface", "list", "--slug", SURFACE_SLUG],
            Top,
            "id",
        ),
        write(
            &[
                "plan",
                "surface",
                "remove",
                "guard-panel",
                "--slug",
                SURFACE_SLUG,
                "--milestone",
                "A",
            ],
            "removed",
        ),
        write(
            &[
                "plan",
                "critique",
                "open",
                "--slug",
                SURFACE_SLUG,
                "--milestone",
                "A",
                "--surface",
                "guard-panel",
                "--round",
                "1",
            ],
            "args",
        )
        .rows("readings"),
        write(
            &[
                "plan",
                "critique",
                "read",
                "--slug",
                SURFACE_SLUG,
                "--milestone",
                "A",
                "--surface",
                "guard-panel",
                "--round",
                "1",
            ],
            "next",
        ),
        read(
            &[
                "plan",
                "critique",
                "score",
                "--pairs",
                "pairs",
                "--notes",
                "critic-notes",
            ],
            Field("pairs"),
            "pair",
        ),
        write(
            &[
                "plan",
                "page",
                "--slug",
                SURFACE_SLUG,
                "--milestone",
                "A",
                "--kind",
                "finished",
            ],
            "path",
        ),
        read(
            &["plan", "check", "--slug", PLAN_SLUG],
            Field("findings"),
            "class",
        ),
        text(&["plan", "view", "--slug", PLAN_SLUG, "--for", "human"]),
        read(
            &["plan", "view", "--slug", PLAN_SLUG, "--for", "digest"],
            One,
            "slug",
        ),
        text(&[
            "plan", "view", "--slug", PLAN_SLUG, "--for", "worker", "--task", "1",
        ]),
        read(
            &[
                "plan",
                "task-check",
                "--slug",
                PLAN_SLUG,
                "--task",
                "1",
                "--list",
            ],
            One,
            "checks",
        ),
        text(&["plan", "probes", "--slug", PLAN_SLUG, "--emit"]),
        write(
            &[
                "plan",
                "probes",
                "--slug",
                PLAN_SLUG,
                "--record",
                PROBE_CAPTURE,
            ],
            "recorded",
        ),
        read(&["plan", "stage", "--slug", PLAN_SLUG], One, "stage"),
        read(&["plan", "next", "--slug", PLAN_SLUG], One, "stage"),
        read(
            &["plan", "checkpoint", "--slug", PLAN_SLUG],
            One,
            "unreviewed",
        ),
        text(&["plan", "duplicates", "--slug", PLAN_SLUG]),
        read(
            &["plan", "duplicates", "--slug", PLAN_SLUG, "--for", "digest"],
            One,
            "milestones",
        ),
        read(&["plan", "progress", "--slug", PLAN_SLUG], One, "kind")
            .isolated()
            .clock(),
        read(&["plan", "drain", "--slug", PLAN_SLUG], One, "requested"),
        write(&["plan", "drain", "--slug", PLAN_SLUG, "--request"], "requested").clock(),
        read(&["plan", "gate", "--slug", PLAN_SLUG], One, "assumptions"),
        write(&["plan", "close", "--slug", CLOSE_SLUG], "status"),
        write(
            &[
                "plan",
                "approve",
                "--slug",
                READY_SLUG,
                "--review",
                "skipped-low-risk",
                "--reason",
                "one file",
            ],
            "commit",
        )
        .git(),
        read(&["plan", "drift", "--slug", APPROVED_SLUG], One, "affected").git(),
        read(
            &[
                "plan",
                "emit",
                "launch-args",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            One,
            "args",
        )
        .git()
        .clock(),
        read(
            &[
                "plan",
                "emit",
                "gate-list",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            One,
            "commands",
        ),
        read(
            &[
                "plan",
                "emit",
                "reproduce-units",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            One,
            "launches",
        ),
        read(
            &[
                "plan",
                "emit",
                "lane-check",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            One,
            "clean",
        )
        .git(),
        read(
            &[
                "plan",
                "emit",
                "commit-paths",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
                "--for",
                "work",
            ],
            One,
            "paths",
        )
        .git(),
        read(
            &["plan", "emit", "schedule", "--slug", PLAN_SLUG],
            One,
            "pick",
        ),
        read(
            &[
                "plan",
                "emit",
                "surface-args",
                "--pair",
                TEST_PAIR,
                "--reading",
                "1",
                "--out",
                "critic-notes",
            ],
            One,
            "candidates",
        ),
        read(
            &[
                "plan",
                "emit",
                "commit-notes",
                "--slug",
                PLAN_SLUG,
                "--milestone",
                "A",
            ],
            One,
            "tasks",
        ),
        write(
            &[
                "plan",
                "request",
                "add",
                "--slug",
                REQUEST_ADD_SLUG,
                "--task",
                "1",
                "--json",
                "-",
            ],
            "id",
        )
        .stdin(REQUEST_PAYLOAD),
        write(
            &[
                "plan",
                "request",
                "rule",
                "Q1",
                "--slug",
                REQUEST_OPEN_SLUG,
                "--ndjson",
                "-",
            ],
            "id",
        )
        .stdin(r#"{"item":"p1","ruling":"granted","reason":"no other row edits it"}"#),
        read(
            &["plan", "request", "list", "--slug", REQUEST_OPEN_SLUG],
            Top,
            "id",
        ),
        write(
            &[
                "plan",
                "request",
                "applied",
                "Q1",
                "--slug",
                REQUEST_RULED_SLUG,
            ],
            "ids",
        ),
    ]
}

/// The fixture every case runs against: a ledger, a JSON document, a flow
/// whose plan carries the rendered task sections, two inputs (`I1` a capture,
/// `I2` a question), one owner entry (`O1`), two backlog items, one recorded
/// agent, one agent transcript, an evidence directory no item owns, and a
/// review store over a lens catalogue.
struct Fixture {
    _dir: tempfile::TempDir,
    _projects: tempfile::TempDir,
    root: PathBuf,
    backlog: [String; 2],
}

fn put(root: &Path, rel: &str, bytes: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn setup(root: &Path, argv: &[&str], stdin: &str) -> Value {
    let out = cli(root)
        .args(argv)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "fixture step `{}` failed: {}",
        argv.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

/// Record one subagent dispatched on task 1, through a fake projects tree.
fn record_agent(root: &Path, projects: &Path) {
    let proj = projects.join("projects").join("p");
    let transcript = proj.join("s1").join("subagents").join("agent-a1.jsonl");
    fs::create_dir_all(transcript.parent().unwrap()).unwrap();
    fs::write(proj.join("s1.jsonl"), "").unwrap();
    let dispatch = serde_json::json!({
        "parentUuid": null, "type": "user",
        "message": {"role": "user", "content": format!(
            "DISPATCH: implement-deep\nFetch it: `tomlctl tasks show 1 --slug {S} --with body`"
        )},
    });
    fs::write(&transcript, format!("{dispatch}\n")).unwrap();
    fs::write(
        transcript.with_extension("meta.json"),
        r#"{"agentType": "implement-deep", "description": "T1 work"}"#,
    )
    .unwrap();
    let payload = serde_json::json!({
        "hook_event_name": "SubagentStart",
        "session_id": "s1",
        "agent_id": "a1",
        "agent_type": "implement-deep",
        "transcript_path": proj.join("s1.jsonl").to_string_lossy(),
        "cwd": root.to_string_lossy(),
    });
    let out = setup(
        root,
        &["agents", "record", "--harness", "claude-code"],
        &payload.to_string(),
    );
    assert_eq!(out["recorded"], true, "fixture agent not recorded: {out}");
}

/// Run git in the fixture tree, under an identity the machine may not configure.
fn fixture_git(root: &Path, args: &[&str]) -> String {
    let out = git_command(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit_flows(root: &Path, message: &str) {
    fixture_git(root, &["add", "-f", ".claude/flows", "docs/flows", "src"]);
    fixture_git(root, &["commit", "-q", "-m", message]);
}

fn open_plan(root: &Path, slug: &str) {
    setup(root, &["plan", "open", "--slug", slug], "");
    let flow = root.join(".claude/flows").join(slug);
    write_tasks_store(&flow.join("plan.toml"), PLAN_STORE);
    write_tasks_store(
        &flow.join("tasks.toml"),
        &PLAN_TASKS.replace("{slug}", slug),
    );
    fs::write(
        root.join("docs/flows").join(slug).join("brief.md"),
        PLAN_BRIEF,
    )
    .unwrap();
}

/// A flow whose review store holds `F1`: an open, cited-tier edit of task
/// `add-guard`'s effort, which is what `review apply` has to write. The flow
/// is added to the `review` group's fixture alone, as `plan_flows` does for
/// `plan`.
fn apply_flow(root: &Path) {
    open_plan(root, APPLY_SLUG);
    let builtin = root.join(BUILTIN).to_string_lossy().replace('\\', "/");
    put(
        root,
        &format!(".claude/flows/{APPLY_SLUG}/review.toml"),
        &format!(
            "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review-plan\"\n\
             family = \"plan\"\ndepth = \"standard\"\nstarted = \"2026-10-12T10:00:00Z\"\n\
             catalogue = {{ builtin = \"{builtin}\" }}\n\n[[cells]]\nid = \"C1\"\nrun = \"U1\"\n\
             wave = 1\nslice = [\"src/**\"]\nconcerns = [\"plan-structure\"]\n\
             agent = \"review-finder\"\nreason = \"proposed\"\nstatus = \"assigned\"\n"
        ),
    );
    let tasks = format!(".claude/flows/{APPLY_SLUG}/tasks.toml");
    let row = serde_json::json!({
        "kind": "defect",
        "lens": "plan-structure",
        "summary": "the guard is bigger than S",
        "severity": "major",
        "failure_scenario": "a worker budgets for a small task",
        "fix": "raise the effort",
        "effort": "trivial",
        "counter": "nobody budgets by it",
        "grade": "high",
        "evidence": ["the task row"],
        "target": "task:add-guard.effort",
        "file": tasks,
        "symbol": "add-guard",
        "expect": "S",
        "new": "M",
    });
    let added = setup(
        root,
        &[
            "review", "add", "--slug", APPLY_SLUG, "--run", "U1", "--cell", "C1", "--ndjson", "-",
        ],
        &row.to_string(),
    );
    assert_eq!(added["findings"][0]["id"], "F1", "{added}");
    setup(
        root,
        &[
            "review",
            "verdict",
            "F1",
            "--slug",
            APPLY_SLUG,
            "--verdict",
            "confirmed",
            "--by",
            "verifier",
            "--citation",
            &format!("{tasks}:1"),
            "--rationale",
            "read it",
        ],
        "",
    );
}

fn request_flow(root: &Path, slug: &str) {
    setup(root, &["plan", "open", "--slug", slug], "");
    write_tasks_store(
        &root.join(".claude/flows").join(slug).join("tasks.toml"),
        &PLAN_TASKS.replace("{slug}", slug),
    );
    setup(
        root,
        &[
            "plan",
            "run",
            "start",
            "--slug",
            slug,
            "--step",
            "implement:A",
            "--run-id",
            "wf_1",
            "--tasks",
            "1",
        ],
        "",
    );
}

fn visual_flow(root: &Path) {
    setup(root, &["plan", "open", "--slug", VISUAL_SLUG], "");
    write_tasks_store(
        &root
            .join(".claude/flows")
            .join(VISUAL_SLUG)
            .join("tasks.toml"),
        &PLAN_TASKS.replace("{slug}", VISUAL_SLUG).replace(
            "defer_reason = \"\"",
            "defer_reason = \"\"\nui_states = [\"list-full\"]",
        ),
    );
}

fn surface_flow(root: &Path) {
    open_plan(root, SURFACE_SLUG);
    setup(
        root,
        &[
            "plan",
            "surface",
            "set",
            "--slug",
            SURFACE_SLUG,
            "--ndjson",
            "-",
        ],
        SURFACE_ROW,
    );
    for folder in ["round-1", "final"] {
        let dir = format!(".implement-runs/{SURFACE_SLUG}/ui/A/guard-panel/{folder}");
        put(root, &format!("{dir}/held.txt"), "a row\n");
    }
    setup(
        root,
        &[
            "plan",
            "critique",
            "open",
            "--slug",
            SURFACE_SLUG,
            "--milestone",
            "A",
            "--surface",
            "guard-panel",
            "--round",
            "1",
        ],
        "",
    );
    let note = format!("docs/flows/{SURFACE_SLUG}/notes/run/ui-A-guard-panel-1-1.md");
    put(root, &note, CRITIC_NOTE);
}

/// The three flows `plan request` leaves read, each reaching its state
/// through the verbs.
fn request_flows(root: &Path) {
    for slug in [REQUEST_ADD_SLUG, REQUEST_OPEN_SLUG, REQUEST_RULED_SLUG] {
        request_flow(root, slug);
    }
    for slug in [REQUEST_OPEN_SLUG, REQUEST_RULED_SLUG] {
        setup(
            root,
            &[
                "plan", "request", "add", "--slug", slug, "--task", "1", "--json", "-",
            ],
            REQUEST_PAYLOAD,
        );
    }
    setup(
        root,
        &[
            "plan",
            "request",
            "rule",
            "Q1",
            "--slug",
            REQUEST_RULED_SLUG,
            "--ndjson",
            "-",
        ],
        r#"{"item":"p1","ruling":"granted","reason":"no other row edits it"}"#,
    );
}

/// A flow whose only row is done and stamped with a commit, so its milestone
/// is done.
fn close_flow(root: &Path) {
    open_plan(root, CLOSE_SLUG);
    write_tasks_store(
        &root
            .join(".claude/flows")
            .join(CLOSE_SLUG)
            .join("tasks.toml"),
        &PLAN_TASKS.replace("{slug}", CLOSE_SLUG).replace(
            "status = \"pending\"",
            "status = \"done\"\ncommit = \"abc1234\"",
        ),
    );
}

/// The `plan` group's flows, added to its fixture alone so that no other group
/// sees them in `flow list` or `flow resolve`. Approving a plan then committing
/// `PLAN_FILE` is what gives `plan drift` an affected task.
fn plan_flows(root: &Path) {
    request_flows(root);
    visual_flow(root);
    surface_flow(root);
    close_flow(root);
    open_plan(root, PLAN_SLUG);
    put(root, DUPLICATES_NOTE, "```toml duplicates\n```\n");
    open_plan(root, READY_SLUG);
    open_plan(root, APPROVED_SLUG);
    for slug in [READY_SLUG, APPROVED_SLUG] {
        setup(
            root,
            &[
                "plan",
                "run",
                "abandon",
                "--slug",
                slug,
                "--step",
                "investigate",
                "--reason",
                "fixture",
            ],
            "",
        );
    }
    put(
        root,
        PROBE_CAPTURE,
        &format!(
            "head\t{}\n1:0\tneg\tsha256=58cce3241ea33c3d2476803cf12819d0dd3cf5a11e3a2d8239dddb244507a155\trc=1\t\t\n",
            "0".repeat(40)
        ),
    );
    if !git_available() {
        return;
    }
    commit_flows(root, "plan");
    setup(
        root,
        &[
            "plan",
            "approve",
            "--slug",
            APPROVED_SLUG,
            "--review",
            "skipped-flag",
            "--reason",
            "fixture",
        ],
        "",
    );
    put(root, PLAN_FILE, "fn guard() {}\n");
    commit_flows(root, "later");
}

fn fixture() -> Fixture {
    let (dir, root) = sandbox();
    let projects = tempfile::tempdir().unwrap();
    seed_ledger_in(&root, "rows.toml", LEDGER_FIXTURE);
    put(&root, "src/a.rs", "fn alpha() {}\n");
    put(&root, "src/b.rs", "fn gamma() {}\n");
    put(&root, BLOCK_FILE, BLOCK_DOC);
    put(&root, JSON_DOC, r#"{"a":{"b":1},"list":[1,2]}"#);
    put(&root, &format!("docs/plans/{S}.md"), "# Fixture plan\n");
    put(&root, ".claude/backlog-evidence/B-deadbeef/note.txt", "x\n");
    put(&root, &format!("{TRANSCRIPTS}/agent-a1.jsonl"), TRANSCRIPT);
    put(&root, GATE_LOG, GATE_LOG_TEXT);
    put(&root, GATE_IDS, "a::b\n");
    put(&root, &format!("{CAPTURE_DIR}/list-01.txt"), "a row\n");
    put(
        &root,
        &format!("{TEST_PAIR}/brief.toml"),
        "job = \"read a row\"\ngrade = \"forming\"\nstates = [{ name = \"list-01\", shows = \"a row\" }]\n",
    );
    for side in ["one", "two"] {
        put(&root, &format!("{TEST_PAIR}/{side}/list-01.txt"), "a row\n");
    }
    put(
        &root,
        "pairs/answers.toml",
        "[[answer]]\npair = \"07\"\nbetter = \"none\"\n",
    );
    put(&root, "docs/DESIGN.md", "# Look\n");
    put(&root, ".claude/design.toml", DESIGN_HOME);
    put(&root, "ui/a.css", "a { color: #fff; gap: 4px; }\n");
    put(
        &root,
        &format!("{GATE_LIST_DIR}/list.toml"),
        "[[command]]\nid = \"c1\"\ncommand = \"true\"\n",
    );
    put(&root, &format!("{GATE_LIST_DIR}/c1.sh"), "exit 0\n");
    put(
        &root,
        &format!("{BUILTIN}/vocabulary.toml"),
        REVIEW_VOCABULARY,
    );
    put(
        &root,
        &format!("{BUILTIN}/lenses/correctness.md"),
        CORRECTNESS_LENS,
    );
    put(
        &root,
        &format!("{PROJECT_LENSES}/config.toml"),
        "disable = []\n",
    );
    // `review run start --base HEAD` needs a commit to resolve.
    let mut base = "0".repeat(40);
    if git_available() {
        fixture_git(&root, &["add", "src"]);
        fixture_git(&root, &["commit", "-q", "-m", "fixture"]);
        base = fixture_git(&root, &["rev-parse", "HEAD"]);
    }
    let store = stage_tasks_flow(&root, S, &format!("docs/plans/{S}.md"), None);
    write_tasks_store(&store, TASKS_FIXTURE);
    setup(&root, &["flow", "active", "add", "--slug", S], "");
    let builtin = root.join(BUILTIN).to_string_lossy().replace('\\', "/");
    put(
        &root,
        &format!(".claude/flows/{S}/review.toml"),
        &REVIEW_STORE
            .replace("{base}", &base)
            .replace("{builtin}", &builtin),
    );
    setup(
        &root,
        &["inputs", "add", "--json", "-"],
        r#"{"kind": "capture", "text": "flaky probe", "capture_kind": "flaky-test"}"#,
    );
    setup(
        &root,
        &["inputs", "add", "--json", "-"],
        r#"{"kind": "question", "author": "review", "prompt": "Why?", "choice": "text"}"#,
    );
    setup(
        &root,
        &["owners", "add", "--json", "-"],
        r#"{"concern": "date parsing", "owner": "src/a.rs", "paths": ["src/**"]}"#,
    );
    let mint = |summary: &str, kind: &str| {
        let out = setup(
            &root,
            &["backlog", "add", "--summary", summary, "--kind", kind],
            "",
        );
        out["id"].as_str().unwrap().to_string()
    };
    let backlog = [
        mint("probe flakes on slow CI", "flaky-test"),
        mint("slow startup", "debt"),
    ];
    record_agent(&root, projects.path());
    Fixture {
        _dir: dir,
        _projects: projects,
        root,
        backlog,
    }
}

/// Leaves out the lock files, which are named by a hash of the source's
/// absolute path so the copy never takes them, and the parts of `.git` no
/// command reads: sample hooks, the comment-only exclude file and the gitweb
/// description. Every copied file is one more an on-access scanner reads.
fn copy_tree(src: &Path, dst: &Path) {
    copy_dir(src, dst, false);
}

/// Git object files are hard-linked rather than copied: git never rewrites
/// one in place, and a link is a new directory entry, not a new file for the
/// scanner to read.
fn copy_dir(src: &Path, dst: &Path, objects: bool) {
    fs::create_dir_all(dst).unwrap();
    let in_git = src.file_name().is_some_and(|d| d == ".git");
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == ".locks"
            || (in_git && ["hooks", "info", "description"].contains(&&*name.to_string_lossy()))
        {
            continue;
        }
        let to = dst.join(&name);
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to, objects || (in_git && name == "objects"));
        } else {
            let made = if objects {
                fs::hard_link(entry.path(), &to).or_else(|_| fs::copy(entry.path(), &to).map(drop))
            } else {
                fs::copy(entry.path(), &to).map(drop)
            };
            // A command on another worker thread may remove a short-lived
            // file between the listing and the copy.
            match made {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                other => {
                    other.unwrap();
                }
            }
        }
    }
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    /// The directory the command ran in, kept alive so a write can be re-read.
    root: PathBuf,
    _copy: Option<tempfile::TempDir>,
}

/// Every file under `root`, by relative path. The git directory, the lock
/// files (named by a hash of the absolute path) and the flow registry (which
/// stamps the time of day) are left out because they differ between runs of
/// the same command.
/// Records stamp wall-clock datetimes, so two runs of one write differ there
/// and in the sidecar digest that follows; both are masked out, as is the
/// copy's own absolute path, which a write may record.
fn datetime() -> &'static regex::bytes::Regex {
    static RE: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::bytes::Regex::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?(Z|[+-][0-9]{2}:[0-9]{2})?")
            .unwrap()
    })
}

fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let shown = root.to_string_lossy().replace('\\', "/");
    let bare = shown.strip_prefix("//?/").unwrap_or(&shown);
    let own = regex::bytes::Regex::new(&format!("(//\\?/)?{}", regex::escape(bare))).unwrap();
    // `gate run` names its job from a hash of the copy's run directory.
    let job = regex::bytes::Regex::new("tomlctl-gate-[0-9a-f]{16}-").unwrap();
    let mask = |bytes: &[u8]| {
        let bytes = datetime().replace_all(bytes, &b"<datetime>"[..]);
        let bytes = job.replace_all(&bytes, &b"tomlctl-gate-<job>-"[..]);
        own.replace_all(&bytes, &b"<root>"[..]).into_owned()
    };
    fn walk(
        root: &Path,
        dir: &Path,
        mask: &dyn Fn(&[u8]) -> Vec<u8>,
        out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>,
    ) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if [
                ".git",
                ".locks",
                "active-flow.toml",
                "active-flow.toml.sha256",
            ]
            .iter()
            .any(|skip| name == *skip)
            {
                continue;
            }
            if entry.file_type().unwrap().is_dir() {
                walk(root, &entry.path(), mask, out);
            } else if !name.to_string_lossy().ends_with(".sha256") {
                let rel = entry.path().strip_prefix(root).unwrap().to_path_buf();
                out.insert(rel, mask(&fs::read(entry.path()).unwrap()));
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(root, root, &mask, &mut out);
    // A gate run's `<id>.pid` holds process and session ids, which differ by
    // run; each all-digit line is masked, so its line count still compares.
    // Its whole-second durations differ too once a loaded machine pushes one
    // command past a second boundary: `DUR=` in `<id>.exit`, `"duration_s"`,
    // `"total_s"` and `"elapsed_s"` in the JSON, and `duration:` or
    // `duration_s:` in `blocks.txt`. `progress.json` also records the
    // runner's own `"pid"`.
    let pid_line = regex::bytes::Regex::new(r"(?m)^[0-9]+(\r?)$").unwrap();
    let pid_key = regex::bytes::Regex::new(r#"("pid":\s*)[0-9]+"#).unwrap();
    let duration =
        regex::bytes::Regex::new(r#"(DUR=|"?(?:duration(?:_s)?|total_s|elapsed_s)"?:\s*)[0-9]+"#)
            .unwrap();
    for (rel, bytes) in out.iter_mut() {
        if !(rel.starts_with(GATE_RUN_DIR) || rel.starts_with(GATE_LIST_DIR)) {
            continue;
        }
        if rel.extension().is_some_and(|ext| ext == "pid") {
            *bytes = pid_line.replace_all(bytes, &b"<pid>$1"[..]).into_owned();
        }
        *bytes = pid_key.replace_all(bytes, &b"${1}<pid>"[..]).into_owned();
        *bytes = duration.replace_all(bytes, &b"${1}<s>"[..]).into_owned();
    }
    out
}

/// Stands in for a `clock` case's call-time stamp. It keeps a whole-second
/// UTC stamp's length and first character, so a `--max-chars` trim of the
/// real stamp, which no mask can recognise, still compares equal.
const CALL_TIME: &str = "2000-01-01T00:00:00Z";

/// The case arguments that name a fixture path. A run sets no working
/// directory, so `run` joins each to the run's root before passing it on.
const PATH_ARGS: &[&str] = &[
    LEDGER,
    JSON_DOC,
    BLOCK_FILE,
    PLANS_DIR,
    TRANSCRIPTS,
    BUILTIN,
    PROJECT_LENSES,
    PROBE_CAPTURE,
    REVIEW_REPORT,
    BASE_TREE,
    GATE_RUN_DIR,
    GATE_LIST_DIR,
    GATE_LOG,
    GATE_IDS,
    CAPTURE_DIR,
];

/// Run `case` with `before` ahead of the subcommand and `after` behind it —
/// globals are accepted in either position. A write runs on its own copy of
/// the fixture. A `clock` case's stdout has each stamp no earlier than the
/// call's second replaced with [`CALL_TIME`]; older stamps are left as data.
fn run(fx: &Fixture, case: &Case, before: &[&str], after: &[&str]) -> Run {
    let mut copy = None;
    let root = if case.isolated {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        copy_tree(&fx.root, &root);
        copy = Some(dir);
        root
    } else {
        fx.root.clone()
    };
    let argv: Vec<String> = case
        .argv
        .iter()
        .map(|a| {
            if PATH_ARGS.contains(a) {
                return root.join(a).to_string_lossy().into_owned();
            }
            a.replace("{B1}", &fx.backlog[0])
                .replace("{B2}", &fx.backlog[1])
        })
        .collect();
    // Everything after a `--` is a wrapped command's own argv, so the
    // options go ahead of it.
    let split = argv.iter().position(|a| a == "--").unwrap_or(argv.len());
    let called = jiff::Timestamp::now().as_second();
    let out = cli(&root)
        .args(before)
        .args(&argv[..split])
        .args(after)
        .args(&argv[split..])
        .write_stdin(
            case.stdin
                .replace("{B1}", &fx.backlog[0])
                .replace("{B2}", &fx.backlog[1]),
        )
        .output()
        .unwrap();
    let stdout = if case.clock {
        datetime()
            .replace_all(&out.stdout, |m: &regex::bytes::Captures| {
                let stamp = std::str::from_utf8(&m[0]).unwrap();
                match stamp.parse::<jiff::Timestamp>() {
                    Ok(at) if at.as_second() >= called => CALL_TIME.as_bytes().to_vec(),
                    _ => m[0].to_vec(),
                }
            })
            .into_owned()
    } else {
        out.stdout
    };
    Run {
        code: out.status.code(),
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
        root,
        _copy: copy,
    }
}

/// The value at a dotted `path`; a numeric segment indexes an array.
fn nav<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |node, seg| match node {
        Value::Object(map) => map.get(seg),
        Value::Array(items) => seg.parse::<usize>().ok().and_then(|i| items.get(i)),
        _ => None,
    })
}

/// What a `*` segment matches: an object's values or an array's elements.
fn children(v: &Value) -> Vec<&Value> {
    match v {
        Value::Object(map) => map.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => Vec::new(),
    }
}

/// The rows a report-wide option walks: the row set, or the single value.
fn units(report: &Value, shape: Shape) -> Vec<&Value> {
    rows_of(report, shape).map_or_else(|| vec![report], |rows| rows.iter().collect())
}

/// `--get '*'`: every match of every row on its own line, unsplit.
fn expected_wild_get(report: &Value, shape: Shape) -> String {
    units(report, shape)
        .into_iter()
        .flat_map(children)
        .map(|v| format!("{}\n", value_text(v)))
        .collect()
}

/// `--max-chars n` over every string value, keys untouched.
fn trim_strings(v: &mut Value, n: usize) {
    match v {
        Value::String(s) => {
            let len = s.chars().count();
            if len > n {
                *s = format!("{}…(+{})", s.chars().take(n).collect::<String>(), len - n);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|i| trim_strings(i, n)),
        Value::Object(map) => map.values_mut().for_each(|i| trim_strings(i, n)),
        _ => {}
    }
}

/// `--omit key --max-chars n`: `key` leaves every row and the header (or the
/// single value), then every remaining string is trimmed.
fn expected_omit_trim(report: &Value, shape: Shape, key: Option<&str>, n: usize) -> Value {
    let mut out = report.clone();
    if let Some(key) = key {
        if let Some(map) = out.as_object_mut() {
            map.shift_remove(key);
        }
        let rows = match shape {
            Shape::Top => out.as_array_mut(),
            Shape::Field(field) => out.get_mut(field).and_then(Value::as_array_mut),
            Shape::One | Shape::Text => None,
        };
        for row in rows.into_iter().flatten() {
            if let Some(map) = row.as_object_mut() {
                map.shift_remove(key);
            }
        }
    }
    trim_strings(&mut out, n);
    out
}

/// The report with its rows narrowed to those `--where key=<want>` keeps: a
/// row whose `key` equals `want`, or holds it as an array element.
fn filtered(report: &Value, shape: Shape, key: &str, want: &Value) -> Value {
    let keep = |row: &&Value| match nav(row, key) {
        Some(Value::Array(items)) => items.contains(want),
        Some(v) => v == want,
        None => false,
    };
    let rows: Vec<Value> = rows_of(report, shape)
        .unwrap()
        .iter()
        .filter(keep)
        .cloned()
        .collect();
    match shape {
        Shape::Field(field) => {
            let mut out = report.clone();
            out[field] = Value::Array(rows);
            out
        }
        _ => Value::Array(rows),
    }
}

/// The first array-valued field of a single-object report, for `--rows`.
fn array_field(report: &Value) -> Option<&str> {
    report.as_object()?.iter().find_map(|(k, v)| {
        v.as_array()
            .is_some_and(|a| !a.is_empty())
            .then_some(k.as_str())
    })
}

/// Whether `run` was refused with `kind=validation` under `--error-format json`.
fn refused_as_validation(run: &Run) -> bool {
    run.code == Some(1)
        && run.stdout.is_empty()
        && serde_json::from_str::<Value>(run.stderr.trim())
            .is_ok_and(|e| e["error"]["kind"] == "validation")
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn rows_of(report: &Value, shape: Shape) -> Option<&Vec<Value>> {
    match shape {
        Shape::Top => report.as_array(),
        Shape::Field(key) => report.get(key)?.as_array(),
        Shape::One | Shape::Text => None,
    }
}

/// The `--lines` encoding derived from the plain report, independently of
/// the binary's own split.
fn expected_lines(report: &Value, shape: Shape) -> Vec<Value> {
    match shape {
        Shape::Top => report.as_array().unwrap().clone(),
        Shape::Field(key) => field_lines(report, key),
        Shape::One | Shape::Text => vec![report.clone()],
    }
}

/// The header line, when the header is not empty, then one line per row.
fn field_lines(report: &Value, key: &str) -> Vec<Value> {
    let mut header = report.as_object().unwrap().clone();
    let rows = header.shift_remove(key).unwrap();
    let mut lines = Vec::new();
    if !header.is_empty() {
        lines.push(Value::Object(header));
    }
    lines.extend(rows.as_array().unwrap().iter().cloned());
    lines
}

fn expected_select(report: &Value, shape: Shape, key: &str) -> Value {
    let project = |row: &Value| {
        let mut out = serde_json::Map::new();
        if let Some(v) = nav(row, key) {
            out.insert(key.to_string(), v.clone());
        }
        Value::Object(out)
    };
    match shape {
        Shape::Top => Value::Array(report.as_array().unwrap().iter().map(project).collect()),
        Shape::Field(field) => {
            let mut out = report.clone();
            let rows = out[field].as_array().unwrap().iter().map(project).collect();
            out[field] = Value::Array(rows);
            out
        }
        Shape::One | Shape::Text => project(report),
    }
}

fn expected_get(report: &Value, shape: Shape, key: &str) -> String {
    let lines: Vec<String> = match rows_of(report, shape) {
        Some(rows) => rows
            .iter()
            .map(|r| nav(r, key).map(value_text).unwrap_or_default())
            .collect(),
        None => match nav(report, key) {
            Some(Value::Array(items)) => items.iter().map(value_text).collect(),
            Some(v) => vec![value_text(v)],
            None => Vec::new(),
        },
    };
    lines.iter().map(|l| format!("{l}\n")).collect()
}

fn json_lines(stdout: &str) -> Result<Vec<Value>, String> {
    stdout
        .lines()
        .map(|line| serde_json::from_str(line).map_err(|e| format!("{e}: {line}")))
        .collect()
}

fn keys(v: &Value) -> Vec<&String> {
    v.as_object()
        .map(|o| o.keys().collect())
        .unwrap_or_default()
}

/// Every failure of `case`, as messages; empty when it passes.
fn check(fx: &Fixture, case: &Case) -> Vec<String> {
    let what = case.argv.join(" ");
    let mut fails = Vec::new();
    let mut fail = |msg: String| fails.push(format!("`{what}`: {msg}"));

    let plain = run(fx, case, &[], &[]);
    if plain.code != Some(0) || plain.stdout.is_empty() {
        fail(format!(
            "plain run exited {:?} with stdout {:?}; stderr: {}",
            plain.code, plain.stdout, plain.stderr
        ));
        return fails;
    }

    let quiet = run(fx, case, &["-q"], &[]);
    if !quiet.stdout.is_empty() || quiet.code != plain.code {
        fail(format!(
            "-q exited {:?} (plain {:?}) and printed {:?}",
            quiet.code, plain.code, quiet.stdout
        ));
    }

    let lines = run(fx, case, &[], &["--lines"]);
    if let Some(message) = case.refuses_lines
        && (lines.code == Some(0) || !lines.stdout.is_empty() || !lines.stderr.contains(message))
    {
        fail(format!(
            "--lines must be refused with {message:?}; exited {:?}, stdout {:?}, stderr {:?}",
            lines.code, lines.stdout, lines.stderr
        ));
    }
    if let Shape::Text = case.shape {
        return fails;
    }

    let report: Value = match serde_json::from_str(&plain.stdout) {
        Ok(v) => v,
        Err(e) => {
            fail(format!("plain stdout is not one JSON value: {e}"));
            return fails;
        }
    };
    if !matches!(case.shape, Shape::One) && rows_of(&report, case.shape).is_none_or(Vec::is_empty) {
        fail(format!(
            "the fixture must give the report rows where {:?} puts them: {report}",
            case.shape
        ));
        return fails;
    }

    match json_lines(&lines.stdout) {
        _ if case.refuses_lines.is_some() => {}
        Err(e) => fail(format!("--lines line is not one JSON value: {e}")),
        Ok(got) if case.write && matches!(case.shape, Shape::One) => {
            if got.len() != 1 || keys(&got[0]) != keys(&report) {
                fail(format!(
                    "--lines must print the envelope as one line: {got:?}"
                ));
            }
        }
        Ok(got) => {
            let want = expected_lines(&report, case.shape);
            if got != want {
                fail(format!("--lines printed {got:?}, expected {want:?}"));
            }
        }
    }

    let select = run(fx, case, &[], &["--select", case.key]);
    let want = expected_select(&report, case.shape, case.key);
    match serde_json::from_str::<Value>(&select.stdout) {
        Ok(got) if got == want => {}
        _ => fail(format!(
            "--select {} printed {:?} (stderr {:?}), expected {want}",
            case.key, select.stdout, select.stderr
        )),
    }

    let get = run(fx, case, &[], &["--get", case.key]);
    let want = expected_get(&report, case.shape, case.key);
    if get.stdout != want || get.code != Some(0) {
        fail(format!(
            "--get {} printed {:?} (stderr {:?}), expected {want:?}",
            case.key, get.stdout, get.stderr
        ));
    }

    if let Some(rows) = rows_of(&report, case.shape) {
        let template = run(fx, case, &[], &["--template", &format!("{{{}}}", case.key)]);
        if template.code != Some(0) || template.stdout.lines().count() != rows.len() {
            fail(format!(
                "--template {{{}}} printed {:?} (stderr {:?}), expected {} lines",
                case.key,
                template.stdout,
                template.stderr,
                rows.len()
            ));
        }

        if rows.len() > 1 {
            let limited = run(fx, case, &[], &["--limit", "1", "--lines"]);
            match json_lines(&limited.stdout) {
                Ok(got)
                    if limited.code == Some(0)
                        && got.len() == 2
                        && got[0]["limited"]
                            == serde_json::json!({ "shown": 1, "total": rows.len() }) => {}
                _ => fail(format!(
                    "--limit 1 --lines printed {:?} (stderr {:?}), expected a limited header and 1 of {} rows",
                    limited.stdout,
                    limited.stderr,
                    rows.len()
                )),
            }
        }
    }

    if !case.write {
        read_options(fx, case, &report)
            .into_iter()
            .for_each(&mut fail);
    }

    if case.write {
        let absent = ["--get", "definitely_absent_field"];
        let shaped = run(fx, case, &[], &absent);
        if shaped.code != Some(0) || !shaped.stderr.contains("tomlctl: warning:") {
            fail(format!(
                "a failed --get on a write exited {:?} with stderr {:?}; expected exit 0 and a warning",
                shaped.code, shaped.stderr
            ));
        }
        let (shaped_files, plain_files) = (snapshot(&shaped.root), snapshot(&plain.root));
        if shaped_files != plain_files {
            let differ: Vec<String> = shaped_files
                .keys()
                .chain(plain_files.keys())
                .filter(|rel| shaped_files.get(*rel) != plain_files.get(*rel))
                .map(|rel| rel.display().to_string())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            fail(format!(
                "a failed --get on a write left different files than the plain write: {differ:?}"
            ));
        }
        if case.argv[0] == "set" {
            let json = run(fx, case, &["--error-format", "json"], &absent);
            let warned = json.stderr.lines().any(|line| {
                serde_json::from_str::<Value>(line).is_ok_and(|v| v["warning"].is_object())
            });
            if json.code != Some(0) || !warned {
                fail(format!(
                    "--error-format json must put the warning on stderr as a JSON line: exited {:?}, stderr {:?}",
                    json.code, json.stderr
                ));
            }
        }
    }
    fails
}

/// The report-shaping globals on a read: a wildcard `--get`, `--omit` with
/// `--max-chars`, `--rows` on a single object (refused on a row report),
/// `--header` (a no-op on a single object), and a global `--where` on a row
/// report (refused on a single object). Writes are left out because each run writes.
fn read_options(fx: &Fixture, case: &Case, report: &Value) -> Vec<String> {
    let mut fails = Vec::new();
    let shape = case.shape;
    let rows = rows_of(report, shape);
    let refusal = |after: &[&str]| {
        let mut argv = vec!["--error-format", "json"];
        argv.extend_from_slice(after);
        let got = run(fx, case, &[], &argv);
        (refused_as_validation(&got), got.stderr)
    };

    let wild = run(fx, case, &[], &["--get", "*"]);
    let want = expected_wild_get(report, shape);
    if wild.code != Some(0) || wild.stdout != want {
        fails.push(format!(
            "--get '*' printed {:?} (stderr {:?}), expected {want:?}",
            wild.stdout, wild.stderr
        ));
    }

    let objects = units(report, shape).iter().all(|u| u.is_object());
    let omit = (objects && case.key.parse::<usize>().is_err()).then_some(case.key);
    let mut after = vec!["--max-chars", "1"];
    if let Some(key) = omit {
        after.extend(["--omit", key]);
    }
    let trimmed = run(fx, case, &[], &after);
    let want = expected_omit_trim(report, shape, omit, 1);
    match serde_json::from_str::<Value>(&trimmed.stdout) {
        Ok(got) if got == want && trimmed.code == Some(0) => {}
        _ => fails.push(format!(
            "{} printed {:?} (stderr {:?}), expected {want}",
            after.join(" "),
            trimmed.stdout,
            trimmed.stderr
        )),
    }

    match rows {
        None => {
            if let Some(field) = array_field(report) {
                let rerooted = run(fx, case, &[], &["--rows", field, "--lines"]);
                let want = field_lines(report, field);
                match json_lines(&rerooted.stdout) {
                    Ok(got) if got == want && rerooted.code == Some(0) => {}
                    _ => fails.push(format!(
                        "--rows {field} --lines printed {:?} (stderr {:?}), expected {want:?}",
                        rerooted.stdout, rerooted.stderr
                    )),
                }
            }
            let header = run(fx, case, &[], &["--header"]);
            match serde_json::from_str::<Value>(&header.stdout) {
                Ok(got) if got == *report && header.code == Some(0) => {}
                _ => fails.push(format!(
                    "--header on a single object printed {:?} (stderr {:?}), expected {report}",
                    header.stdout, header.stderr
                )),
            }
            let (refused, stderr) = refusal(&["--where", "a=b"]);
            if !refused {
                fails.push(format!(
                    "--where a=b on a single object must be refused as validation; stderr {stderr:?}"
                ));
            }
        }
        Some(rows) => {
            let (refused, stderr) = refusal(&["--rows", "x"]);
            if !refused {
                fails.push(format!(
                    "--rows on a row report must be refused as validation; stderr {stderr:?}"
                ));
            }
            if let Shape::Field(field) = shape {
                let header = run(fx, case, &[], &["--header"]);
                let mut want = report.clone();
                want.as_object_mut().unwrap().shift_remove(field);
                match serde_json::from_str::<Value>(&header.stdout) {
                    Ok(got) if got == want && header.code == Some(0) => {}
                    _ => fails.push(format!(
                        "--header printed {:?} (stderr {:?}), expected {want}",
                        header.stdout, header.stderr
                    )),
                }
            }
            let scalar = rows
                .first()
                .filter(|row| row.is_object())
                .and_then(|row| nav(row, case.key))
                .map(|v| v.as_array().and_then(|a| a.first()).unwrap_or(v))
                .filter(|v| v.is_string() || v.is_number() || v.is_boolean());
            if let Some(value) = scalar {
                let pair = format!("{}={}", case.key, value_text(value));
                let filtered_run = run(fx, case, &[], &["--where", &pair, "--lines"]);
                let want = expected_lines(&filtered(report, shape, case.key, value), shape);
                match json_lines(&filtered_run.stdout) {
                    Ok(got) if got == want && filtered_run.code == Some(0) => {}
                    _ => fails.push(format!(
                        "--where {pair} --lines printed {:?} (stderr {:?}), expected {want:?}",
                        filtered_run.stdout, filtered_run.stderr
                    )),
                }
            }
        }
    }
    fails
}

/// A read verb that prints compact JSON fails a shaping error, unlike a
/// write: an unresolved flow must not hand `$(tomlctl flow resolve --get
/// slug)` the whole envelope with exit 0.
#[test]
fn a_compact_read_fails_a_bad_get() {
    let (_dir, root) = sandbox();
    put(&root, "doc.toml", "a = 1\n");
    let reads: &[&[&str]] = &[
        &["validate", "doc.toml"],
        &["flow", "resolve"],
        &["flow", "doctor"],
        &["flow", "active", "list"],
    ];
    let doc = root.join("doc.toml");
    for argv in reads {
        let argv: Vec<&str> = argv
            .iter()
            .map(|a| {
                if *a == "doc.toml" {
                    doc.to_str().unwrap()
                } else {
                    a
                }
            })
            .collect();
        let out = cli(&root)
            .args(["--error-format", "json"])
            .args(&argv)
            .args(["--get", "nope"])
            .output()
            .unwrap();
        let what = argv.join(" ");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "`{what}`: stderr {stderr}");
        assert!(out.stdout.is_empty(), "`{what}` printed to stdout");
        let err: Value = serde_json::from_str(stderr.trim()).unwrap();
        assert_eq!(err["error"]["kind"], "validation", "`{what}`: {err}");
    }
}

/// A verb that prints a report and writes a file shapes the report first, so
/// a refused output option leaves the file alone.
#[test]
fn a_bad_select_leaves_the_written_file_alone() {
    let fx = fixture();
    open_plan(&fx.root, PLAN_SLUG);
    let report = fx.root.join(REVIEW_REPORT);
    let feed = implement_runs_dir(&fx.root, PLAN_SLUG).join("progress.json");
    let out = report.to_str().unwrap();
    let calls: [(&[&str], &Path); 2] = [
        (
            &["review", "report", "--slug", S, "--run", "U1", "--out", out],
            &report,
        ),
        (&["plan", "progress", "--slug", PLAN_SLUG], &feed),
    ];
    for (argv, written) in calls {
        fs::create_dir_all(written.parent().unwrap()).unwrap();
        fs::write(written, "before\n").unwrap();
        let out = cli(&fx.root)
            .args(argv)
            .args(["--select", "nope"])
            .output()
            .unwrap();
        let what = argv.join(" ");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "`{what}`: stderr {stderr}");
        assert!(out.stdout.is_empty(), "`{what}` printed to stdout");
        assert!(stderr.contains("nope"), "`{what}`: stderr {stderr}");
        let kept = fs::read_to_string(written).unwrap();
        assert_eq!(kept, "before\n", "`{what}`");
    }
}

/// A report is printed only once its file is written, so a failed write
/// leaves stdout empty.
#[test]
fn a_failed_write_prints_no_report() {
    let fx = fixture();
    open_plan(&fx.root, PLAN_SLUG);
    let feed = implement_runs_dir(&fx.root, PLAN_SLUG).join("progress.json");
    fs::create_dir_all(&feed).unwrap();
    let out = cli(&fx.root)
        .args(["plan", "progress", "--slug", PLAN_SLUG])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "stderr {stderr}");
    assert!(out.stdout.is_empty(), "stderr {stderr}");
    assert!(stderr.contains("progress.json"), "{stderr}");
}

/// `--text-view` prints blocks of `key: value` lines for each report shape,
/// including a list verb that otherwise streams.
#[test]
fn text_view_renders_each_report_shape() {
    let fx = fixture();
    let [b1, b2] = &fx.backlog;
    let view = |argv: &[&str]| {
        let out = cli(&fx.root)
            .args(argv)
            .arg("--text-view")
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "`{argv:?}`: {stderr}");
        String::from_utf8(out.stdout).unwrap()
    };

    let one = view(&["backlog", "get", b1]);
    assert!(one.contains(&format!("id: {b1}\n")), "{one}");
    assert!(one.contains("summary: probe flakes on slow CI\n"), "{one}");
    assert!(!one.trim_start().starts_with('{'), "{one}");

    let top = view(&["tasks", "list", "--slug", S]);
    assert!(!top.trim_start().starts_with('['), "{top}");
    for r in ["first", "second", "third"] {
        assert!(top.contains(&format!("ref: {r}\n")), "{top}");
    }
    assert_eq!(top.matches("\n\n").count(), 2, "{top}");

    let streamed = view(&["backlog", "list"]);
    assert!(streamed.contains(&format!("id: {b1}\n")), "{streamed}");
    assert!(streamed.contains(&format!("id: {b2}\n")), "{streamed}");
    assert!(!streamed.trim_start().starts_with('['), "{streamed}");

    let field = view(&["tasks", "check", "--slug", S]);
    assert!(!field.trim_start().starts_with('{'), "{field}");

    let clash = cli(&fx.root)
        .args(["tasks", "list", "--slug", S, "--text-view", "--lines"])
        .output()
        .unwrap();
    assert_eq!(clash.status.code(), Some(1));
    assert!(clash.stdout.is_empty());
}

/// The leaf command a case's argv names, walked down the capabilities tree.
fn leaf_of(commands: &Value, argv: &[&str]) -> String {
    let mut node = &commands[argv[0]];
    let mut path = vec![argv[0]];
    for word in &argv[1..] {
        match node.get("subcommands").and_then(|s| s.get(*word)) {
            Some(child) => {
                node = child;
                path.push(word);
            }
            None => break,
        }
    }
    assert!(
        node.get("subcommands").is_none(),
        "`{}` stops short of a leaf command",
        argv.join(" ")
    );
    path.join(" ")
}

fn leaves(prefix: &str, node: &Value, out: &mut BTreeSet<String>) {
    match node.get("subcommands").and_then(Value::as_object) {
        Some(subs) => {
            for (name, child) in subs {
                leaves(&format!("{prefix} {name}"), child, out);
            }
        }
        None => {
            out.insert(prefix.to_string());
        }
    }
}

fn capabilities_commands() -> Value {
    let (_dir, root) = sandbox();
    let out = cli(&root).arg("capabilities").output().unwrap();
    assert!(out.status.success());
    let caps: Value = serde_json::from_slice(&out.stdout).unwrap();
    caps["commands"].clone()
}

#[test]
fn every_leaf_command_has_a_case() {
    let commands = capabilities_commands();
    let mut listed = BTreeSet::new();
    for (name, node) in commands.as_object().unwrap() {
        leaves(name, node, &mut listed);
    }
    let covered: BTreeSet<String> = cases().iter().map(|c| leaf_of(&commands, c.argv)).collect();
    let missing: Vec<_> = listed.difference(&covered).collect();
    let unknown: Vec<_> = covered.difference(&listed).collect();
    assert!(
        missing.is_empty() && unknown.is_empty(),
        "commands without a case: {missing:?}; cases naming no command: {unknown:?}"
    );
}

/// The test a case runs under: its command family. Each family is its own
/// test so the runner spreads the cases across processes instead of one test
/// carrying all of them; each also builds its own fixture, which is why the
/// split stops at families.
fn group(case: &Case) -> &'static str {
    match case.argv[0] {
        "items" => "items",
        "flow" => "flow",
        "backlog" => "backlog",
        "tasks" => "tasks",
        "inputs" => "inputs",
        "review" => "review",
        "plan" => "plan",
        _ => "core",
    }
}

macro_rules! group_tests {
    ($($name:ident),* $(,)?) => {
        const GROUPS: &[&str] = &[$(stringify!($name)),*];

        mod every_case_honours_the_output_options {
            $(
                #[test]
                fn $name() {
                    super::honours(stringify!($name));
                }
            )*
        }
    };
}

group_tests!(core, items, flow, backlog, tasks, inputs, review, plan);

#[test]
fn every_case_belongs_to_a_group_test() {
    let orphans: Vec<String> = cases()
        .iter()
        .filter(|c| !GROUPS.contains(&group(c)))
        .map(|c| c.argv.join(" "))
        .collect();
    assert!(orphans.is_empty(), "cases no group test runs: {orphans:?}");
    for name in GROUPS {
        assert!(
            cases().iter().any(|c| group(c) == *name),
            "group test `{name}` has no cases"
        );
    }
}

fn honours(name: &str) {
    let git = git_available();
    let cases: Vec<Case> = cases()
        .into_iter()
        .filter(|c| group(c) == name && (git || !c.git))
        .collect();
    let fx = fixture();
    if name == "plan" {
        plan_flows(&fx.root);
    }
    if name == "review" {
        apply_flow(&fx.root);
    }
    let next = AtomicUsize::new(0);
    let fails = Mutex::new(Vec::new());
    // The group tests already run side by side, so each keeps its own fan-out
    // small rather than oversubscribing the cores with process spawns.
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(4));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(case) = cases.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = check(&fx, case);
                    fails.lock().unwrap().extend(found);
                }
            });
        }
    });
    let fails = fails.into_inner().unwrap();
    assert!(fails.is_empty(), "{}", fails.join("\n\n"));
}
