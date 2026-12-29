//! Black-box coverage for `tomlctl design` over a hand-written
//! `.claude/design.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::common;
use common::{cli, git_available, parse_json_error_envelope, sandbox};

/// A settled project with a placeholder area, and a forming one inside it.
const HOME: &str = r#"document = "docs/DESIGN.md"
grade = "settled"
graded_on = 2026-01-31
reason = "looked at twice"
tokens = ["web/tokens.css"]
parts = ["web/shared/**/*.svelte"]
core = ["Look"]
firm = ["Nothing scrolls sideways"]
also = ["docs/charts.md"]

[[area]]
name = "charts"
grade = "placeholder"
paths = ["web/charts/**"]
reason = "not looked at yet"

[[area]]
name = "axes"
grade = "forming"
paths = ["./web/charts/axes/**"]
reason = "the ticks are agreed"

[[area]]
name = "wording"
grade = "forming"
passages = ["Empty lists"]
reason = "still arguing"
"#;

const FILES: [&str; 6] = [
    "docs/DESIGN.md",
    "docs/charts.md",
    "web/tokens.css",
    "web/shared/Button.svelte",
    "web/charts/Bars.svelte",
    "web/charts/axes/Tick.svelte",
];

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Every passage [`HOME`] names, and no table of parts.
const DOCUMENT: &str = "# Look\n\n1. Nothing scrolls sideways.\n\n**Empty lists** say why.\n";

/// A project declaring `home`, with every file [`HOME`] names in place.
fn project(home: &str) -> (tempfile::TempDir, PathBuf) {
    let (tmp, root) = sandbox();
    for file in FILES {
        put(&root, file, "x\n");
    }
    put(&root, "docs/DESIGN.md", DOCUMENT);
    put(&root, ".claude/design.toml", home);
    (tmp, root)
}

fn run(root: &Path, args: &[&str], code: i32) -> Value {
    let out = cli(root)
        .arg("design")
        .args(args)
        .write_stdin("")
        .assert()
        .code(code);
    serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON")
}

/// `(grade, area, reason)` that holds for `paths`.
fn holds(root: &Path, paths: &[&str]) -> (String, Option<String>, String) {
    let mut args = vec!["show"];
    for path in paths {
        args.extend(["--path", path]);
    }
    let shown = run(root, &args, 0);
    (
        shown["grade"].as_str().unwrap().to_string(),
        shown["area"].as_str().map(str::to_string),
        shown["reason"].as_str().unwrap().to_string(),
    )
}

fn area(root: &Path, paths: &[&str]) -> Option<String> {
    holds(root, paths).1
}

/// The kind and message `args` are refused with, nothing being printed.
fn refused(root: &Path, args: &[&str]) -> (String, String) {
    let out = cli(root)
        .args(["--error-format", "json", "design"])
        .args(args)
        .write_stdin("")
        .assert()
        .failure();
    let output = out.get_output();
    assert!(output.stdout.is_empty(), "a refusal prints no report");
    let envelope = parse_json_error_envelope(std::str::from_utf8(&output.stderr).unwrap());
    let error = envelope.get("error").unwrap_or(&envelope);
    (
        error["kind"].as_str().unwrap().to_string(),
        error["message"].as_str().unwrap().to_string(),
    )
}

/// `(key, area, value)` of each problem `design check` reports.
fn problems(root: &Path) -> Vec<(String, Option<String>, String)> {
    let report = run(root, &["check"], 1);
    assert_eq!(report["ok"], json!(false));
    let text = |v: &Value| v.as_str().map(str::to_string);
    report["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            assert!(!p["detail"].as_str().unwrap().is_empty(), "{p}");
            (
                text(&p["key"]).unwrap(),
                text(&p["area"]),
                text(&p["value"]).unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_file_in_an_area_takes_the_area_s_grade_and_reason() {
    let (_tmp, root) = project(HOME);
    assert_eq!(
        holds(&root, &["web/charts/Bars.svelte"]),
        (
            "placeholder".into(),
            Some("charts".into()),
            "not looked at yet".into()
        )
    );
    for paths in [&[][..], &["web/shared/Button.svelte"]] {
        assert_eq!(
            holds(&root, paths),
            ("settled".into(), None, "looked at twice".into()),
            "{paths:?}"
        );
    }
}

#[test]
fn the_longer_matching_glob_wins_whatever_the_order() {
    let (_tmp, root) = project(HOME);
    let tick = "web/charts/axes/Tick.svelte";
    let bars = "web/charts/Bars.svelte";
    let axes = Some("axes".to_string());
    assert_eq!(area(&root, &[tick]), axes);
    assert_eq!(area(&root, &[bars, tick]), axes);
    assert_eq!(area(&root, &[tick, bars]), axes);
    assert_eq!(
        area(&root, &["web/tokens.css", bars]).as_deref(),
        Some("charts"),
        "one path in an area is enough"
    );
}

#[test]
fn a_folder_or_a_glob_is_in_the_area_that_holds_all_of_it() {
    let (_tmp, root) = project(HOME);
    for path in [
        "web/charts",
        "./web/charts/",
        "web/charts/**",
        "web/charts/*.svelte",
        "web/charts/planned/New.svelte",
        "Web/Charts/Bars.svelte",
    ] {
        assert_eq!(area(&root, &[path]).as_deref(), Some("charts"), "{path}");
    }
    for path in ["web", "web/**", "web/charts.css"] {
        assert_eq!(area(&root, &[path]), None, "{path}");
    }
}

#[test]
fn show_prints_the_declaration_under_the_file_s_own_keys() {
    let (_tmp, root) = project(HOME);
    let shown = run(&root, &["show"], 0);
    assert_eq!(shown["declared"], json!(true));
    let declared = &shown["declaration"];
    assert_eq!(declared["document"], json!("docs/DESIGN.md"));
    assert_eq!(declared["grade"], json!("settled"));
    assert_eq!(declared["graded_on"], json!("2026-01-31"));
    assert_eq!(declared["tokens"], json!(["web/tokens.css"]));
    assert_eq!(declared["parts"], json!(["web/shared/**/*.svelte"]));
    assert_eq!(declared["core"], json!(["Look"]));
    assert_eq!(declared["firm"], json!(["Nothing scrolls sideways"]));
    assert_eq!(declared["also"], json!(["docs/charts.md"]));
    assert_eq!(
        declared["area"][2],
        json!({
            "name": "wording",
            "grade": "forming",
            "reason": "still arguing",
            "paths": [],
            "passages": ["Empty lists"],
        })
    );
}

#[test]
fn a_project_with_no_declaration_is_said_to_have_none() {
    let (_tmp, root) = sandbox();
    let none = json!({"declared": false});
    assert_eq!(run(&root, &["show"], 0), none);
    assert_eq!(run(&root, &["show", "--path", "web/a.css"], 0), none);
    assert_eq!(
        run(&root, &["check"], 0),
        json!({"ok": true, "declared": false, "problems": [], "warnings": []})
    );
}

#[test]
fn a_bad_declaration_is_refused_by_both_verbs_naming_the_key() {
    for (from, to, named) in [
        ("tokens =", "token =", "`token`"),
        ("paths = [\"web/charts/**\"]", "path = []", "`path`"),
        ("grade = \"settled\"", "grade = \"done\"", "`grade`"),
        ("grade = \"placeholder\"", "grade = \"draft\"", "`grade`"),
        ("passages = [\"Empty lists\"]", "", "`passages`"),
        ("reason = \"still arguing\"", "", "`reason`"),
        ("document = \"docs/DESIGN.md\"", "", "`document`"),
        ("graded_on = 2026-01-31", "", "`graded_on`"),
        ("2026-01-31", "\"2026-01-31\"", "`graded_on`"),
        ("2026-01-31", "2026-01-31T10:00:00Z", "`graded_on`"),
        ("[\"Look\"]", "\"Look\"", "`core`"),
        ("name = \"axes\"", "name = \"charts\"", "`name`"),
        ("web/charts/**", "web/{charts", "`paths`"),
        ("docs/DESIGN.md", "../DESIGN.md", "`document`"),
        ("docs/charts.md", "/etc/charts.md", "`also`"),
        ("web/tokens.css", "web/../../tokens.css", "`tokens`"),
        ("web/shared/**", "../shared/**", "`parts`"),
    ] {
        assert!(HOME.contains(from), "{from}");
        let (_tmp, root) = project(&HOME.replacen(from, to, 1));
        for verb in ["show", "check"] {
            let (kind, message) = refused(&root, &[verb]);
            assert_eq!(kind, "validation", "{to}: {message}");
            assert!(message.contains(named), "{to}: {message}");
            assert!(message.contains(".claude/design.toml"), "{message}");
        }
    }
    let (_tmp, root) = project("document = ");
    assert_eq!(refused(&root, &["show"]).0, "parse");
}

#[test]
fn a_path_outside_the_repository_is_refused() {
    let (_tmp, root) = project(HOME);
    for path in ["../x.css", "/etc/passwd", "web/../../x.css", ""] {
        let (kind, message) = refused(&root, &["show", "--path", path]);
        assert_eq!(kind, "validation", "{path}");
        assert!(message.contains("--path"), "{message}");
    }
}

#[cfg(unix)]
#[test]
fn a_document_linked_out_of_the_repository_is_refused() {
    let (_tmp, root) = project(HOME);
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("DESIGN.md"), "x\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("linked")).unwrap();
    let home = HOME.replace("docs/DESIGN.md", "linked/DESIGN.md");
    put(&root, ".claude/design.toml", &home);
    let (kind, message) = refused(&root, &["check"]);
    assert_eq!(kind, "validation");
    assert!(message.contains("`document`"), "{message}");
}

#[test]
fn check_passes_when_all_it_names_is_there() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    let report = run(&root, &["check"], 0);
    assert_eq!(report["ok"], json!(true));
    assert_eq!(report["declared"], json!(true));
    assert_eq!(report["problems"], json!([]));
}

#[test]
fn check_names_each_thing_that_is_not_there() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    for file in ["docs/DESIGN.md", "docs/charts.md", "web/tokens.css"] {
        fs::remove_file(root.join(file)).unwrap();
    }
    fs::remove_dir_all(root.join("web/charts/axes")).unwrap();
    assert_eq!(
        problems(&root),
        [
            ("document".into(), None, "docs/DESIGN.md".into()),
            ("also".into(), None, "docs/charts.md".into()),
            ("tokens".into(), None, "web/tokens.css".into()),
            (
                "paths".into(),
                Some("axes".into()),
                "./web/charts/axes/**".into()
            ),
        ]
    );
}

#[test]
fn check_takes_a_token_glob_and_a_token_file_git_ignores() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(&HOME.replace(
        "[\"web/tokens.css\"]",
        "[\"web/*.css\", \"gen/tokens.css\", \"gen/*.scss\"]",
    ));
    put(&root, "gen/.gitignore", "*\n");
    put(&root, "gen/tokens.css", "x\n");
    put(&root, "gen/tokens.scss", "x\n");
    assert_eq!(
        problems(&root),
        [("tokens".into(), None, "gen/*.scss".into())]
    );
}

const BARE_HOME: &str = "document = \"docs/DESIGN.md\"\ngrade = \"forming\"\n\
                         graded_on = 2026-01-31\nreason = \"half looked at\"\n";

const LONG_DOCUMENT: &str = "\
## Tables

A row is one line,
**never** two.

1. **Rows breathe.** Give a row `--space-2`
   above and below.

   **Dense rows** drop to one step.

2. Numbers line up on the right, as
   the [ledger](ledger.md) does

**Empty lists.** Say what will be here.

- **Not a start**, since a bullet comes first.

```css
/* fenced */
# Fenced
```

<!--
## Commented
-->

## Table headings

Quiet.

### *Sorting*  a `Column` ##

One arrow.

# Colour

Two hues.
";

/// A project whose document is `document`, with nothing else declared.
fn documented(document: &str) -> (tempfile::TempDir, PathBuf) {
    let (tmp, root) = sandbox();
    put(&root, "docs/DESIGN.md", document);
    put(&root, ".claude/design.toml", BARE_HOME);
    (tmp, root)
}

/// The one passage opening with `name`.
fn passage(root: &Path, name: &str) -> Value {
    let shown = run(root, &["passages", "--opens", name], 0);
    let all = shown["passages"].as_array().unwrap();
    assert_eq!(all.len(), 1, "{name}");
    all[0].clone()
}

/// Each `kind name` in the outline of the first document.
fn outline(root: &Path) -> Vec<String> {
    let shown = run(root, &["passages", "--outline"], 0);
    shown["outline"][0]["passages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            format!(
                "{} {}",
                p["kind"].as_str().unwrap(),
                p["name"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn passage_starts_are_headings_numbered_items_and_bold_openings() {
    let (_tmp, root) = documented(LONG_DOCUMENT);
    assert_eq!(
        outline(&root),
        [
            "h2 Tables",
            "item 1. Rows breathe.",
            "bold Dense rows",
            "item 2. Numbers line up on the right, as the ledger does",
            "bold Empty lists.",
            "h2 Table headings",
            "h3 Sorting a Column",
            "h1 Colour",
        ]
    );
}

#[test]
fn passage_runs_to_the_next_start_of_its_rank_or_a_higher_one() {
    let (_tmp, root) = documented(LONG_DOCUMENT);
    for (name, kind, line, last) in [
        ("Tables", "h2", 1, "-->"),
        ("Rows breathe", "item", 6, "drop to one step."),
        ("dense rows", "bold", 9, "drop to one step."),
        ("Empty lists", "bold", 14, "-->"),
        ("Table headings", "h2", 27, "One arrow."),
        ("Colour", "h1", 35, "Two hues."),
    ] {
        let found = passage(&root, name);
        assert_eq!(found["kind"], json!(kind), "{name}");
        assert_eq!(found["line"], json!(line), "{name}");
        let text = found["text"].as_str().unwrap();
        assert!(text.ends_with(last), "{name}: {text}");
        assert_eq!(found["bytes"], json!(text.len()));
        assert!(found.get("left_out").is_none(), "{name}");
    }
}

#[test]
fn passage_names_ignore_case_marks_and_spaces() {
    let (_tmp, root) = documented(LONG_DOCUMENT);
    for (name, line) in [
        ("SORTING a column", 31),
        ("### Sorting  A `Column`", 31),
        ("**Rows breathe.** Give a row --space-2 above", 6),
        ("1. rows", 6),
        ("2.", 11),
        ("numbers line up on the right, as the ledger", 11),
    ] {
        assert_eq!(passage(&root, name)["line"], json!(line), "{name}");
    }
}

#[test]
fn passage_opens_by_every_name_the_outline_prints() {
    let unspaced = "\u{8868}\u{683c}\u{7684}\u{884c}".repeat(25);
    let (_tmp, root) = documented(&format!(
        "## #1 rule\n\nNothing scrolls.\n\n## {unspaced}\n\n1. {unspaced}\n\n## ?\n\nOpen.\n"
    ));
    let printed = outline(&root);
    assert_eq!(printed[0], "h2 #1 rule");
    assert_eq!(printed.len(), 4);
    for (entry, line) in printed.iter().zip([1, 5, 7, 9]) {
        let (_, name) = entry.split_once(' ').unwrap();
        assert_eq!(passage(&root, name)["line"], json!(line), "{name}");
    }
    assert_eq!(passage(&root, "### #1 rule")["line"], json!(1));
}

#[test]
fn passage_name_opening_several_is_refused_with_the_candidates() {
    let (_tmp, root) = documented(
        "# Card\n\n## Card heads\n\n## Card feet\n\n# Notes\n\n**Notes.** One.\n\n1. Card feet hide.\n",
    );
    assert_eq!(passage(&root, "card")["line"], json!(1), "a whole heading");
    assert_eq!(passage(&root, "Card feet")["line"], json!(5));
    let (kind, message) = refused(&root, &["passages", "--opens", "Notes"]);
    assert_eq!(kind, "validation");
    for candidate in [
        "\"Notes\" (docs/DESIGN.md:7)",
        "\"Notes.\" (docs/DESIGN.md:9)",
    ] {
        assert!(message.contains(candidate), "{message}");
    }
    for name in ["Car", "Buttons", "**", ""] {
        let (kind, message) = refused(&root, &["passages", "--opens", name]);
        assert_eq!(kind, "not_found", "{name}: {message}");
        assert!(message.contains("--outline"), "{message}");
    }
}

#[test]
fn passage_over_the_limit_is_cut_and_says_so() {
    let line = "a line of prose that goes on, caf\u{e9} by caf\u{e9}\n";
    let long = line.repeat(400);
    let (_tmp, root) = documented(&format!(
        "# Long\n\n{long}\n## First part\n\n{long}\n**Second** part.\n\n# After\n\n{}",
        "\u{e9}".repeat(10_000)
    ));
    let found = passage(&root, "Long");
    let text = found["text"].as_str().unwrap();
    let left_out = found["left_out"].as_u64().unwrap();
    let notice = format!("\n\n[cut here: {left_out} bytes left out]");
    let kept = text.strip_suffix(&notice).unwrap();
    assert!(kept.len() <= 12 * 1024 && kept.ends_with("caf\u{e9}"));
    assert_eq!(
        kept.len() as u64 + left_out,
        found["bytes"].as_u64().unwrap()
    );
    assert_eq!(found["inside"], json!(["First part", "Second"]));
    assert!(passage(&root, "After")["left_out"].as_u64().unwrap() > 7_000);
}

#[test]
fn passage_core_comes_first_and_none_twice() {
    let (_tmp, root) = project(HOME);
    put(&root, "docs/charts.md", "Axes\n====\n\nThin.\n");
    let args = [
        "passages",
        "--opens",
        "Axes",
        "--opens",
        "look",
        "--core",
        "--outline",
    ];
    let shown = run(&root, &args, 0);
    let passages = shown["passages"].as_array().unwrap();
    let names: Vec<_> = passages.iter().map(|p| p["name"].clone()).collect();
    assert_eq!(names, ["Look", "Axes"]);
    assert_eq!(passages[1]["document"], json!("docs/charts.md"));
    assert_eq!(shown["outline"][1]["document"], json!("docs/charts.md"));
    assert_eq!(shown["outline"][0]["bytes"], json!(DOCUMENT.len()));
}

#[test]
fn passage_reader_takes_any_markdown() {
    let (_tmp, root) = documented(
        "\u{feff}---\r\ntitle: Look\r\n# note\r\n---\r\n\r\n1. [Steps](#steps)\r\n\r\nSteps\r\n-----\r\n\r\n\
         1. ```sh\r\n   # not a heading\r\n   ```\r\n   1. nested\r\n2. Two\r\n\r\n\
         Write `<!--` as it is, since\r\n2024. was wrapped.\r\n\r\n## Last <!-- hidden -->\r\n",
    );
    assert_eq!(
        outline(&root),
        ["h2 Steps", "item 1. sh", "item 2. Two", "h2 Last"]
    );
    assert_eq!(passage(&root, "Two")["kind"], json!("item"));
    let (_tmp, root) = documented("no starts at all\n");
    assert_eq!(outline(&root), Vec::<String>::new());
}

#[test]
fn passage_reading_needs_a_declaration_a_document_and_a_flag() {
    let (_tmp, root) = sandbox();
    let (kind, message) = refused(&root, &["passages", "--outline"]);
    assert_eq!(kind, "not_found");
    assert!(message.contains(".claude/design.toml"), "{message}");
    put(&root, ".claude/design.toml", BARE_HOME);
    let (kind, message) = refused(&root, &["passages", "--core"]);
    assert_eq!(kind, "not_found");
    assert!(message.contains("docs/DESIGN.md"), "{message}");
    cli(&root).args(["design", "passages"]).assert().code(2);
}

#[test]
fn passage_names_in_the_declaration_are_checked() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    put(
        &root,
        "docs/DESIGN.md",
        "# Look one\n\n# Look two\n\n# Nothing\n",
    );
    assert_eq!(
        problems(&root),
        [
            ("core".into(), None, "Look".into()),
            ("firm".into(), None, "Nothing scrolls sideways".into()),
            (
                "passages".into(),
                Some("wording".into()),
                "Empty lists".into()
            ),
        ]
    );
    let report = run(&root, &["check"], 1);
    let detail = report["problems"][0]["detail"].as_str().unwrap();
    assert!(
        detail.contains("Look one") && detail.contains("Look two"),
        "{detail}"
    );
}

const PARTS: &str = "
## Choosing a part

| Job | Part | Not for | Use instead |
|---|:--|---|---|
| press | `Button` | a \\| b | `Link` |

Internal: `Backdrop`,
`Portal`
";

/// [`project`] with `parts` ending its document and `files` shared beside
/// `Button.svelte`.
fn parted(parts: &str, files: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let (tmp, root) = project(HOME);
    put(&root, "docs/DESIGN.md", &format!("{DOCUMENT}{parts}"));
    for file in files {
        put(&root, &format!("web/shared/{file}"), "x\n");
    }
    (tmp, root)
}

#[test]
fn parts_all_in_the_table_or_internal_pass() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = parted(PARTS, &["Backdrop.svelte", "deep/Portal.svelte", "util.js"]);
    assert_eq!(
        run(&root, &["check"], 0),
        json!({"ok": true, "declared": true, "problems": [], "warnings": []})
    );
}

#[test]
fn parts_missing_on_either_side_fail() {
    if !git_available() {
        return;
    }
    let table = PARTS.replace("`Button`", "`Knob`").replace(
        "\n\nInternal",
        "\n| choose | a list | | |\n| turn | `Knob` | | |\n\nInternal",
    );
    let (_tmp, root) = parted(&table, &["Backdrop.svelte", "Tabs.svelte"]);
    assert_eq!(
        problems(&root),
        [
            ("parts".into(), None, "Knob".into()),
            ("parts".into(), None, "choose".into()),
            ("parts".into(), None, "web/shared/Button.svelte".into()),
            ("parts".into(), None, "web/shared/Tabs.svelte".into()),
        ]
    );
}

#[test]
fn parts_passage_giving_no_single_table_fails() {
    if !git_available() {
        return;
    }
    for (parts, detail) in [
        (PARTS.replace("Not for", "Avoid"), ""),
        (format!("{PARTS}{PARTS}"), "heads 2 passages"),
    ] {
        let (_tmp, root) = parted(&parts, &[]);
        assert_eq!(
            problems(&root),
            [("parts".into(), None, "Choosing a part".into())]
        );
        let report = run(&root, &["check"], 1);
        let told = report["problems"][0]["detail"].as_str().unwrap();
        assert!(told.contains(detail), "{told}");
    }
}

#[test]
fn parts_with_no_table_to_hold_them_against_only_warn() {
    let (_tmp, root) = documented("# Look\n");
    let warned = |root: &Path| {
        let report = run(root, &["check"], 0);
        assert_eq!(report["problems"], json!([]));
        report["warnings"][0].as_str().unwrap().to_string()
    };
    assert!(warned(&root).contains("Choosing a part"));
    put(&root, "docs/DESIGN.md", PARTS);
    assert!(warned(&root).contains("`parts`"));
}

/// `path:line kind text` of each look `design looks` reports.
fn looks(root: &Path, paths: &[&str]) -> Vec<String> {
    let report = looks_report(root, paths);
    let rows = report["looks"].as_array().unwrap().iter();
    rows.map(|look| {
        let text = |key: &str| look[key].as_str().unwrap().to_string();
        let line = &look["line"];
        format!("{}:{line} {} {}", text("path"), text("kind"), text("text"))
    })
    .collect()
}

fn looks_report(root: &Path, paths: &[&str]) -> Value {
    let mut args = vec!["looks"];
    for path in paths {
        args.extend(["--path", path]);
    }
    run(root, &args, 0)
}

const SCREEN: &str = "\
<p class=\"text-[11px]\" style=\"color: #1a2b3c\">
<style>
  p { border: 1px solid var(--line); padding: calc(var(--space) * 2); }
  p { margin: 7px; } /* design-ok: lines up with the logo */
</style>
";

#[test]
fn looks_found_outside_the_tokens_and_shared_parts() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    put(&root, "web/tokens.css", ":root { --ink: #111; }\n");
    put(&root, "web/shared/Button.svelte", SCREEN);
    put(&root, "web/charts/Bars.svelte", SCREEN);
    put(&root, "qt/Main.qml", "Text {\n  font.pixelSize: 11\n}\n");
    put(&root, ".gitignore", "built/\n");
    put(&root, "built/out.css", "a { color: #222; }\n");
    put(&root, "docs/flows/x/mock.html", SCREEN);
    let bars = [
        "web/charts/Bars.svelte:1 class text-[11px]",
        "web/charts/Bars.svelte:1 colour #1a2b3c",
    ];
    let main = "qt/Main.qml:2 size font.pixelSize: 11";
    assert_eq!(looks(&root, &[]), [main, bars[0], bars[1]]);
    assert_eq!(looks(&root, &["web"]), bars);
    assert_eq!(looks(&root, &["web/**/*.svelte"]), bars);
    assert_eq!(looks(&root, &["qt/Main.qml", "qt"]), [main]);
    assert_eq!(looks(&root, &["docs"]).len(), 2);
}

#[test]
fn looks_in_a_token_file_with_brackets_or_doubled_slashes_are_exempt() {
    if !git_available() {
        return;
    }
    let tokens = r#"tokens = ["web/[theme]/tokens.css", "web//x/t.css"]"#;
    let home = HOME.replace(r#"tokens = ["web/tokens.css"]"#, tokens);
    let (_tmp, root) = project(&home);
    put(&root, "web/[theme]/tokens.css", ":root { --ink: #111; }\n");
    put(&root, "web/x/t.css", ":root { --ink: #222; }\n");
    put(&root, "web/y/t.css", "a { color: #333; }\n");
    assert_eq!(looks(&root, &[]), ["web/y/t.css:1 colour #333"]);
}

#[test]
fn looks_found_need_a_declaration_and_a_path_inside() {
    let (_tmp, root) = sandbox();
    let (kind, message) = refused(&root, &["looks"]);
    assert_eq!(kind, "not_found");
    assert!(message.contains(".claude/design.toml"), "{message}");
    let (_tmp, root) = project(HOME);
    let (kind, _) = refused(&root, &["looks", "--path", "../other"]);
    assert_eq!(kind, "validation");
}

#[test]
fn looks_unread_files_are_counted_by_ending() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    put(&root, "tui/src/draw.rs", "let ink = \"#fff\";\n");
    put(&root, "tui/src/pane.RS", "x\n");
    put(&root, "tui/Makefile", "x\n");
    let report = looks_report(&root, &["tui"]);
    assert_eq!(
        report,
        json!({"looks": [], "not_read": {"(none)": 1, ".rs": 2}, "warnings": []})
    );
    assert_eq!(looks_report(&root, &[])["not_read"], json!({}));
}

#[test]
fn looks_unread_for_another_reason_are_warned_of() {
    if !git_available() {
        return;
    }
    let (_tmp, root) = project(HOME);
    put(&root, "web/odd.css", "a { color: #fff; }\0");
    let report = looks_report(&root, &["web/odd.css", "web/nowhere"]);
    assert_eq!(report["looks"], json!([]));
    let warnings = report["warnings"].as_array().unwrap();
    let said = |words: &str| warnings.iter().any(|w| w.as_str().unwrap().contains(words));
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(said("web/odd.css") && said("web/nowhere"), "{warnings:?}");
}
