//! `tomlctl review resolve` against a sandbox whose store is seeded by hand
//! with a prior run `U1` holding each target and a current run `U2` holding
//! the rows that name them in `same_as`. Verdicts go through `review verdict`.

use crate::common;

use std::fs;
use std::path::PathBuf;

use common::{cli, sandbox};
use serde_json::Value as JsonValue;

const SCOPE: &str = "t";

const HEADER: &str = r#"schema_version = 3

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "deep"
started = "2026-10-01T10:00:00Z"

[[runs]]
id = "U2"
command = "review"
family = "code"
depth = "deep"
started = "2026-10-12T10:00:00Z"

[[cells]]
id = "C1"
run = "U1"
wave = 1
slice = ["src/**"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "done"

[[cells]]
id = "C2"
run = "U2"
wave = 1
slice = ["src/**"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "done"

[[cells]]
id = "C3"
run = "U2"
wave = 2
slice = ["src/**"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "done"
"#;

/// A defect row. `same_as` empty omits the key; `extra` is appended verbatim.
fn defect(id: &str, run: &str, cell: &str, status: &str, same_as: &str, extra: &str) -> String {
    let same_as = if same_as.is_empty() {
        String::new()
    } else {
        format!("same_as = \"{same_as}\"\n")
    };
    format!(
        r#"
[[findings]]
id = "{id}"
run = "{run}"
cell = "{cell}"
seen_in = ["{run}"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/lib.rs"
line = 30
symbol = "lib::limit"
summary = "the limit is off by one"
severity = "major"
{same_as}status = "{status}"
{extra}"#
    )
}

/// A prior-run target, `U1`/`C1`, with no `same_as`.
fn target(id: &str, status: &str, extra: &str) -> String {
    defect(id, "U1", "C1", status, "", extra)
}

/// A current-run row in wave 1 naming `same_as`.
fn row(id: &str, same_as: &str, extra: &str) -> String {
    defect(id, "U2", "C2", "unverified", same_as, extra)
}

struct Repo {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Repo {
    fn new(findings: &[String]) -> Self {
        let (dir, root) = sandbox();
        let store = common::scope_review_store_path(&root, SCOPE);
        fs::create_dir_all(store.parent().unwrap()).unwrap();
        fs::write(store, format!("{HEADER}{}", findings.concat())).unwrap();
        Self { _dir: dir, root }
    }

    fn verdict(&self, finding: &str, verdict: &str) {
        self.vote(finding, verdict, &["--by", "verifier"]);
    }

    fn vote(&self, finding: &str, verdict: &str, by: &[&str]) {
        cli(&self.root)
            .args(["--error-format", "json", "review", "verdict", finding])
            .args(["--scope", SCOPE, "--verdict", verdict])
            .args(by)
            .args(["--citation", "src/lib.rs:30", "--rationale"])
            .arg(format!("{verdict} on reading the anchor"))
            .assert()
            .success();
    }

    fn resolve(&self, extra: &[&str]) -> JsonValue {
        let out = cli(&self.root)
            .args(["--error-format", "json", "review", "resolve"])
            .args(["--scope", SCOPE, "--run", "U2"])
            .args(extra)
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("resolve prints JSON")
    }

    fn resolve_refused(&self, extra: &[&str]) -> String {
        let out = cli(&self.root)
            .args(["--error-format", "json", "review", "resolve"])
            .args(["--scope", SCOPE, "--run", "U2"])
            .args(extra)
            .assert()
            .failure();
        String::from_utf8_lossy(&out.get_output().stderr).into_owned()
    }

    fn raw(&self) -> String {
        fs::read_to_string(common::scope_review_store_path(&self.root, SCOPE)).unwrap()
    }

    fn store(&self) -> toml::Value {
        toml::from_str(&self.raw()).unwrap()
    }

    fn findings(&self) -> Vec<toml::Value> {
        self.store()["findings"].as_array().unwrap().clone()
    }

    fn finding(&self, id: &str) -> toml::Value {
        self.findings()
            .into_iter()
            .find(|f| f["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("no finding {id}"))
    }

    fn field(&self, id: &str, key: &str) -> Option<String> {
        self.finding(id)
            .get(key)
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    }

    fn strings(&self, id: &str, key: &str) -> Vec<String> {
        self.finding(id)
            .get(key)
            .and_then(toml::Value::as_array)
            .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    }

    /// `(by, verdict)` of every verdict recorded against `id`, in store order.
    fn verdicts_on(&self, id: &str) -> Vec<(String, String)> {
        self.store()
            .get("verdicts")
            .and_then(toml::Value::as_array)
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|v| v["finding"].as_str() == Some(id))
            .map(|v| {
                (
                    v["by"].as_str().unwrap().to_string(),
                    v["verdict"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }

    /// Asserts the row merged into `into` with `outcome`.
    fn assert_merged(&self, id: &str, into: &str, outcome: &str) {
        assert_eq!(self.field(id, "status").as_deref(), Some("merged"), "{id}");
        assert_eq!(self.field(id, "merged_into").as_deref(), Some(into), "{id}");
        assert_eq!(self.field(id, "outcome").as_deref(), Some(outcome), "{id}");
    }
}

fn s(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

#[test]
fn same_as_repeat_merges_and_appends_seen_in_once() {
    let fresh = |id: &str| {
        row(
            id,
            "F1",
            "evidence = [\"src/lib.rs:34 still loops to len\"]\n",
        )
        .replace("line = 30", "line = 34")
    };
    let repo = Repo::new(&[
        target(
            "F1",
            "open",
            "evidence = [\"src/lib.rs:30 loops to len\"]\n",
        ),
        fresh("F2"),
        fresh("F3"),
    ]);
    repo.verdict("F2", "confirmed");
    repo.verdict("F3", "plausible");

    let out = repo.resolve(&[]);
    assert_eq!(out["resolved"].as_array().unwrap().len(), 2, "{out}");
    repo.assert_merged("F2", "F1", "repeat");
    repo.assert_merged("F3", "F1", "repeat");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
    assert_eq!(
        repo.strings("F1", "seen_in"),
        s(&["U1", "U2"]),
        "two repeats from one run append it once"
    );
    assert_eq!(repo.finding("F1")["line"].as_integer(), Some(34));
    assert_eq!(
        repo.strings("F1", "evidence"),
        s(&["src/lib.rs:34 still loops to len"])
    );
}

#[test]
fn a_repeat_in_another_file_keeps_the_targets_line() {
    let repo = Repo::new(&[
        target(
            "F1",
            "open",
            "evidence = [\"src/lib.rs:30 loops to len\"]\n",
        ),
        row(
            "F2",
            "F1",
            "evidence = [\"src/other.rs:34 loops to len\"]\n",
        )
        .replace("line = 30", "line = 34")
        .replace("file = \"src/lib.rs\"", "file = \"src/other.rs\""),
    ]);
    repo.verdict("F2", "confirmed");

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "repeat");
    assert_eq!(repo.finding("F1")["line"].as_integer(), Some(30));
    assert_eq!(repo.strings("F1", "seen_in"), s(&["U1", "U2"]));
    assert_eq!(
        repo.strings("F1", "evidence"),
        s(&["src/other.rs:34 loops to len"])
    );
}

#[test]
fn contested_row_merges_and_records_outcome() {
    let repo = Repo::new(&[
        target("F1", "scheduled", ""),
        row("F2", "F1", "").replace("route = \"verifier\"", "route = \"panel\""),
    ]);
    repo.vote("F2", "refuted", &["--by", "panel", "--seat", "1"]);
    let waiting = repo.resolve(&[]);
    assert_eq!(
        waiting["pending"][0]["reason"], "verdicts incomplete",
        "one refuting seat of three decides nothing: {waiting}"
    );
    repo.vote("F2", "confirmed", &["--by", "panel", "--seat", "2"]);
    repo.vote("F2", "refuted", &["--by", "panel", "--seat", "3"]);

    let out = repo.resolve(&[]);
    assert_eq!(out["resolved"][0]["outcome"], "contested", "{out}");
    repo.assert_merged("F2", "F1", "contested");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("scheduled"));
    assert_eq!(repo.strings("F1", "seen_in"), s(&["U1"]));
}

#[test]
fn panel_row_waits_on_its_quorum_whatever_else_is_recorded() {
    let repo = Repo::new(&[
        target("F1", "open", ""),
        row("F2", "F1", "").replace("route = \"verifier\"", "route = \"panel\""),
    ]);
    repo.vote("F2", "confirmed", &["--by", "panel", "--seat", "1"]);
    let mut text = repo.raw();
    text.push_str(
        "\n[[verdicts]]\nfinding = \"F2\"\nrun = \"U2\"\nby = \"verifier\"\nverdict = \"confirmed\"\ncitation = \"src/lib.rs:30\"\nrationale = \"seeded past the route check\"\n",
    );
    fs::write(common::scope_review_store_path(&repo.root, SCOPE), text).unwrap();

    let waiting = repo.resolve(&[]);
    assert_eq!(
        waiting["pending"][0]["reason"], "verdicts incomplete",
        "one seat decides nothing, and a verifier verdict is not a seat: {waiting}"
    );
    assert_eq!(repo.field("F2", "status").as_deref(), Some("unverified"));

    repo.vote("F2", "confirmed", &["--by", "panel", "--seat", "2"]);
    let out = repo.resolve(&[]);
    assert_eq!(out["resolved"][0]["outcome"], "repeat", "{out}");
    repo.assert_merged("F2", "F1", "repeat");
}

#[test]
fn refuted_same_as_on_open_is_contested() {
    let repo = Repo::new(&[target("F1", "unverified", ""), row("F2", "F1", "")]);
    repo.verdict("F1", "confirmed");
    repo.verdict("F2", "refuted");

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "contested");
    assert_eq!(
        repo.field("F1", "status").as_deref(),
        Some("open"),
        "a contested target keeps its status"
    );
    assert_eq!(
        repo.verdicts_on("F1"),
        vec![
            ("verifier".to_string(), "confirmed".to_string()),
            ("verifier".to_string(), "refuted".to_string()),
        ],
        "the target keeps its own verdict and gains the refuting one"
    );
}

#[test]
fn confirmed_same_as_on_refuted_reopens() {
    let repo = Repo::new(&[target("F1", "unverified", ""), row("F2", "F1", "")]);
    repo.verdict("F1", "refuted");
    repo.verdict("F2", "confirmed");

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "reopened");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
    assert_eq!(
        repo.verdicts_on("F1").last(),
        Some(&("verifier".to_string(), "confirmed".to_string())),
        "the reopened target gains the confirming verdict"
    );
}

/// `by` arguments of a complete vote on each route.
const VERIFIER: &[&[&str]] = &[&["--by", "verifier"]];
const PANEL: &[&[&str]] = &[
    &["--by", "panel", "--seat", "1"],
    &["--by", "panel", "--seat", "2"],
    &["--by", "panel", "--seat", "3"],
];

#[test]
fn a_reopened_target_takes_the_route_of_the_row_that_reopened_it() {
    for (from, refuting, to, confirming) in [
        ("verifier", VERIFIER, "panel", PANEL),
        ("panel", PANEL, "verifier", VERIFIER),
    ] {
        let on = |row: String, route: &str| {
            row.replace("route = \"verifier\"", &format!("route = \"{route}\""))
        };
        let repo = Repo::new(&[
            on(target("F1", "unverified", ""), from),
            on(row("F2", "F1", ""), to),
        ]);
        for by in refuting {
            repo.vote("F1", "refuted", by);
        }
        for by in confirming {
            repo.vote("F2", "confirmed", by);
        }

        repo.resolve(&[]);
        repo.assert_merged("F2", "F1", "reopened");
        assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
        assert_eq!(
            repo.field("F1", "route").as_deref(),
            Some(to),
            "the target is read by the verdicts that reopened it, not its {from} ones"
        );
    }
}

#[test]
fn a_contested_target_keeps_its_route() {
    let repo = Repo::new(&[
        target("F1", "unverified", ""),
        row("F2", "F1", "").replace("route = \"verifier\"", "route = \"panel\""),
    ]);
    repo.verdict("F1", "confirmed");
    for by in PANEL {
        repo.vote("F2", "refuted", by);
    }

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "contested");
    assert_eq!(repo.field("F1", "route").as_deref(), Some("verifier"));
}

#[test]
fn plausible_same_as_on_refuted_is_contested() {
    let repo = Repo::new(&[target("F1", "unverified", ""), row("F2", "F1", "")]);
    repo.verdict("F1", "refuted");
    repo.verdict("F2", "plausible");

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "contested");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("refuted"));
}

#[test]
fn confirmed_same_as_on_resolved_is_regression() {
    let repo = Repo::new(&[
        target(
            "F1",
            "resolved",
            "resolution = \"fixed\"\nresolved = 2026-10-02\n",
        ),
        row("F2", "F1", ""),
    ]);
    repo.verdict("F2", "confirmed");

    repo.resolve(&[]);
    assert_eq!(repo.field("F2", "status").as_deref(), Some("open"));
    assert_eq!(repo.field("F2", "outcome").as_deref(), Some("regression"));
    assert_eq!(repo.strings("F2", "related"), s(&["F1"]));
    assert_eq!(repo.field("F2", "merged_into"), None);
    assert_eq!(repo.field("F1", "status").as_deref(), Some("resolved"));
}

#[test]
fn same_as_on_parked_is_suppressed() {
    let repo = Repo::new(&[
        target("F1", "parked", "park_reason = \"waits on the v3 store\"\n"),
        row("F2", "F1", ""),
    ]);
    repo.verdict("F2", "confirmed");

    repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "suppressed");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("parked"));
}

/// `F1` is a prior-run advisory converted to the defect `F4`; `F2` names the
/// advisory, so its outcome is read off the replacement.
#[test]
fn same_as_on_converted_advisory_follows_to_its_replacement() {
    let advisory = r#"
[[findings]]
id = "F1"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "advisory"
lens = "correctness"
route = "none"
file = "src/lib.rs"
line = 30
symbol = "lib::limit"
summary = "the limit could be inclusive"
angle = "alternative"
rationale = "callers pass a length"
adoption_cost = "one comparison"
status = "converted"
converted_to = "F4"
"#
    .to_string();

    let open = Repo::new(&[
        advisory.clone(),
        target("F4", "open", ""),
        row("F2", "F1", ""),
    ]);
    open.verdict("F2", "confirmed");
    let out = open.resolve(&[]);
    assert_eq!(out["resolved"][0]["target"], "F4", "{out}");
    open.assert_merged("F2", "F4", "repeat");
    assert_eq!(open.strings("F4", "seen_in"), s(&["U1", "U2"]));
    assert_eq!(open.field("F1", "status").as_deref(), Some("converted"));

    let fixed = Repo::new(&[
        advisory,
        target(
            "F4",
            "resolved",
            "resolution = \"fixed\"\nresolved = 2026-10-02\n",
        ),
        row("F2", "F1", ""),
    ]);
    fixed.verdict("F2", "confirmed");
    fixed.resolve(&[]);
    assert_eq!(fixed.field("F2", "outcome").as_deref(), Some("regression"));
    assert_eq!(fixed.strings("F2", "related"), s(&["F4"]));
}

/// A current-run advisory naming `same_as`, born `open` as `review add` leaves it.
fn advisory_row(id: &str, same_as: &str) -> String {
    format!(
        r#"
[[findings]]
id = "{id}"
run = "U2"
cell = "C2"
seen_in = ["U2"]
family = "code"
kind = "advisory"
lens = "correctness"
route = "none"
file = "src/lib.rs"
line = 41
symbol = "lib::limit"
summary = "the limit could be inclusive"
angle = "alternative"
rationale = "callers pass a length"
adoption_cost = "one comparison"
same_as = "{same_as}"
status = "open"
"#
    )
}

#[test]
fn advisory_duplicate_of_open_target_repeats_without_a_verdict() {
    let repo = Repo::new(&[target("F1", "open", ""), advisory_row("F2", "F1")]);

    let out = repo.resolve(&[]);
    assert_eq!(out["resolved"][0]["outcome"], "repeat", "{out}");
    assert_eq!(out["pending"].as_array().unwrap().len(), 0, "{out}");
    repo.assert_merged("F2", "F1", "repeat");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
    assert_eq!(repo.strings("F1", "seen_in"), s(&["U1", "U2"]));
    assert_eq!(
        repo.finding("F1")["line"].as_integer(),
        Some(30),
        "an advisory's anchor does not move the target's"
    );
    assert!(repo.verdicts_on("F1").is_empty());
}

#[test]
fn advisory_duplicate_of_dismissed_target_is_suppressed() {
    let repo = Repo::new(&[
        target("F1", "dismissed", "dismiss_reason = \"by design\"\n"),
        advisory_row("F2", "F1"),
    ]);

    let out = repo.resolve(&[]);
    assert_eq!(out["resolved"][0]["outcome"], "suppressed", "{out}");
    repo.assert_merged("F2", "F1", "suppressed");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("dismissed"));
}

#[test]
fn advisory_duplicate_of_refuted_or_resolved_target_repeats_and_leaves_it() {
    for (status, extra) in [
        ("refuted", ""),
        (
            "resolved",
            "resolution = \"fixed\"\nresolved = 2026-10-02\n",
        ),
    ] {
        let repo = Repo::new(&[target("F1", status, extra), advisory_row("F2", "F1")]);

        let out = repo.resolve(&[]);
        assert_eq!(out["resolved"][0]["outcome"], "repeat", "{status}: {out}");
        repo.assert_merged("F2", "F1", "repeat");
        assert_eq!(repo.field("F1", "status").as_deref(), Some(status));
    }
}

#[test]
fn advisory_duplicate_of_unverified_target_waits_on_the_target() {
    let repo = Repo::new(&[target("F1", "unverified", ""), advisory_row("F2", "F1")]);

    let waiting = repo.resolve(&[]);
    assert_eq!(
        waiting["pending"][0]["reason"], "target F1 is unverified",
        "{waiting}"
    );
    repo.verdict("F1", "confirmed");
    let out = repo.resolve(&[]);
    repo.assert_merged("F2", "F1", "repeat");
    assert_eq!(out["resolved"][0]["target"], "F1", "{out}");
}

/// `F2` names `F3`, a row of the same run that itself names `F1`, so `F2`
/// can resolve only after `F3` has, whichever verdict landed first.
#[test]
fn same_run_target_resolves_first_regardless_of_verdict_order() {
    let findings = [
        target("F1", "open", ""),
        row("F2", "F3", ""),
        row("F3", "F1", ""),
    ];

    let early = Repo::new(&findings);
    early.verdict("F2", "confirmed");
    let first = early.resolve(&[]);
    assert_eq!(
        first["pending"][0]["reason"], "target F3 is unverified",
        "{first}"
    );
    early.verdict("F3", "refuted");
    early.resolve(&[]);

    let late = Repo::new(&findings);
    late.verdict("F3", "refuted");
    late.verdict("F2", "confirmed");
    let out = late.resolve(&[]);
    assert_eq!(out["pending"], serde_json::json!([]), "{out}");

    for repo in [&early, &late] {
        repo.assert_merged("F3", "F1", "contested");
        repo.assert_merged("F2", "F1", "repeat");
        assert_eq!(repo.strings("F1", "seen_in"), s(&["U1", "U2"]));
    }
    assert_eq!(
        early.findings(),
        late.findings(),
        "verdict order must not change the resolved findings"
    );
}

#[test]
fn wave_limits_resolution_to_its_cells() {
    let repo = Repo::new(&[
        target("F1", "open", ""),
        row("F2", "F1", ""),
        defect("F3", "U2", "C3", "unverified", "F1", ""),
    ]);
    repo.verdict("F2", "confirmed");
    repo.verdict("F3", "confirmed");

    repo.resolve(&["--wave", "2"]);
    assert_eq!(repo.field("F2", "status").as_deref(), Some("unverified"));
    repo.assert_merged("F3", "F1", "repeat");
}

/// Two current-run rows from different cells, each verified on its own, so
/// neither is still `unverified` when the pair is linked.
fn verified_pair(dup_verdict: &str) -> Repo {
    let repo = Repo::new(&[
        defect("F1", "U2", "C2", "unverified", "", ""),
        defect("F2", "U2", "C3", "unverified", "", ""),
    ]);
    repo.verdict("F1", "confirmed");
    repo.verdict("F2", dup_verdict);
    repo
}

#[test]
fn resolve_same_as_merges_a_verified_pair() {
    let repo = verified_pair("confirmed");
    assert_eq!(repo.field("F2", "status").as_deref(), Some("open"));

    let out = repo.resolve(&["--same-as", "F2=F1"]);
    assert_eq!(
        out["linked"],
        serde_json::json!([{"finding": "F2", "same_as": "F1"}]),
        "{out}"
    );
    assert_eq!(out["resolved"][0]["outcome"], "repeat", "{out}");
    repo.assert_merged("F2", "F1", "repeat");
    assert_eq!(repo.field("F2", "same_as").as_deref(), Some("F1"));
    assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
    assert_eq!(repo.strings("F1", "seen_in"), s(&["U2"]));

    let after = repo.raw();
    let again = repo.resolve(&["--same-as", "F2=F1"]);
    assert_eq!(again["unchanged"], true, "{again}");
    assert_eq!(repo.raw(), after, "relinking a merged pair writes nothing");
}

#[test]
fn resolve_same_as_marks_differing_verdicts_contested() {
    let repo = verified_pair("refuted");
    assert_eq!(repo.field("F2", "status").as_deref(), Some("refuted"));

    let out = repo.resolve(&["--same-as", "F2=F1"]);
    assert_eq!(out["resolved"][0]["outcome"], "contested", "{out}");
    repo.assert_merged("F2", "F1", "contested");
    assert_eq!(repo.field("F1", "status").as_deref(), Some("open"));
    assert_eq!(
        repo.verdicts_on("F1"),
        vec![
            ("verifier".to_string(), "confirmed".to_string()),
            ("verifier".to_string(), "refuted".to_string()),
        ],
        "the target keeps its own verdict and gains the refuting one"
    );
}

#[test]
fn resolve_same_as_refuses_a_cycle() {
    let repo = Repo::new(&[
        defect("F1", "U2", "C2", "unverified", "F2", ""),
        defect("F2", "U2", "C3", "unverified", "", ""),
        defect("F3", "U2", "C3", "unverified", "", ""),
    ]);
    repo.verdict("F2", "confirmed");
    repo.verdict("F3", "confirmed");
    let before = repo.raw();

    let stored = repo.resolve_refused(&["--same-as", "F2=F1"]);
    assert!(stored.contains("cycle"), "{stored}");
    let in_call = repo.resolve_refused(&["--same-as", "F3=F2", "--same-as", "F2=F3"]);
    assert!(in_call.contains("cycle"), "{in_call}");
    let itself = repo.resolve_refused(&["--same-as", "F3=F3"]);
    assert!(itself.contains("itself"), "{itself}");
    assert_eq!(repo.raw(), before, "a refused link writes nothing");
}

#[test]
fn resolve_same_as_refusals_name_their_reason_and_write_nothing() {
    let repo = Repo::new(&[
        defect("F1", "U2", "C2", "unverified", "", ""),
        defect("F2", "U2", "C3", "unverified", "", ""),
        defect("F3", "U2", "C3", "unverified", "", ""),
        target("F4", "open", ""),
        defect("F5", "U2", "C2", "superseded", "", ""),
        defect("F6", "U2", "C2", "unverified", "", "")
            .replace("family = \"code\"", "family = \"perf\""),
        defect(
            "F7",
            "U2",
            "C2",
            "merged",
            "",
            "merged_into = \"F1\"\noutcome = \"repeat\"\n",
        ),
        defect("F8", "U2", "C2", "unverified", "F1", ""),
        defect(
            "F9",
            "U2",
            "C2",
            "parked",
            "",
            "park_reason = \"waits on the v3 store\"\n",
        ),
    ]);
    let before = repo.raw();
    let cases: &[(&[&str], &str)] = &[
        (&["--same-as", "F2"], "is not DUP=TARGET"),
        (&["--same-as", "F2=F99"], "no finding F99 in this store"),
        (&["--same-as", "F2=F4"], "F4 is from run U1, not U2"),
        (&["--same-as", "F2=F5"], "F5 is superseded"),
        (&["--same-as", "F2=F6"], "a pair shares its family"),
        (&["--same-as", "F7=F2"], "F7 is already merged into F1"),
        (&["--same-as", "F8=F2"], "F8 already names F1 in `same_as`"),
        (
            &["--same-as", "F9=F1"],
            "F9 is parked; only an unverified, open or refuted row can be linked",
        ),
        (
            &["--same-as", "F2=F1", "--same-as", "F2=F3"],
            "F2 is linked to both F1 and F3",
        ),
    ];
    for (args, reason) in cases {
        let stderr = repo.resolve_refused(args);
        assert!(
            stderr.contains(reason),
            "{args:?} names {reason:?}: {stderr}"
        );
        assert_eq!(repo.raw(), before, "{args:?} writes nothing");
    }
}

/// `F2` is linked to `F1`, which awaits its own verdict, so `F3`, naming
/// `F2`, waits on `F2`'s `same_as` in turn.
#[test]
fn resolve_same_as_target_awaiting_its_own_same_as_stays_pending() {
    let repo = Repo::new(&[
        defect("F1", "U2", "C2", "unverified", "", ""),
        defect("F2", "U2", "C3", "unverified", "", ""),
        defect("F3", "U2", "C3", "unverified", "F2", ""),
    ]);
    repo.verdict("F2", "confirmed");
    repo.verdict("F3", "confirmed");

    let out = repo.resolve(&["--same-as", "F2=F1"]);
    let pending = out["pending"].as_array().unwrap();
    let reason = |id: &str| {
        pending
            .iter()
            .find(|p| p["finding"] == id)
            .unwrap_or_else(|| panic!("{id} is pending: {out}"))["reason"]
            .clone()
    };
    assert_eq!(reason("F2"), "target F1 is unverified", "{out}");
    assert_eq!(reason("F3"), "target F2 awaits its own `same_as`", "{out}");
    assert_eq!(out["resolved"], serde_json::json!([]), "{out}");
}

#[test]
fn resolve_same_as_pair_resolves_outside_the_wave() {
    let repo = verified_pair("confirmed");
    let out = repo.resolve(&["--wave", "1", "--same-as", "F2=F1"]);
    assert_eq!(
        out["resolved"][0]["finding"], "F2",
        "the duplicate's cell is in wave 2: {out}"
    );
    repo.assert_merged("F2", "F1", "repeat");
}

#[test]
fn resolve_is_idempotent() {
    let repo = Repo::new(&[
        target("F1", "unverified", ""),
        row("F2", "F1", ""),
        row("F3", "F1", ""),
    ]);
    repo.verdict("F1", "confirmed");
    repo.verdict("F2", "refuted");
    repo.verdict("F3", "confirmed");

    let first = repo.resolve(&[]);
    assert_eq!(first["unchanged"], false, "{first}");
    let after_first = repo.raw();

    let second = repo.resolve(&[]);
    assert_eq!(second["unchanged"], true, "{second}");
    assert_eq!(second["resolved"], serde_json::json!([]), "{second}");
    assert_eq!(
        repo.raw(),
        after_first,
        "a second resolve must not rewrite the store"
    );
    assert_eq!(repo.verdicts_on("F1").len(), 2);
}
