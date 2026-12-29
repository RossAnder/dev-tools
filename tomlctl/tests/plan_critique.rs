//! Black-box coverage for `plan critique`: how a round is laid out for a critic
//! who may not know which candidate is new, what its notes may block, and how a
//! run over the stored test pairs is counted.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, flow_dir, parse_json_error_envelope, sandbox,
    seed_tasks, stdout_json,
};

const SURFACE: &str = ".implement-runs/fixture-tasks-flow/ui/M/library";
const NOTES: &str = "docs/flows/fixture-tasks-flow/notes/run";

const DOCUMENT: &str = "Written by hand, and never by a tool.\n\n\
    ## Look\nCards hold one thing each.\n\n\
    ## Layout\n\n**Nothing scrolls sideways.** The page is as wide as its window.\n\n\
    ## Charts\nEvery axis starts at zero.\n";

const FAULTY: &str = r#"[{"kind":"overlap","locator":"nav > a","detail":"8x4 px"}]"#;

fn write_under(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

struct Rig {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

/// What a critic says of every reading it is given, the candidates by name.
#[derive(Default, Clone, Copy)]
struct Say<'a> {
    /// Best first; `none` ahead of the names is no difference.
    order: &'a [&'a str],
    /// A state's own order, where it is not the whole's.
    states: &'a [(&'a str, &'a [&'a str])],
    dull: &'a [&'a str],
    /// Further TOML, where `{build}` stands for the letter of `build`. Only the
    /// readings that show every candidate it names get it.
    extra: &'a str,
}

const BUILD_FIRST: Say<'static> = Say {
    order: &["build", "previous", "before"],
    states: &[],
    dull: &[],
    extra: "",
};

impl Rig {
    /// The surface `library`, which replaces a screen, with two states.
    fn new(grade: &str) -> Self {
        Self::with(grade, true, Self::two_states())
    }

    fn two_states() -> Value {
        json!([{ "name": "s1", "shows": "no books" }, { "name": "s2", "shows": "many" }])
    }

    fn with(grade: &str, replaces: bool, states: Value) -> Self {
        let (dir, root) = sandbox();
        let surface = json!({
            "id": "library",
            "job": "find one book",
            "replaces": replaces,
            "paths": ["web/library/**"],
            "states": states,
            "must_haves": [
                { "text": "the title stays readable", "by": "user" },
                { "text": "a count of the books", "by": "drafter" },
            ],
        });
        let store = json!({
            "schema_version": TASKS_SCHEMA_VERSION,
            "last_updated": "2026-11-05",
            "milestones": [{ "id": "M", "surfaces": [surface] }],
        });
        let store: toml::Value = serde_json::from_value(store).unwrap();
        seed_tasks(&root, &toml::to_string(&store).unwrap());
        let rig = Self { _dir: dir, root };
        rig.write("docs/DESIGN.md", DOCUMENT);
        rig.write(
            ".claude/design.toml",
            &format!(
                "document = \"docs/DESIGN.md\"\ngrade = \"{grade}\"\ngraded_on = 2026-01-31\n\
                 reason = \"r\"\nfirm = [\"Nothing scrolls sideways\"]\n\n\
                 [[area]]\nname = \"charts\"\ngrade = \"placeholder\"\nreason = \"open\"\n\
                 passages = [\"Charts\"]\n"
            ),
        );
        rig
    }

    fn write(&self, path: &str, text: &str) {
        write_under(&self.root, path, text);
    }

    fn has(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    /// A capture of the surface: each state with its text, and the entries
    /// measured in it.
    fn capture(&self, folder: &str, states: &[(&str, &str, &str)]) {
        let mut measured = serde_json::Map::new();
        for (state, text, breaks) in states {
            self.write(
                &format!("{SURFACE}/{folder}/{state}.txt"),
                &format!("{text}\n"),
            );
            let breaks = if breaks.is_empty() { "[]" } else { breaks };
            measured.insert(state.to_string(), serde_json::from_str(breaks).unwrap());
        }
        let measured = Value::Object(measured).to_string();
        self.write(&format!("{SURFACE}/{folder}/geometry.json"), &measured);
    }

    /// `before/` and round 1, both whole and clean.
    fn first_round(&self) {
        self.capture("before", &[("s1", "old 1", ""), ("s2", "old 2", "")]);
        self.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    }

    fn run(&self, verb: &str, round: &str, more: &[&str]) -> assert_cmd::assert::Assert {
        cli(&self.root)
            .args(["--error-format", "json", "plan", "critique", verb])
            .args(["--slug", TASKS_SLUG, "--milestone", "M"])
            .args(["--surface", "library", "--round", round])
            .args(more)
            .assert()
    }

    fn open(&self, round: &str) -> Value {
        stdout_json(&self.run("open", round, &[]).success())
    }

    fn read(&self, round: &str) -> Value {
        stdout_json(&self.run("read", round, &[]).success())
    }

    fn refusal(&self, verb: &str, round: &str) -> String {
        let refused = self.run(verb, round, &[]).failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        let envelope = parse_json_error_envelope(&stderr);
        envelope["message"].as_str().unwrap().to_string()
    }

    fn key(&self, round: &str) -> toml::Value {
        let path = self.root.join(format!("{SURFACE}/round-{round}/key.toml"));
        toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn letters(&self, round: &str, reading: usize) -> BTreeMap<String, String> {
        let key = self.key(round);
        let letters = key["reading"][reading - 1]["letters"].as_table().unwrap();
        letters
            .iter()
            .map(|(letter, name)| (name.as_str().unwrap().to_string(), letter.clone()))
            .collect()
    }

    fn note_path(round: &str, reading: usize) -> String {
        format!("{NOTES}/ui-M-library-{round}-{reading}.md")
    }

    fn note(&self, round: &str, reading: usize, say: Say<'_>) {
        let key = self.key(round);
        let states: Vec<String> = key["reading"][reading - 1]["states"]
            .as_array()
            .unwrap()
            .iter()
            .map(|state| state.as_str().unwrap().to_string())
            .collect();
        let text = note_text(&self.letters(round, reading), &states, say);
        self.write(&Self::note_path(round, reading), &text);
    }

    /// Opens the round, notes `say` on every reading of it, and reads it.
    fn judge(&self, round: &str, say: Say<'_>) -> Value {
        let opened = self.open(round);
        for reading in 1..=opened["readings"].as_array().unwrap().len() {
            self.note(round, reading, say);
        }
        self.read(round)
    }

    fn asked_for_changes(&self, times: usize) {
        self.answered(&vec!["change"; times]);
    }

    /// One look for each of `answers`, none of which lands the surface.
    fn answered(&self, answers: &[&str]) {
        let mut text = "schema_version = 11\n".to_string();
        for answer in answers {
            text.push_str(&format!(
                "\n[[look]]\nmilestone = \"M\"\nat = 2026-11-06T12:30:00Z\nanswer = \"change\"\n\
                 why = \"w\"\nsurfaces = [{{ id = \"library\", answer = \"{answer}\" }}]\n"
            ));
        }
        fs::write(flow_dir(&self.root, TASKS_SLUG).join("plan.toml"), text).unwrap();
    }
}

fn note_text(letters: &BTreeMap<String, String>, states: &[String], say: Say<'_>) -> String {
    let preference = |order: &[&str]| {
        let shown: Vec<&String> = order.iter().filter_map(|name| letters.get(*name)).collect();
        let better = match order.first() {
            Some(&"none") => "none",
            _ => shown[0].as_str(),
        };
        format!("better = \"{better}\"\norder = {shown:?}\n")
    };
    let mut block = preference(say.order);
    for (name, letter) in letters {
        let dull = say.dull.contains(&name.as_str());
        let bolder = if dull {
            "build it around the shelf"
        } else {
            ""
        };
        block.push_str(&format!(
            "\n[[candidate]]\nletter = \"{letter}\"\ndull = {dull}\nparticular = \"none\"\n\
             bolder = \"{bolder}\"\n"
        ));
    }
    for state in states {
        let own = say.states.iter().find(|(name, _)| name == state);
        let order = own.map_or(say.order, |(_, order)| order);
        block.push_str(&format!(
            "\n[[state]]\nname = \"{state}\"\n{}why = \"w\"\n",
            preference(order)
        ));
    }
    let mut extra = say.extra.to_string();
    for (name, letter) in letters {
        extra = extra.replace(&format!("{{{name}}}"), letter);
    }
    if !extra.contains('{') {
        block.push_str(&extra);
    }
    format!("It reads well.\n\n```toml ui-critique\n{block}```\n\nWhy.\n")
}

fn blocker(state: &str, kind: &str, evidence: &str) -> String {
    let key = match kind {
        "break" => "locator",
        "rule" => "quote",
        _ => "text",
    };
    format!(
        "\n[[blocker]]\ncandidate = \"{{build}}\"\nstate = \"{state}\"\nkind = \"{kind}\"\n\
         {key} = \"{evidence}\"\ndetail = \"d\"\n"
    )
}

fn column(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry[key].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn read_refuses_what_is_no_break_rule_or_must_have() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = [
        blocker("s1", "rule", "Every button is round."),
        blocker("s1", "rule", "Cards"),
        blocker("s1", "break", "main > h1"),
        blocker("s1", "must-have", "a count of the books"),
        blocker("s1", "must-have", "a dark theme"),
        blocker("s1", "dull", "the page has no centre"),
        blocker("s9", "must-have", "the title stays readable"),
        blocker("s2", "must-have", "The title stays  readable"),
        blocker("s2", "rule", "Cards hold one thing each."),
    ]
    .concat();
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(column(&out["blockers"], "kind"), ["must-have", "rule"]);
    assert_eq!(
        out["blockers"][0]["by"],
        json!(["reading-1", "reading-2"]),
        "{out}"
    );
    // Seven from each of the two readings.
    assert_eq!(out["refused"].as_array().unwrap().len(), 14, "{out}");
    assert!(
        out["refused"]
            .as_array()
            .unwrap()
            .iter()
            .all(|refused| !refused["reason"].as_str().unwrap().is_empty())
    );
    assert_eq!(out["next"], json!("fix"));
    let saved = fs::read_to_string(rig.root.join(format!("{SURFACE}/round-1/critique.json")));
    let saved: Value = serde_json::from_str(&saved.unwrap()).unwrap();
    assert_eq!(saved, out);
}

#[test]
fn read_tells_evidence_from_a_break() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.write(
        &format!("{SURFACE}/round-1/capture.json"),
        &json!({
            "s1": {
                "size": [5, 1],
                "alignment": [{ "locator": "h1", "detail": "2 px" }],
                "covered": [{ "locator": "footer", "detail": "over a row" }],
            },
            "s2": { "size": [5, 1] },
        })
        .to_string(),
    );
    let extra = blocker("s1", "break", "h1") + &blocker("s1", "break", "footer");
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(column(&out["blockers"], "evidence"), ["footer"]);
    let reason = out["refused"][0]["reason"].as_str().unwrap();
    assert!(reason.contains("alignment"), "{reason}");
}

#[test]
fn state_that_must_fit_blocks_by_its_captured_name() {
    let states = json!([
        { "name": "s1", "shows": "many", "theme": "light", "must_fit": true },
        { "name": "s1", "shows": "many", "theme": "dark" },
    ]);
    let rig = Rig::with("settled", true, states);
    rig.write(
        ".claude/ui-capture.toml",
        "themes = [\"light\", \"dark\"]\n",
    );
    rig.capture("before", &[("s1", "old 1", ""), ("s1+dark", "old 2", "")]);
    rig.capture("round-1", &[("s1", "one 1", ""), ("s1+dark", "one 2", "")]);
    let over = json!({ "size": [5, 1], "content": [5, 3] });
    rig.write(
        &format!("{SURFACE}/round-1/capture.json"),
        &json!({ "s1": over, "s1+dark": over }).to_string(),
    );
    let extra = blocker("s1", "break", "did-not-fit") + &blocker("s1+dark", "break", "did-not-fit");
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    let shown = rig.key("1")["reading"][0]["states"].clone();
    assert_eq!(shown, toml::Value::from(vec!["s1", "s1+dark"]));
    assert_eq!(column(&out["blockers"], "state"), ["s1"]);
    assert_eq!(column(&out["blockers"], "evidence"), ["did-not-fit"]);
    // One from each of the two readings.
    assert_eq!(column(&out["refused"], "state"), ["s1+dark", "s1+dark"]);
}

#[test]
fn rule_quoted_with_other_case_or_marks_is_one_blocker() {
    let rig = Rig::new("settled");
    rig.first_round();
    let readings = rig.open("1")["readings"].as_array().unwrap().len();
    let whole = "Cards hold one thing each.";
    for (reading, quote) in [(1, whole), (2, "cards **hold** one thing each")] {
        // A part of the rule is a quote of its own.
        let extra = blocker("s1", "rule", quote) + &blocker("s1", "rule", "one thing");
        let say = Say {
            extra: &extra,
            ..BUILD_FIRST
        };
        rig.note("1", reading, say);
    }
    assert_eq!(readings, 2);
    let out = rig.read("1");
    assert_eq!(column(&out["blockers"], "evidence"), [whole, "one thing"]);
    for blocker in out["blockers"].as_array().unwrap() {
        assert_eq!(blocker["by"], json!(["reading-1", "reading-2"]));
    }
    assert_eq!(out["refused"], json!([]));
}

#[test]
fn rule_quoted_with_and_without_its_quote_marks_is_one_blocker() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.open("1");
    for (reading, quote) in [
        (1, "> Cards hold\\n> one thing each."),
        (2, "Cards hold one thing each."),
    ] {
        // One word stays one word behind a mark.
        let extra = blocker("s1", "rule", quote) + &blocker("s1", "rule", "> Cards");
        let say = Say {
            extra: &extra,
            ..BUILD_FIRST
        };
        rig.note("1", reading, say);
    }
    let out = rig.read("1");
    assert_eq!(
        column(&out["blockers"], "evidence"),
        ["Cards hold one thing each."]
    );
    assert_eq!(out["blockers"][0]["by"], json!(["reading-1", "reading-2"]));
    assert_eq!(column(&out["refused"], "evidence"), ["> Cards", "> Cards"]);
}

#[test]
fn rule_named_of_both_candidates_in_other_spellings_is_told_once() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = blocker("s1", "rule", "Cards hold one thing each.")
        + &blocker("s1", "rule", "cards hold one thing each").replace("build", "before");
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(column(&out["blockers"], "state"), ["s1"]);
    assert_eq!(out["refused"], json!([]));
}

#[test]
fn passage_the_declaration_misnames_is_refused_with_its_file() {
    const HOME: &str = ".claude/design.toml";
    for (held, wrong, key) in [
        ("firm = [\"Nothing", "firm = [\"Nowhere", "`firm`"),
        (
            "passages = [\"Charts",
            "passages = [\"Nowhere",
            "`passages` of area \"charts\"",
        ),
    ] {
        let rig = Rig::new("settled");
        rig.first_round();
        rig.judge("1", BUILD_FIRST);
        let home = fs::read_to_string(rig.root.join(HOME)).unwrap();
        assert!(home.contains(held), "{home}");
        rig.write(HOME, &home.replace(held, wrong));

        let refused = rig.run("read", "1", &[]).failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        let envelope = parse_json_error_envelope(&stderr);
        assert!(envelope["message"].as_str().unwrap().contains(key));
        assert!(envelope["file"].as_str().unwrap().ends_with("design.toml"));
    }
}

#[test]
fn read_refuses_a_key_whose_previous_is_no_round() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    rig.open("2");
    let path = format!("{SURFACE}/round-2/key.toml");
    let key = fs::read_to_string(rig.root.join(&path)).unwrap();
    assert!(key.contains("previous = \"1\""), "{key}");
    rig.write(
        &path,
        &key.replace("previous = \"1\"", "previous = \"one\""),
    );
    let message = rig.refusal("read", "2");
    assert!(message.contains("not the key of a round"), "{message}");
}

#[test]
fn read_refuses_a_blocker_named_on_the_other_candidate_alone() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = blocker("s1", "must-have", "the title stays readable").replace("build", "before");
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(out["blockers"], json!([]));
    assert_eq!(out["refused"][0]["candidate"], json!("before"));
    assert_eq!(out["next"], json!("done"));
}

#[test]
fn read_takes_a_split_pair_as_no_difference() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.open("1");
    rig.note("1", 1, BUILD_FIRST);
    rig.note(
        "1",
        2,
        Say {
            order: &["before", "build"],
            dull: &["build"],
            ..BUILD_FIRST
        },
    );
    let out = rig.read("1");
    assert_eq!(out["against"], json!("no-difference"));
    assert_eq!(column(&out["states"], "against"), ["no-difference"; 2]);
    assert_eq!(out["dull"], json!(false));
    assert_eq!(out["next"], json!("done"));
}

#[test]
fn read_asks_for_a_bolder_version_of_a_dull_or_worse_first_round() {
    for (order, dull) in [
        (&["build", "before"][..], &["build"][..]),
        (&["before", "build"], &[]),
    ] {
        let rig = Rig::new("settled");
        rig.first_round();
        // A blocker beside it is cleared in the same version.
        let extra = blocker("s1", "must-have", "the title stays readable");
        let say = Say {
            order,
            dull,
            extra: &extra,
            ..BUILD_FIRST
        };
        let out = rig.judge("1", say);
        assert_eq!(out["next"], json!("bolder"), "{out}");
        assert_eq!(out["dull"], json!(!dull.is_empty()));
        assert_eq!(out["blockers"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn read_keeps_the_first_round_when_the_second_is_worse() {
    for (order, keep) in [
        (&["previous", "build", "before"][..], "1"),
        (&["build", "previous", "before"], "2"),
        (&["none", "previous", "build", "before"], "2"),
    ] {
        let rig = Rig::new("settled");
        rig.first_round();
        rig.judge("1", BUILD_FIRST);
        rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
        let out = rig.judge(
            "2",
            Say {
                order,
                dull: &["build"],
                ..BUILD_FIRST
            },
        );
        assert_eq!(out["keep"], json!(keep), "{out}");
        assert_eq!(out["next"], json!("done"));
    }
}

#[test]
fn read_says_when_the_old_screen_was_not_compared() {
    let rig = Rig::new("settled");
    rig.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    let opened = rig.open("1");
    assert_eq!(opened["readings"].as_array().unwrap().len(), 1);
    rig.note("1", 1, BUILD_FIRST);
    let out = rig.read("1");
    assert_eq!(out["old_screen"], json!("not-compared"));
    assert_eq!(out["against"], json!(null));

    let new = Rig::with("settled", false, Rig::two_states());
    new.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    assert_eq!(new.judge("1", BUILD_FIRST)["old_screen"], json!("none"));
}

#[test]
fn read_prints_what_was_said_of_each_direction_and_no_next() {
    let rig = Rig::new("settled");
    rig.capture("round-directions/today", &[("s1", "old", "")]);
    rig.capture(
        "round-directions/shelf",
        &[("s1", "shelf 1", FAULTY), ("s2", "shelf 2", "")],
    );
    rig.capture(
        "round-directions/table",
        &[("s1", "table 1", ""), ("s2", "table 2", "")],
    );
    rig.write(
        &format!("{SURFACE}/round-directions/failed/notes.md"),
        "it did not build\n",
    );
    let out = rig.judge(
        "directions",
        Say {
            order: &["shelf", "today", "table"],
            dull: &["table"],
            ..BUILD_FIRST
        },
    );
    assert_eq!(
        column(&out["candidates"], "name"),
        ["shelf", "table", "today"]
    );
    assert_eq!(out["candidates"][1]["dull"], json!(true));
    assert_eq!(
        column(&out["candidates"][0]["blockers"], "evidence"),
        ["nav > a"]
    );
    assert_eq!(out["orders"].as_array().unwrap().len(), 2);
    assert_eq!(
        out["orders"][1]["order"],
        json!(["shelf", "today", "table"])
    );
    assert_eq!(out.get("next"), None);
    assert_eq!(out.get("keep"), None);
    // The state today's screen lacks is shown for both directions together.
    let further = rig.letters("directions", 3);
    assert_eq!(further.keys().collect::<Vec<_>>(), ["shelf", "table"]);

    // The fan-out over the directions reads these dotted keys as they stand.
    let selected = || {
        let select = "next,unread.*.reading,candidates.*.name";
        stdout_json(
            &rig.run("read", "directions", &["--select", select])
                .success(),
        )
    };
    assert_eq!(
        selected(),
        json!({ "unread.*.reading": [], "candidates.*.name": ["shelf", "table", "today"] })
    );
    fs::remove_file(rig.root.join(Rig::note_path("directions", 2))).unwrap();
    assert_eq!(
        selected(),
        json!({ "next": "reread", "unread.*.reading": [2] })
    );
}

#[test]
fn open_refuses_a_round_that_is_not_there_yet() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    rig.capture("final", &[("s1", "end 1", ""), ("s2", "end 2", "")]);
    assert!(rig.refusal("open", "3").contains("is no round"));
    assert!(rig.refusal("open", "2").contains("round 1 is not read"));
    rig.open("1");
    assert!(rig.refusal("open", "2").contains("round 1 is not read"));
    assert!(rig.refusal("open", "change-1").contains("asked for 0"));
    assert!(rig.refusal("open", "after-1").contains("after-0"));
    assert!(rig.refusal("open", "after-0").contains("no round before"));
    assert!(rig.refusal("read", "2").contains("not laid out"));
}

#[test]
fn open_refuses_a_round_already_read() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    assert!(rig.refusal("open", "1").contains("is read already"));
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    rig.judge("2", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "three 1", ""), ("s2", "three 2", "")]);
    assert!(rig.refusal("open", "2").contains("is read already"));
}

#[test]
fn open_refuses_a_build_captured_in_part() {
    let rig = Rig::new("settled");
    rig.capture("round-1", &[("s1", "one 1", "")]);
    assert!(rig.refusal("open", "1").contains("s2"));
}

#[test]
fn open_lays_out_the_same_round_the_same_way() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.write(&format!("{SURFACE}/round-1/s1-1024.txt"), "between\n");
    let opened = rig.open("1");
    assert_eq!(
        column(&opened["readings"], "args"),
        [1, 2].map(|k| format!(
            "--slug {TASKS_SLUG} --milestone M --surface library --round 1 --reading {k}"
        ))
    );
    let key = rig.key("1");
    let (one, two) = (rig.letters("1", 1), rig.letters("1", 2));
    assert_eq!(
        (&one["build"], &one["before"]),
        (&two["before"], &two["build"])
    );
    let build = format!("{SURFACE}/round-1/reading-1/{}", one["build"]);
    assert_eq!(
        fs::read_to_string(rig.root.join(format!("{build}/s1.txt"))).unwrap(),
        "one 1\n"
    );
    assert!(!rig.has(&format!("{build}/s1-1024.txt")));
    assert!(rig.has(".implement-runs/.gitignore"));

    rig.note("1", 1, BUILD_FIRST);
    assert_eq!(rig.open("1"), opened);
    assert_eq!(rig.key("1"), key);
    assert!(rig.has(&Rig::note_path("1", 1)));

    // What the note was written on is gone.
    rig.capture("round-1", &[("s1", "again 1", ""), ("s2", "one 2", "")]);
    rig.open("1");
    assert_eq!(rig.letters("1", 1), one);
    assert!(!rig.has(&Rig::note_path("1", 1)));
}

#[test]
fn open_gives_surface_args_a_reading_it_can_print() {
    let rig = Rig::new("settled");
    rig.first_round();
    let opened = rig.open("1");
    let args = opened["readings"][1]["args"].as_str().unwrap();
    let out = cli(&rig.root)
        .args(["plan", "emit", "surface-args"])
        .args(args.split(' '))
        .assert()
        .success();
    let out = stdout_json(&out);
    assert_eq!(column(&out["candidates"], "letter"), ["a", "b"]);
    assert_eq!(out["note"], json!(Rig::note_path("1", 2)));
    assert!(!out.to_string().contains("before"));
}

#[test]
fn open_follows_the_round_that_was_landed() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    // Round 2 is given up for round 1.
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    rig.judge(
        "2",
        Say {
            order: &["previous", "build", "before"],
            ..BUILD_FIRST
        },
    );
    rig.capture("final", &[("s1", "end 1", ""), ("s2", "one 2", "")]);
    let opened = rig.open("after-0");
    assert_eq!(opened["unchanged"], json!(["s2"]));
    let previous = &rig.letters("after-0", 1)["previous"];
    let shown = rig.root.join(format!(
        "{SURFACE}/round-after-0/reading-1/{previous}/s1.txt"
    ));
    assert_eq!(fs::read_to_string(shown).unwrap(), "one 1\n");
    for reading in [1, 2] {
        rig.note("after-0", reading, BUILD_FIRST);
    }
    assert_eq!(rig.read("after-0")["previous"], json!("1"));

    // The user asks for a change; the build that lands now is the final one.
    rig.asked_for_changes(1);
    rig.capture(
        "round-change-1",
        &[("s1", "new 1", ""), ("s2", "one 2", "")],
    );
    let out = rig.judge("change-1", BUILD_FIRST);
    assert_eq!(out["previous"], json!("after-0"));
    assert_eq!(out["unchanged"], json!(["s2"]));
    assert_eq!(out["keep"], json!("change-1"));
    assert!(rig.refusal("open", "change-2").contains("asked for 1"));
}

#[test]
fn open_follows_the_version_the_user_took() {
    let rig = Rig::new("settled");
    rig.capture("before", &[("s1", "old 1", ""), ("s2", "old 2", "")]);
    rig.capture("round-1", &[("s1", "one 1", ""), ("s2", "both 2", "")]);
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "both 2", "")]);
    assert_eq!(rig.judge("2", BUILD_FIRST)["keep"], json!("2"));
    rig.capture("final", &[("s1", "two 1", ""), ("s2", "end 2", "")]);
    assert_eq!(rig.judge("after-0", BUILD_FIRST)["previous"], json!("2"));

    // The one picture to judge is the same, but beside another version.
    rig.answered(&["other-version"]);
    rig.capture("final", &[("s1", "one 1", ""), ("s2", "end 2", "")]);
    assert_eq!(rig.open("after-0")["unchanged"], json!(["s1"]));
    let out = rig.judge("after-0", BUILD_FIRST);
    assert_eq!(out["previous"], json!("1"));
    assert_eq!(out["states"][0]["carried"], json!("1"));
    assert!(rig.refusal("open", "after-0").contains("is read already"));
}

#[test]
fn open_never_compares_a_round_opened_again_with_itself() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = blocker("s2", "rule", "Cards hold one thing each.");
    let blocked = Say {
        extra: &extra,
        ..BUILD_FIRST
    };
    rig.judge("1", blocked);
    for shown in ["end 1", "later 1"] {
        rig.capture("final", &[("s1", shown, ""), ("s2", "one 2", "")]);
        let out = rig.judge("after-0", BUILD_FIRST);
        assert_eq!(out["previous"], json!("1"), "{shown}");
        assert_eq!(out["blockers"][0]["by"], json!(["round-1"]), "{shown}");
    }
}

#[test]
fn open_refuses_to_compare_with_a_build_that_did_not_land() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    // No critic could be started on the second build, which stands all the same.
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    rig.write(&format!("{SURFACE}/round-2/changes.patch"), "two\n");
    rig.capture("final", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    assert!(rig.refusal("open", "after-0").contains("no round before"));
}

#[test]
fn unchanged_states_keep_the_blockers_of_the_round_before() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = blocker("s1", "must-have", "the title stays readable")
        + &blocker("s2", "rule", "Cards hold one thing each.");
    let first = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(first["next"], json!("fix"));

    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("2", BUILD_FIRST);
    assert_eq!(out["unchanged"], json!(["s2"]));
    assert_eq!(column(&out["blockers"], "state"), ["s2"]);
    assert_eq!(out["blockers"][0]["by"], json!(["round-1"]));
    assert_eq!(out["next"], json!("stop"));
    assert_eq!(
        out["states"][1]["against"],
        json!("no-difference"),
        "round 1 compared with the old screen"
    );
    assert_eq!(out["states"][1]["carried"], json!("1"));
}

#[test]
fn blocker_carried_twice_names_the_round_that_first_said_it() {
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = blocker("s2", "rule", "Cards hold one thing each.");
    rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );

    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("2", BUILD_FIRST);
    assert_eq!(out["blockers"][0]["by"], json!(["round-1"]));

    rig.capture("final", &[("s1", "end 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("after-0", BUILD_FIRST);
    assert_eq!(out["previous"], json!("2"));
    assert_eq!(column(&out["blockers"], "state"), ["s2"]);
    assert_eq!(out["blockers"][0]["by"], json!(["round-1"]));
}

#[test]
fn unchanged_throughout_lays_out_no_reading() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    let out = rig.open("2");
    assert_eq!(out["readings"], json!([]));
    assert_eq!(out["stands"], json!("1"));
    assert_eq!(out["version"], json!("1"));
    assert!(!rig.has(&format!("{SURFACE}/round-2/key.toml")));
}

#[test]
fn open_names_the_version_a_capture_after_the_gate_shows() {
    let rig = Rig::new("settled");
    rig.first_round();
    let first = rig.open("1");
    assert_eq!([&first["stands"], &first["version"]], [&json!(null); 2]);
    rig.judge("1", BUILD_FIRST);
    // Round 2 is given up for round 1, and something is there to read.
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    let second = rig.open("2");
    assert_eq!([&second["stands"], &second["version"]], [&json!(null); 2]);
    rig.judge(
        "2",
        Say {
            order: &["previous", "build", "before"],
            ..BUILD_FIRST
        },
    );

    let last = [("s1", "end 1", ""), ("s2", "one 2", "")];
    rig.capture("final", &last);
    rig.judge("after-0", BUILD_FIRST);
    rig.asked_for_changes(1);
    rig.capture("round-change-1", &last);
    let out = rig.open("change-1");
    assert_eq!(out["readings"], json!([]));
    assert_eq!(out["stands"], json!("after-0"));
    assert_eq!(out["version"], json!("1"));
}

#[test]
fn grade_settles_which_rules_block() {
    const PLAIN: &str = "Cards hold one thing each.";
    const FIRM: &str = "Nothing scrolls sideways.";
    const LOWER: &str = "Every axis starts at zero.";
    const PREAMBLE: &str = "never by a tool";
    for (grade, stands) in [
        ("placeholder", &[FIRM][..]),
        ("forming", &[PLAIN, FIRM, PREAMBLE]),
        ("settled", &[PLAIN, FIRM, PREAMBLE]),
    ] {
        let rig = Rig::new(grade);
        rig.first_round();
        let extra = [PLAIN, FIRM, LOWER, PREAMBLE]
            .map(|quote| blocker("s1", "rule", quote))
            .concat();
        let out = rig.judge(
            "1",
            Say {
                extra: &extra,
                ..BUILD_FIRST
            },
        );
        assert_eq!(column(&out["blockers"], "evidence"), stands, "{grade}");
        // Each refusal comes from both readings.
        assert_eq!(
            out["refused"].as_array().unwrap().len(),
            2 * (4 - stands.len()),
            "{grade}"
        );
    }
}

#[test]
fn rule_without_a_design_home_blocks_nothing() {
    let rig = Rig::new("settled");
    rig.first_round();
    fs::remove_file(rig.root.join(".claude/design.toml")).unwrap();
    let extra = blocker("s1", "rule", "Cards hold one thing each.");
    let out = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(out["blockers"], json!([]));
    let reasons = column(&out["refused"], "reason");
    assert_eq!(reasons.len(), 2, "{out}");
    for reason in reasons {
        assert!(reason.contains("declares no design document"), "{reason}");
    }
    assert_eq!(out["next"], json!("done"));

    let given = cli(&rig.root)
        .args(["plan", "emit", "surface-args", "--slug", TASKS_SLUG])
        .args(["--milestone", "M", "--surface", "library"])
        .args(["--round", "1", "--reading", "1"])
        .assert()
        .success();
    let given = stdout_json(&given);
    assert_eq!(given["grade"], json!(null));
    assert_eq!(given["passages"], json!([]));
    assert_eq!(given["outline"], json!([]));
    assert_eq!(given["shared_parts"], json!({ "rows": [], "internal": [] }));
}

fn part(verdict: &str) -> String {
    format!(
        "\n[[part]]\ncandidate = \"{{build}}\"\npart = \"Card\"\nverdict = \"{verdict}\"\n\
         instead = \"TableRow\"\nwhy = \"w\"\n"
    )
}

#[test]
fn unchanged_states_keep_the_parts_of_the_round_before() {
    let shelf = |verdict: &str| part(verdict).replace("Card", "Shelf");
    let rig = Rig::new("settled");
    rig.first_round();
    let extra = part("forced") + &shelf("forced");
    let first = rig.judge(
        "1",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(first["next"], json!("bolder"));
    assert!(first["parts"][0].get("carried").is_none());

    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    let extra = shelf("right");
    let out = rig.judge(
        "2",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(out["unchanged"], json!(["s2"]));
    assert_eq!(column(&out["parts"], "part"), ["Shelf", "Card"]);
    assert_eq!(out["parts"][0]["wrong"], json!(false));
    assert!(out["parts"][0].get("carried").is_none());
    let mut card = first["parts"][0].clone();
    card["carried"] = json!("1");
    assert_eq!(out["parts"][1], card);
    assert_eq!((&out["next"], &out["keep"]), (&json!("done"), &json!("2")));

    rig.capture("final", &[("s1", "end 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("after-0", BUILD_FIRST);
    assert_eq!(column(&out["parts"], "part"), ["Shelf", "Card"]);
    assert_eq!(column(&out["parts"], "carried"), ["2", "1"]);
    assert_eq!(out["next"], json!("done"));

    rig.asked_for_changes(1);
    rig.capture(
        "round-change-1",
        &[("s1", "new 1", ""), ("s2", "new 2", "")],
    );
    let out = rig.judge("change-1", BUILD_FIRST);
    assert_eq!(out["unchanged"], json!([]));
    assert_eq!(out["parts"], json!([]));
}

#[test]
fn part_called_wrong_by_both_readings_asks_for_a_second_version() {
    for (one, two, next) in [
        ("forced", "forced", "bolder"),
        ("needless-new", "wrong-job", "bolder"),
        ("forced", "right", "done"),
    ] {
        let rig = Rig::new("settled");
        rig.first_round();
        rig.open("1");
        for (reading, verdict) in [(1, one), (2, two)] {
            let extra = part(verdict);
            rig.note(
                "1",
                reading,
                Say {
                    extra: &extra,
                    ..BUILD_FIRST
                },
            );
        }
        let out = rig.read("1");
        assert_eq!(out["next"], json!(next), "{one} {two}");
        assert_eq!(out["parts"][0]["wrong"], json!(next == "bolder"));
        assert_eq!(out["blockers"], json!([]));
    }
}

#[test]
fn part_called_wrong_after_the_first_round_is_listed_alone() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    let extra = part("forced");
    let out = rig.judge(
        "2",
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    assert_eq!(column(&out["parts"], "part"), ["Card"]);
    assert_eq!(out["parts"][0]["wrong"], json!(true));
    assert_eq!(out["blockers"], json!([]));
    assert_eq!((&out["next"], &out["keep"]), (&json!("done"), &json!("2")));
}

#[test]
fn reread_until_every_note_can_be_read() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.open("1");
    rig.note("1", 1, BUILD_FIRST);
    let critique = format!("{SURFACE}/round-1/critique.json");
    let second = rig.root.join(Rig::note_path("1", 2));
    let good = {
        rig.note("1", 2, BUILD_FIRST);
        fs::read_to_string(&second).unwrap()
    };
    for (text, reason) in [
        (String::new(), "no `toml ui-critique` block"),
        (
            "It reads well.\n\nWhy.\n".to_string(),
            "no `toml ui-critique` block",
        ),
        (good.replace("better = ", "score = 7\nbetter = "), "score"),
        (good.replace("dull = false", "dull = \"no\""), "dull"),
        (good.replace("order = ", "order = [\"c\"] #"), "order"),
        (good.replace("name = \"s2\"", "name = \"s1\""), "[[state]]"),
        (
            good.replace("[[candidate]]", "[[candidate"),
            "not valid TOML",
        ),
    ] {
        fs::write(&second, text).unwrap();
        let out = rig.read("1");
        assert_eq!(out["next"], json!("reread"), "{reason}");
        assert_eq!(out["unread"][0]["reading"], json!(2));
        let given = out["unread"][0]["reason"].as_str().unwrap();
        assert!(given.contains(reason), "{given}");
        assert!(!rig.has(&critique), "{reason}");
    }

    fs::remove_file(&second).unwrap();
    assert_eq!(rig.read("1")["next"], json!("reread"));
    let partial = stdout_json(&rig.run("read", "1", &["--partial"]).success());
    assert_eq!(partial["next"], json!("done"));
    assert_eq!(partial["against"], json!("better"));
    assert_eq!(partial["unread"][0]["note"], json!(Rig::note_path("1", 2)));
    assert!(rig.has(&critique));
}

#[test]
fn reread_stands_when_no_note_at_all_can_be_read() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.open("1");
    let out = stdout_json(&rig.run("read", "1", &["--partial"]).success());
    assert_eq!(out["next"], json!("reread"));
    assert!(!rig.has(&format!("{SURFACE}/round-1/critique.json")));
}

/// Has the note at `path` say that its critic was not blind.
fn see_by_mistake(root: &Path, path: &str) {
    let path = root.join(path);
    let told = "\n## Seen by mistake\n\nA commit subject named the new one.\n";
    let text = fs::read_to_string(&path).unwrap() + told;
    fs::write(path, text).unwrap();
}

#[test]
fn read_lists_the_notes_whose_critic_was_not_blind() {
    let rig = Rig::new("settled");
    rig.first_round();
    let mut blind = rig.judge("1", BUILD_FIRST);
    assert_eq!(blind["not_blind"], json!([]));

    // Words in a sentence are not the section.
    let first = rig.root.join(Rig::note_path("1", 1));
    let text = fs::read_to_string(&first).unwrap() + "\nNothing for ## Seen by mistake.\n";
    fs::write(first, text).unwrap();
    let note = Rig::note_path("1", 2);
    see_by_mistake(&rig.root, &note);
    let out = rig.read("1");
    assert_eq!(out["not_blind"], json!([{ "reading": 2, "note": note }]));
    let saved = fs::read_to_string(rig.root.join(format!("{SURFACE}/round-1/critique.json")));
    let saved: Value = serde_json::from_str(&saved.unwrap()).unwrap();
    assert_eq!(saved, out);
    blind["not_blind"] = out["not_blind"].clone();
    assert_eq!(out, blind, "nothing else of the verdict changes");
}

#[test]
fn read_lists_a_note_that_was_not_blind_and_cannot_be_read() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.open("1");
    rig.note("1", 1, BUILD_FIRST);
    let note = Rig::note_path("1", 2);
    for text in [
        &b"It reads well.\n\n## Seen by mistake\n\nA patch.\n"[..],
        b"It reads \xff well.\n\n## Seen by mistake\n\nA patch.\n",
    ] {
        fs::write(rig.root.join(&note), text).unwrap();
        let out = stdout_json(&rig.run("read", "1", &["--partial"]).success());
        assert_eq!(column(&out["unread"], "note"), [note.as_str()]);
        assert_eq!(out["not_blind"], json!([{ "reading": 2, "note": note }]));
    }
}

#[test]
fn read_lists_the_notes_on_directions_that_were_not_blind() {
    let rig = Rig::new("settled");
    for name in ["today", "shelf"] {
        let folder = format!("round-directions/{name}");
        rig.capture(&folder, &[("s1", name, ""), ("s2", name, "")]);
    }
    let say = Say {
        order: &["shelf", "today"],
        ..BUILD_FIRST
    };
    assert_eq!(rig.judge("directions", say)["not_blind"], json!([]));
    let note = Rig::note_path("directions", 1);
    see_by_mistake(&rig.root, &note);
    assert_eq!(
        rig.read("directions")["not_blind"],
        json!([{ "reading": 1, "note": note }])
    );
}

#[test]
fn worse_states_are_those_both_readings_prefer_the_old_screen_in() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    rig.open("2");
    assert_eq!(
        rig.letters("2", 1).keys().collect::<Vec<_>>(),
        ["before", "build", "previous"]
    );
    let old_first: &[&str] = &["before", "build", "previous"];
    rig.note(
        "2",
        1,
        Say {
            states: &[("s1", old_first), ("s2", old_first)],
            ..BUILD_FIRST
        },
    );
    rig.note(
        "2",
        2,
        Say {
            states: &[("s1", old_first)],
            ..BUILD_FIRST
        },
    );
    let out = rig.read("2");
    assert_eq!(out["worse_states"], json!(["s1"]));
    assert_eq!(out["against"], json!("better"));
}

#[test]
fn worse_state_of_the_first_round_is_carried_while_it_does_not_change() {
    let rig = Rig::new("settled");
    rig.first_round();
    let first = rig.judge(
        "1",
        Say {
            states: &[("s2", &["before", "build"])],
            ..BUILD_FIRST
        },
    );
    assert_eq!(first["states"][1]["against"], json!("worse"));
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("2", BUILD_FIRST);
    assert_eq!(out["worse_states"], json!(["s2"]));
    assert_eq!(out["states"][1]["against"], json!("no-difference"));
}

#[test]
fn block_on_a_measured_break_no_reading_names() {
    let rig = Rig::new("placeholder");
    rig.capture(
        "before",
        &[("s1", "old 1", FAULTY), ("s2", "old 2", FAULTY)],
    );
    rig.capture("round-1", &[("s1", "one 1", FAULTY), ("s2", "one 2", "")]);
    let out = rig.judge("1", BUILD_FIRST);
    assert_eq!(
        out["blockers"],
        json!([{
            "state": "s1",
            "kind": "break",
            "evidence": "nav > a",
            "detail": "overlap: 8x4 px",
            "by": ["capture"],
        }])
    );
    assert_eq!(out["next"], json!("fix"));
}

#[test]
fn block_on_each_kind_of_break_measured_at_one_place() {
    const TWICE: &str = r#"[{"kind":"clipping","locator":"nav > a","detail":"4 px"},
        {"kind":"offscreen","locator":"nav > a","detail":"9 px"},
        {"kind":"offscreen","locator":"nav > a","detail":"9 px"}]"#;
    let rig = Rig::new("settled");
    rig.first_round();
    rig.capture("round-1", &[("s1", "one 1", TWICE), ("s2", "one 2", "")]);
    rig.open("1");
    rig.note("1", 1, BUILD_FIRST);
    let extra = blocker("s1", "break", "nav > a");
    rig.note(
        "1",
        2,
        Say {
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    let out = rig.read("1");
    assert_eq!(
        column(&out["blockers"], "detail"),
        ["clipping: 4 px", "offscreen: 9 px"]
    );
    for held in out["blockers"].as_array().unwrap() {
        assert_eq!(held["by"], json!(["capture", "reading-2"]));
    }
}

#[test]
fn old_screen_preferred_over_the_whole_is_told_in_a_later_round() {
    let rig = Rig::new("settled");
    rig.first_round();
    let first = rig.judge("1", BUILD_FIRST);
    assert_eq!(first["against_old"], json!("better"));
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    let undecided: &[&str] = &["none", "before", "build", "previous"];
    let out = rig.judge(
        "2",
        Say {
            order: &["before", "build", "previous"],
            states: &[("s1", undecided), ("s2", undecided)],
            ..BUILD_FIRST
        },
    );
    assert_eq!(out["against"], json!("better"));
    assert_eq!(out["against_old"], json!("worse"));
    assert_eq!(out["worse_states"], json!([]));
    assert_eq!((&out["next"], &out["keep"]), (&json!("done"), &json!("2")));
}

#[test]
fn word_on_the_whole_outlives_a_state_that_differs_after_the_gate() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "two 2", "")]);
    let second = rig.judge(
        "2",
        Say {
            dull: &["build"],
            ..BUILD_FIRST
        },
    );
    assert!(second.get("carried").is_none());

    rig.capture("final", &[("s1", "end 1", ""), ("s2", "two 2", "")]);
    let out = rig.judge(
        "after-0",
        Say {
            order: &["before", "build", "previous"],
            ..BUILD_FIRST
        },
    );
    assert_eq!(out["unchanged"], json!(["s2"]));
    for key in ["dull", "particular", "bolder", "against_old", "judged_on"] {
        assert_eq!(out[key], second[key], "{key}");
    }
    assert_eq!(out["dull"], json!(true));
    assert_eq!(out["carried"], json!("2"));
    assert_eq!(out["worse_states"], json!(["s1"]));

    rig.capture("final", &[("s1", "end 1", ""), ("s2", "end 2", "")]);
    let out = rig.judge("after-0", BUILD_FIRST);
    assert_eq!(out["dull"], json!(false), "every state was read again");
    assert!(out.get("carried").is_none());
}

#[test]
fn word_on_a_rebuilt_surface_names_the_states_it_was_judged_on() {
    let rig = Rig::new("settled");
    rig.first_round();
    let first = rig.judge(
        "1",
        Say {
            dull: &["build"],
            ..BUILD_FIRST
        },
    );
    assert_eq!(first["judged_on"], json!(["s1", "s2"]));
    rig.capture("round-2", &[("s1", "two 1", ""), ("s2", "one 2", "")]);
    let out = rig.judge("2", BUILD_FIRST);
    assert_eq!(out["dull"], json!(false));
    assert_eq!(out["judged_on"], json!(["s1"]));
    assert!(out.get("carried").is_none());
}

#[test]
fn word_on_the_whole_is_kept_when_only_a_new_state_is_read() {
    let rig = Rig::new("settled");
    rig.capture("before", &[("s1", "old 1", "")]);
    rig.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    let first = rig.judge(
        "1",
        Say {
            dull: &["build"],
            ..BUILD_FIRST
        },
    );
    assert_eq!(first["bolder"], json!(["build it around the shelf"]));
    rig.capture("final", &[("s1", "one 1", ""), ("s2", "end 2", "")]);
    let out = rig.judge("after-0", BUILD_FIRST);
    assert_eq!(rig.key("after-0")["reading"].as_array().unwrap().len(), 1);
    for key in ["dull", "particular", "bolder", "against_old", "judged_on"] {
        assert_eq!(out[key], first[key], "{key}");
    }
    assert_eq!(out["worse_states"], json!([]));
}

#[test]
fn word_on_the_whole_is_null_while_no_comparison_is_heard() {
    let rig = Rig::new("settled");
    rig.capture("before", &[("s1", "old 1", "")]);
    rig.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    rig.open("1");
    rig.note("1", 3, BUILD_FIRST);
    let out = stdout_json(&rig.run("read", "1", &["--partial"]).success());
    assert_eq!(out["unread"].as_array().unwrap().len(), 2);
    for key in ["dull", "against_old", "worse_states"] {
        assert_eq!(out[key], json!(null), "{key}");
    }

    // What was never judged in one round is not known in the next.
    rig.capture("final", &[("s1", "one 1", ""), ("s2", "end 2", "")]);
    let out = rig.judge("after-0", BUILD_FIRST);
    for key in ["dull", "worse_states"] {
        assert_eq!(out[key], json!(null), "{key}");
    }
}

#[test]
fn block_in_a_better_second_round_gives_way_to_a_clean_first() {
    let rig = Rig::new("settled");
    rig.first_round();
    rig.judge("1", BUILD_FIRST);
    rig.capture("round-2", &[("s1", "two 1", FAULTY), ("s2", "two 2", "")]);
    let out = rig.judge("2", BUILD_FIRST);
    assert_eq!(out["against"], json!("better"));
    assert_eq!(out["keep"], json!("1"));
    assert_eq!(out["next"], json!("stop"));
}

#[test]
fn new_state_gets_a_reading_of_its_own() {
    let rig = Rig::new("settled");
    rig.capture("before", &[("s1", "old 1", "")]);
    rig.capture("round-1", &[("s1", "one 1", ""), ("s2", "one 2", "")]);
    let opened = rig.open("1");
    assert_eq!(opened["new_states"], json!(["s2"]));
    assert_eq!(opened["readings"].as_array().unwrap().len(), 3);
    for reading in [1, 2] {
        for letter in ["a", "b"] {
            let dir = format!("{SURFACE}/round-1/reading-{reading}/{letter}");
            assert!(rig.has(&format!("{dir}/s1.txt")));
            assert!(!rig.has(&format!("{dir}/s2.txt")));
            let measured = fs::read_to_string(rig.root.join(format!("{dir}/geometry.json")));
            assert!(!measured.unwrap().contains("s2"));
        }
        rig.note("1", reading, BUILD_FIRST);
    }
    assert_eq!(rig.letters("1", 3).keys().collect::<Vec<_>>(), ["build"]);
    let extra = blocker("s2", "must-have", "the title stays readable");
    rig.note(
        "1",
        3,
        Say {
            dull: &["build"],
            extra: &extra,
            ..BUILD_FIRST
        },
    );
    let out = rig.read("1");
    assert_eq!(column(&out["blockers"], "state"), ["s2"]);
    assert_eq!(out["dull"], json!(false), "it says nothing of the whole");
    assert_eq!(out["states"][1]["new"], json!(true));
    assert_eq!(out["states"][1]["against"], json!(null));
    assert_eq!(out["next"], json!("fix"));
}

/// A test set of its own, with a note on each reading of each pair.
struct PairRig {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl PairRig {
    fn new(answers: &str) -> Self {
        let (dir, root) = sandbox();
        let rig = Self { _dir: dir, root };
        rig.write("set/pairs/answers.toml", answers);
        rig
    }

    fn write(&self, path: &str, text: &str) {
        write_under(&self.root, path, text);
    }

    fn pair(&self, name: &str, broken: &str) {
        let dir = format!("set/pairs/{name}");
        self.write(
            &format!("{dir}/brief.toml"),
            "job = \"read a row\"\ngrade = \"settled\"\n\
             states = [{ name = \"s1\", shows = \"a row\" }]\n\
             passages = [{ name = \"Rows\", text = \"Rows never wrap.\" }]\n",
        );
        for side in ["one", "two"] {
            self.write(&format!("{dir}/{side}/s1.txt"), "a row\n");
            let breaks = if side == broken { FAULTY } else { "[]" };
            self.write(
                &format!("{dir}/{side}/geometry.json"),
                &format!("{{\"s1\":{breaks}}}"),
            );
        }
    }

    fn note(&self, pair: &str, reading: usize, say: Say<'_>) {
        let sides = if reading == 1 { ["a", "b"] } else { ["b", "a"] };
        let letters = ["one", "two"]
            .into_iter()
            .zip(sides)
            .map(|(side, letter)| (side.to_string(), letter.to_string()))
            .collect();
        let text = note_text(&letters, &["s1".to_string()], say);
        self.write(&format!("notes/{pair}-{reading}.md"), &text);
    }

    fn score(&self) -> Value {
        let out = cli(&self.root)
            .args(["plan", "critique", "score"])
            .args(["--pairs", "set/pairs", "--notes", "notes"])
            .assert()
            .success();
        stdout_json(&out)
    }
}

const ONE_FIRST: Say<'static> = Say {
    order: &["one", "two"],
    states: &[],
    dull: &[],
    extra: "",
};
const TWO_FIRST: Say<'static> = Say {
    order: &["two", "one"],
    ..ONE_FIRST
};

#[test]
fn score_joins_the_two_orders_of_a_pair() {
    let answer = |pair: &str, better: &str, dull: &str| {
        format!(
            "[[answer]]\npair = \"{pair}\"\nbetter = \"{better}\"\ndull = [{dull}]\n\
             wrong_part = []\nby = \"user\"\nat = 2026-11-05\n\n"
        )
    };
    let rig = PairRig::new(
        &[
            answer("01", "two", "\"one\""),
            answer("02", "one", ""),
            answer("03", "none", "\"two\""),
            answer("04", "one", ""),
        ]
        .concat(),
    );
    for pair in ["01", "02", "03", "04"] {
        rig.pair(pair, "");
    }
    for reading in [1, 2] {
        rig.note(
            "01",
            reading,
            Say {
                dull: &["one"],
                ..TWO_FIRST
            },
        );
    }
    for pair in ["02", "03"] {
        rig.note(pair, 1, ONE_FIRST);
        rig.note(pair, 2, TWO_FIRST);
    }
    rig.note("04", 1, ONE_FIRST);

    let out = rig.score();
    let said: Vec<&Value> = out["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| &pair["said"]["better"])
        .collect();
    assert_eq!(
        said,
        [&json!("two"), &json!("none"), &json!("none"), &json!(null)]
    );
    assert_eq!(out["better"], json!({ "agree": 2, "of": 4 }));
    assert_eq!(out["dull"], json!({ "agree": 1, "of": 2 }));
    assert_eq!(out["wrong_part"], json!({ "agree": 0, "of": 0 }));
    assert_eq!(column(&out["unread"], "note"), ["notes/04-2.md"]);
}

#[test]
fn score_counts_a_wrong_part_both_readings_name() {
    let rig = PairRig::new(
        "[[answer]]\npair = \"01\"\nbetter = \"two\"\ndull = []\nwrong_part = [\"one\"]\n",
    );
    rig.pair("01", "");
    let extra = part("forced").replace("build", "one");
    for reading in [1, 2] {
        rig.note(
            "01",
            reading,
            Say {
                extra: &extra,
                ..TWO_FIRST
            },
        );
    }
    let out = rig.score();
    assert_eq!(out["wrong_part"], json!({ "agree": 1, "of": 1 }));
}

#[test]
fn score_counts_planted_breaks_and_clean_sides() {
    let planted = |pair: &str| format!("[[break]]\npair = \"{pair}\"\nbroken = \"one\"\n\n");
    let rig = PairRig::new(&["breaks/1", "breaks/2", "breaks/3"].map(planted).concat());
    let on = |side: &str, evidence: &str| blocker("s1", "break", evidence).replace("build", side);
    for (pair, extra) in [
        ("breaks/1", on("one", "nav > a")),
        // Left unblocked, though the capture check measures it.
        ("breaks/2", String::new()),
        // On the clean side, and one nothing measured on the broken side.
        ("breaks/3", on("two", "nav > a") + &on("one", "main")),
    ] {
        rig.pair(pair, "one");
        for reading in [1, 2] {
            rig.note(
                pair,
                reading,
                Say {
                    extra: &extra,
                    ..TWO_FIRST
                },
            );
        }
    }
    let out = rig.score();
    assert_eq!(out["breaks"], json!({ "named": 1, "of": 3 }));
    assert_eq!(out["clean_sides"], json!({ "blocked": 1, "of": 3 }));
    assert_eq!(out["planted"][1]["named"], json!(false));
}

#[test]
fn score_lists_the_notes_whose_critic_was_not_blind() {
    let rig = PairRig::new(
        "[[answer]]\npair = \"01\"\nbetter = \"two\"\n\n\
         [[break]]\npair = \"02\"\nbroken = \"one\"\n",
    );
    for (pair, broken) in [("01", ""), ("02", "one")] {
        rig.pair(pair, broken);
        for reading in [1, 2] {
            rig.note(pair, reading, TWO_FIRST);
        }
    }
    let mut blind = rig.score();
    assert_eq!(blind["not_blind"], json!([]));
    for note in ["notes/01-2.md", "notes/02-1.md"] {
        see_by_mistake(&rig.root, note);
    }
    let out = rig.score();
    assert_eq!(
        out["not_blind"],
        json!([
            { "reading": 2, "note": "notes/01-2.md" },
            { "reading": 1, "note": "notes/02-1.md" },
        ])
    );
    blind["not_blind"] = out["not_blind"].clone();
    assert_eq!(out, blind, "no count changes");
}

#[test]
fn score_refuses_answers_it_cannot_count() {
    for (answers, reason) in [
        ("[[answer]]\npair = \"01\"\nbetter = \"left\"\n", "left"),
        ("[[answer]]\npair = \"../x\"\nbetter = \"one\"\n", "no pair"),
        ("[[break]]\npair = \"01\"\nbroken = \"none\"\n", "none"),
        ("[[answers]]\npair = \"01\"\n", "unknown key `answers`"),
        (
            "[[answer]]\npair = \"01\"\nbetter = \"one\"\nworse = \"two\"\n",
            "answer[0]: unknown key `worse`",
        ),
        (
            "[[answer]]\npair = \"01\"\nbetter = \"one\"\ndull = \"two\"\n",
            "answer[0]: `dull` must be an array",
        ),
        (
            "[[break]]\npair = \"01\"\n",
            "break[0]: `broken` is missing",
        ),
        (
            "[[answer]]\npair = \"01\"\nbetter = \"one\"\n\n\
             [[break]]\npair = \"01\"\nbroken = \"two\"\n",
            "pair `01` is answered twice",
        ),
    ] {
        let rig = PairRig::new(answers);
        let refused = cli(&rig.root)
            .args(["plan", "critique", "score"])
            .args(["--pairs", "set/pairs", "--notes", "notes"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        assert!(stderr.contains(reason), "{stderr}");
    }
}
