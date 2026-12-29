//! Black-box coverage for `plan surface set`, `list` and `remove`: a surface
//! survives a write and a read, a milestone holds surfaces or capture states
//! but never both, and a store holding neither key keeps its bytes.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use tomlctl::layout::LENS_SKILL_DIR;

use crate::common;
use common::{
    TASKS_SLUG, cli, git_command, parse_json_error_envelope, sandbox, seed_tasks, stdout_json,
};

const ROW: &str = r#"
[[items]]
id = 1
ref = "build-it"
title = "Build it"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/a.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

/// Two milestones, the second holding every capture key.
const STORE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the library"

[[milestones]]
id = "B"
rationale = "the cart"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""
ui_states = ["empty-cart"]
ui_controls = ["clipped-label"]
ui = true

[milestones.ui_describe]
clipped-label = "the cart, at /cart"
empty-cart = "the cart with no items, at /cart"
"#;

fn seed(root: &Path, toml: &str) -> PathBuf {
    let store = seed_tasks(root, toml);
    fs::write(store.with_file_name("plan.toml"), "").unwrap();
    store
}

fn seeded(root: &Path) -> PathBuf {
    seed(root, &format!("{STORE}{ROW}"))
}

fn read(store: &Path) -> String {
    fs::read_to_string(store).unwrap()
}

fn doc(store: &Path) -> toml::Value {
    toml::from_str(&read(store)).unwrap()
}

fn plan(root: &Path, args: &[&str], stdin: &str) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json", "plan"])
        .args(args)
        .args(["--slug", TASKS_SLUG])
        .write_stdin(stdin.to_string())
        .assert()
}

fn set(root: &Path, rows: &[Value]) -> assert_cmd::assert::Assert {
    set_with(root, rows, &[])
}

fn set_with(root: &Path, rows: &[Value], more: &[&str]) -> assert_cmd::assert::Assert {
    let lines: Vec<String> = rows.iter().map(Value::to_string).collect();
    let mut args = vec!["surface", "set", "--ndjson", "-"];
    args.extend(more);
    plan(root, &args, &lines.join("\n"))
}

fn message(assert: assert_cmd::assert::Assert) -> String {
    let out = assert.failure().code(1);
    let envelope = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    envelope["message"].as_str().unwrap().to_string()
}

fn list(root: &Path) -> Value {
    stdout_json(&plan(root, &["surface", "list"], "").success())
}

fn library() -> Value {
    json!({
        "milestone": "A",
        "id": "library",
        "job": "find one book among many and open it",
        "replaces": true,
        "paths": ["web/src/library/**"],
        "direction": "docs/library-shelf.png",
        "patch": ".implement-runs/x/changes.patch",
        "passages": ["Tables", "Empty lists"],
        "states": [
            {"name": "library-02", "shows": "four hundred books", "size": "1280x800", "theme": "light", "must_fit": true},
            {"name": "library-02", "shows": "four hundred books", "theme": "dark"},
        ],
        "must_haves": [{"text": "the title stays readable at every width", "by": "user"}],
        "parts": [{"use": "choose a filter", "part": "SegmentedControl", "how": "reused", "why": "named for this use"}],
    })
}

fn minimal(milestone: &str, id: &str, state: &str) -> Value {
    json!({
        "milestone": milestone, "id": id, "job": "do it",
        "states": [{"name": state, "shows": "it"}],
    })
}

#[test]
fn a_surface_survives_a_write_and_a_read() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);

    let printed =
        stdout_json(&set(&root, &[library(), minimal("A", "detail", "detail-01")]).success());
    assert_eq!(
        printed,
        json!({"ok": true, "surfaces": [
            {"milestone": "A", "id": "library", "created": true},
            {"milestone": "A", "id": "detail", "created": true},
        ]})
    );
    assert_eq!(
        list(&root),
        json!([library(), minimal("A", "detail", "detail-01")])
    );
    let stored = doc(&store);
    assert_eq!(stored["schema_version"].as_integer(), Some(8));
    assert_eq!(
        stored["milestones"][0]["surfaces"][0]["states"][0]["must_fit"].as_bool(),
        Some(true)
    );

    let before = read(&store);
    cli(&root)
        .args(["tasks", "update", "1", "--slug", TASKS_SLUG])
        .args(["--status", "done"])
        .assert()
        .success();
    let today = doc(&store)["last_updated"].to_string();
    assert_eq!(
        read(&store),
        before
            .replacen("status = \"pending\"", "status = \"done\"", 1)
            .replacen(
                &format!(
                    "last_updated = {}",
                    toml::from_str::<toml::Value>(&before).unwrap()["last_updated"]
                ),
                &format!("last_updated = {today}"),
                1
            ),
        "another verb's write keeps every surface as stored"
    );
}

#[test]
fn set_replaces_a_stored_surface_whole_and_keeps_its_place() {
    let (_tmp, root) = sandbox();
    seeded(&root);
    set(&root, &[library(), minimal("A", "detail", "detail-01")]).success();

    let printed = stdout_json(&set(&root, &[minimal("A", "library", "library-02")]).success());
    assert_eq!(printed["surfaces"][0]["created"], json!(false));
    assert_eq!(
        list(&root),
        json!([
            minimal("A", "library", "library-02"),
            minimal("A", "detail", "detail-01")
        ])
    );
}

/// The capture keys are written back as they were stored, byte for byte, and
/// no surface key appears.
#[test]
fn a_store_with_capture_states_keeps_its_bytes() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);
    let before = read(&store);
    cli(&root)
        .args(["tasks", "update", "1", "--slug", TASKS_SLUG])
        .args(["--status", "in-progress"])
        .assert()
        .success();
    let today = doc(&store)["last_updated"].to_string();
    assert_eq!(
        read(&store),
        before
            .replacen("status = \"pending\"", "status = \"in-progress\"", 1)
            .replacen("2026-09-07", &today, 1)
    );
}

#[test]
fn a_milestone_cannot_hold_both_kinds() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);

    let before = read(&store);
    let refused = message(set(&root, &[library(), minimal("B", "cart", "cart-01")]));
    assert!(refused.contains("holds capture states"), "{refused}");
    assert!(refused.contains("--clear-ui"), "{refused}");
    assert_eq!(read(&store), before, "a refused batch writes nothing");

    set(&root, &[library()]).success();
    let before = read(&store);
    for flags in [
        ["--ui-state", "library-02"],
        ["--ui-control", "clipped"],
        ["--ui-describe", "library-02 :: the library"],
    ] {
        let mut args = vec!["milestone", "update", "--id", "A"];
        args.extend(flags);
        let refused = message(plan(&root, &args, ""));
        assert!(refused.contains("holds surfaces"), "{flags:?}: {refused}");
    }
    assert_eq!(read(&store), before);

    plan(
        &root,
        &["milestone", "update", "--id", "B", "--clear-ui"],
        "",
    )
    .success();
    set(&root, &[minimal("B", "cart", "cart-01")]).success();
    plan(
        &root,
        &["surface", "remove", "library", "--milestone", "A"],
        "",
    )
    .success();
    plan(
        &root,
        &[
            "milestone",
            "update",
            "--id",
            "A",
            "--ui-state",
            "library-02",
        ],
        "",
    )
    .success();
}

#[test]
fn a_state_is_listed_once_per_theme_on_one_surface() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);
    set(&root, &[library()]).success();
    let before = read(&store);

    let shared = message(set(&root, &[minimal("A", "detail", "library-02")]));
    assert!(shared.contains("belongs to one surface"), "{shared}");

    let mut twice = library();
    twice["states"][1]["theme"] = json!("light");
    let twice = message(set(&root, &[twice]));
    assert!(twice.contains("twice in theme `light`"), "{twice}");
    assert_eq!(read(&store), before);

    set(
        &root,
        &[
            json!({"milestone": "A", "id": "library", "job": "moved"}),
            minimal("A", "detail", "library-02"),
        ],
    )
    .success();
}

#[test]
fn id_ending_like_a_round_is_refused_only_beside_the_shorter_name() {
    for id in ["cart-change", "cart-after"] {
        let short = minimal("A", "cart", "cart-01");
        let long = minimal("A", id, "cart-02");
        let assert_refused = |refused: String| {
            for want in ["`cart`", &format!("`{id}`"), "critic's notes"] {
                assert!(refused.contains(want), "{want}: {refused}");
            }
        };
        for (first, second) in [(&short, &long), (&long, &short)] {
            let (_tmp, root) = sandbox();
            let store = seeded(&root);
            set(&root, std::slice::from_ref(first)).success();
            let before = read(&store);
            assert_refused(message(set(&root, std::slice::from_ref(second))));
            assert_eq!(read(&store), before);
        }
        let (_tmp, root) = sandbox();
        let store = seeded(&root);
        let before = read(&store);
        assert_refused(message(set(&root, &[short, long])));
        assert_eq!(read(&store), before);
    }
}

#[test]
fn id_sharing_its_notes_with_another_milestones_surface_is_refused() {
    for (first, second) in [
        (("A", "x-list"), ("A-x", "list")),
        (("A", "x"), ("A-x", "change")),
        (("A-x", "after"), ("A", "x")),
    ] {
        let (_tmp, root) = sandbox();
        let more = "\n[[milestones]]\nid = \"A-x\"\nrationale = \"later\"\n";
        let store = seed(&root, &format!("{STORE}{more}{ROW}"));
        let first = minimal(first.0, first.1, "one-01");
        let second = minimal(second.0, second.1, "two-01");
        set(&root, std::slice::from_ref(&first)).success();
        let before = read(&store);
        let refused = message(set(&root, std::slice::from_ref(&second)));
        for row in [&first, &second] {
            for key in ["milestone", "id"] {
                let want = format!("`{}`", row[key].as_str().unwrap());
                assert!(refused.contains(&want), "{want}: {refused}");
            }
        }
        assert!(refused.contains("critic's notes"), "{refused}");
        assert_eq!(read(&store), before);
        // Written again, a surface does not clash with itself.
        set(&root, &[first]).success();
    }
}

#[test]
fn id_holding_a_round_word_elsewhere_is_taken() {
    let (_tmp, root) = sandbox();
    seeded(&root);
    let rows = [
        "change",
        "after",
        "change-list",
        "cart-after-sale",
        "exchange",
    ]
    .map(|id| minimal("A", id, &format!("{id}-01")));
    set(&root, &rows).success();
    assert_eq!(list(&root), json!(rows));
}

#[test]
fn a_malformed_surface_is_refused_naming_its_line() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);
    let before = read(&store);
    let with = |key: &str, value: Value| {
        let mut row = library();
        row[key] = value;
        row
    };
    for (row, want) in [
        (with("milestone", Value::Null), "needs its `milestone`"),
        (with("milestone", json!("Z")), "no milestone `Z`"),
        (with("id", json!("Library")), "not a surface id"),
        (with("job", json!(" ")), "needs a `job`"),
        (
            with("must_have", json!([])),
            "a surface: unknown key `must_have`",
        ),
        (with("replaces", json!("yes")), "replaces is not a boolean"),
        (with("paths", json!(["../x"])), "not a repo-relative path"),
        (
            with("direction", json!("/x.png")),
            "not a repo-relative path",
        ),
        (
            with("states", json!([{"name": "a+dark", "shows": "x"}])),
            "not a state name",
        ),
        (with("states", json!([{"name": "a"}])), "`shows`"),
        (
            with(
                "states",
                json!([{"name": "a", "shows": "x", "size": "1280"}]),
            ),
            "<width>x<height>",
        ),
        (
            with(
                "states",
                json!([{"name": "a", "shows": "x", "theme": "a/b"}]),
            ),
            "the theme of state `a`",
        ),
        (
            with(
                "states",
                json!([{"name": "a", "shows": "x", "mustfit": true, "wide": 1}]),
            ),
            "a `states` entry: unknown keys `mustfit`, `wide`",
        ),
        (
            with("must_haves", json!([{"text": "x", "by": "critic"}])),
            "expected one of user, drafter",
        ),
        (
            with("parts", json!([{"use": "x", "part": "Y", "how": "copied"}])),
            "expected one of reused, extended, new",
        ),
    ] {
        let refused = message(set(&root, &[minimal("A", "detail", "detail-01"), row]));
        assert!(refused.contains(want), "{want}: {refused}");
        assert!(refused.starts_with("line 2: "), "{refused}");
    }
    let doubled = message(set(&root, &[library(), library()]));
    assert!(doubled.contains("given twice"), "{doubled}");
    assert_eq!(read(&store), before);
}

#[test]
fn an_audited_store_needs_a_reason_and_records_each_change() {
    let (_tmp, root) = sandbox();
    let store = seed(
        &root,
        &format!("{STORE}{ROW}").replacen("\n\n", "\naudit = true\n\n", 1),
    );
    assert!(message(set(&root, &[library()])).contains("--reason"));

    set_with(&root, &[library()], &["--reason", "the draft"]).success();
    set_with(&root, &[library()], &["--reason", "the same again"]).success();
    let remove = ["surface", "remove", "library", "--milestone", "A"];
    assert!(message(plan(&root, &remove, "")).contains("--reason"));
    let mut reasoned = remove.to_vec();
    reasoned.extend(["--reason", "not wanted"]);
    plan(&root, &reasoned, "").success();

    let stored = doc(&store);
    let changes = stored["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2, "an unchanged surface leaves no row");
    let mut bare = library();
    bare.as_object_mut().unwrap().remove("milestone");
    let texts = |row: &toml::Value| -> Vec<String> {
        ["ref", "field", "old", "new", "reason"]
            .iter()
            .map(|key| row[*key].as_str().unwrap().to_string())
            .collect()
    };
    let full = texts(&changes[0]);
    assert_eq!(full[..3], ["milestone:A", "surfaces", "[]"]);
    assert_eq!(
        serde_json::from_str::<Value>(&full[3]).unwrap(),
        json!([bare])
    );
    assert_eq!(full[4], "the draft");
    assert_eq!(texts(&changes[1])[3..], ["[]", "not wanted"]);
}

#[test]
fn list_narrows_to_a_milestone_and_remove_refuses_an_unknown_surface() {
    let (_tmp, root) = sandbox();
    let store = seed(
        &root,
        &format!(
            "schema_version = 8\n\n[[milestones]]\nid = \"A\"\nrationale = \"a\"\n\n\
             [[milestones]]\nid = \"B\"\nrationale = \"b\"\n{ROW}"
        ),
    );
    set(
        &root,
        &[minimal("A", "one", "one-01"), minimal("B", "two", "two-01")],
    )
    .success();
    let only = plan(&root, &["surface", "list", "--milestone", "B"], "").success();
    assert_eq!(stdout_json(&only), json!([minimal("B", "two", "two-01")]));
    message(plan(&root, &["surface", "list", "--milestone", "Z"], ""));

    let before = read(&store);
    let unknown = message(plan(
        &root,
        &["surface", "remove", "one,two", "--milestone", "A"],
        "",
    ));
    assert!(unknown.contains("no surface `two`"), "{unknown}");
    assert_eq!(read(&store), before);
}

#[test]
fn set_and_remove_refuse_a_dropped_milestone() {
    let (_tmp, root) = sandbox();
    let store = seed(
        &root,
        &format!(
            "schema_version = 8\n\n[[milestones]]\nid = \"A\"\nrationale = \"a\"\n\n\
             [[milestones]]\nid = \"B\"\nrationale = \"b\"\nelaboration = \"dropped\"\n\
             drop_reason = \"not needed\"\nui = true\n\n\
             [[milestones.surfaces]]\nid = \"cart\"\njob = \"pay\"\n\
             states = [{{ name = \"cart-01\", shows = \"it\" }}]\n{ROW}"
        ),
    );
    let before = read(&store);
    for refused in [
        message(set(&root, &[minimal("B", "cart", "cart-02")])),
        message(plan(
            &root,
            &["surface", "remove", "cart", "--milestone", "B"],
            "",
        )),
    ] {
        assert!(refused.contains("was dropped"), "{refused}");
    }
    assert_eq!(read(&store), before);
}

#[test]
fn a_row_names_the_surface_it_builds() {
    let (_tmp, root) = sandbox();
    let store = seeded(&root);
    let update = |spec: Value| {
        cli(&root)
            .args(["tasks", "update", "--slug", TASKS_SLUG, "--ndjson", "-"])
            .write_stdin(json!({"id": 1, "spec": spec}).to_string())
            .assert()
            .success()
    };
    let shown = || {
        let out = cli(&root)
            .args(["tasks", "show", "1", "--slug", TASKS_SLUG, "--with", "spec"])
            .assert()
            .success();
        stdout_json(&out)["spec"].clone()
    };
    update(json!({"outcome": "it is built"}));
    assert!(shown().get("surface").is_none(), "{}", shown());

    let moved = stdout_json(&update(json!({"surface": "library"})));
    assert_eq!(moved["changed"], json!(["spec.surface"]));
    assert_eq!(shown()["surface"], json!("library"));
    assert_eq!(doc(&store)["specs"][0]["surface"].as_str(), Some("library"));
    let echoed = stdout_json(&update(shown()));
    assert_eq!(echoed["changed"], json!([]));

    update(json!({"surface": ""}));
    assert!(!read(&store).contains("surface"), "{}", read(&store));
}

/// A surface changed after a plan review shows in the review delta. The
/// milestone holding none adds nothing to it.
#[test]
fn a_surface_changed_after_the_review_is_in_the_review_delta() {
    let (_tmp, root) = sandbox();
    seeded(&root);
    let git = |args: &[&str]| {
        let out = git_command(&root)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["add", "-f", "."]);
    git(&["commit", "-q", "-m", "plan"]);
    let catalogue = tempfile::tempdir().unwrap();
    let lenses = catalogue.path().join(LENS_SKILL_DIR);
    fs::create_dir_all(&lenses).unwrap();
    fs::write(
        lenses.join("vocabulary.toml"),
        "[routing]\nexecutable = [\"**/*.rs\"]\n",
    )
    .unwrap();
    let review = |args: &[&str]| {
        let out = cli(&root)
            .args(["review", "run"])
            .args(args)
            .args(["--slug", TASKS_SLUG])
            .assert()
            .success();
        stdout_json(&out)
    };
    let started = review(&[
        "start",
        "--command",
        "review-plan",
        "--family",
        "plan",
        "--depth",
        "quick",
        "--base",
        "HEAD",
        "--builtin",
        lenses.to_str().unwrap(),
    ]);
    let run = started["run"].as_str().unwrap();
    review(&["finish", run, "--incomplete", "a fixture run with no cells"]);
    let delta = || stdout_json(&plan(&root, &["stage"], "").success())["review_delta"].clone();
    assert_eq!(delta(), json!([]));

    set(&root, &[library()]).success();
    assert_eq!(delta(), json!(["milestone:A.surfaces"]));
}
