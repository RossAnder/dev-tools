//! Black-box coverage for `tomlctl capture check` over capture directories
//! written the way a project's capture command writes them.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::common;
use common::{cli, parse_json_error_envelope, sandbox};

struct Capture {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    dir: PathBuf,
}

impl Capture {
    fn new() -> Self {
        let (tmp, root) = sandbox();
        let dir = root.join("out");
        fs::create_dir(&dir).unwrap();
        Self {
            _tmp: tmp,
            root,
            dir,
        }
    }

    /// A 1280x800 capture of `states`, with nothing wrong in it.
    fn clean(states: &[&str]) -> Self {
        let cap = Self::new();
        for state in states {
            cap.png(state, 1280, 800);
        }
        let all = |v: Value| Value::from_iter(states.iter().map(|s| (s.to_string(), v.clone())));
        cap.json("geometry.json", &all(json!([])));
        cap.json("capture.json", &all(json!({"size": [1280, 800]})));
        cap
    }

    /// A PNG as far as its IHDR chunk, which is all the check reads of a picture
    /// it compares with no other.
    fn png(&self, state: &str, width: u32, height: u32) {
        let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0]);
        fs::write(self.dir.join(format!("{state}.png")), bytes).unwrap();
    }

    fn json(&self, file: &str, value: &Value) {
        fs::write(self.dir.join(file), value.to_string()).unwrap();
    }

    /// Run the check, which must exit `code` and leave the directory as it was.
    fn check(&self, args: &[&str], code: i32) -> Value {
        let before = contents(&self.dir);
        let out = cli(&self.root)
            .args(["capture", "check", "--dir", self.dir.to_str().unwrap()])
            .args(args)
            .write_stdin("")
            .assert()
            .code(code);
        assert_eq!(contents(&self.dir), before, "the check wrote a file");
        let report: Value =
            serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON");
        assert_eq!(report["ok"], json!(code == 0), "{report}");
        report
    }
}

fn contents(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (p.clone(), fs::read(p).unwrap()))
        .collect()
}

/// `(state, kind, locator)` of each entry in one list of the report.
fn found<'a>(report: &'a Value, list: &str) -> Vec<(&'a str, &'a str, &'a str)> {
    report[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let field = |key: &str| e[key].as_str().unwrap();
            assert!(!field("detail").is_empty(), "{e}");
            (field("state"), field("kind"), field("locator"))
        })
        .collect()
}

#[test]
fn a_clean_capture_reports_nothing() {
    let cap = Capture::clean(&["library-01", "library-02"]);
    let want = json!({"ok": true, "states": 2, "faults": [], "breaks": [], "evidence": []});
    assert_eq!(cap.check(&[], 0), want);
}

#[test]
fn a_relative_directory_is_taken_from_the_repo_root() {
    let cap = Capture::clean(&["library-01"]);
    cli(&cap.root)
        .args(["capture", "check", "--dir", "out"])
        .write_stdin("")
        .assert()
        .success();
}

#[test]
fn a_named_state_that_was_not_captured_is_missing() {
    let cap = Capture::clean(&["library-01", "library-02"]);
    let report = cap.check(&["--state", "library-01", "--state", "library-09"], 1);
    assert_eq!(report["states"], 2);
    assert_eq!(found(&report, "faults"), [("library-09", "missing", "")]);
}

#[test]
fn only_the_named_states_are_judged() {
    let cap = Capture::clean(&["library-01", "library-02"]);
    cap.png("library-02", 10, 10);
    cap.check(&["--state", "library-01"], 0);
}

#[test]
fn a_picture_with_no_geometry_key_is_missing() {
    let cap = Capture::clean(&["library-01", "library-02"]);
    cap.json("geometry.json", &json!({"library-01": []}));
    let report = cap.check(&[], 1);
    let missing = |state| (state, "missing", "geometry.json");
    assert_eq!(found(&report, "faults"), [missing("library-02")]);

    fs::remove_file(cap.dir.join("geometry.json")).unwrap();
    let report = cap.check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [missing("library-01"), missing("library-02")]
    );
}

#[test]
fn an_empty_directory_is_a_fault() {
    let report = Capture::new().check(&[], 1);
    assert_eq!(found(&report, "faults"), [("", "missing", "")]);
}

#[test]
fn grids_alone_need_no_geometry() {
    let cap = Capture::new();
    fs::write(cap.dir.join("tui-01.txt"), "a row\n").unwrap();
    let report = cap.check(&[], 0);
    assert_eq!(report["states"], 1);
}

#[test]
fn a_directory_without_capture_json_is_told_and_no_fault() {
    let cap = Capture::clean(&["library-01"]);
    fs::remove_file(cap.dir.join("capture.json")).unwrap();
    let report = cap.check(&[], 0);
    assert_eq!(
        found(&report, "evidence"),
        [("", "not-read", "capture.json")]
    );
}

#[test]
fn a_picture_of_another_size_than_declared_is_a_fault() {
    let cap = Capture::clean(&["library-03"]);
    cap.png("library-03", 1280, 720);
    let report = cap.check(&[], 1);
    assert_eq!(
        report["faults"],
        json!([{
            "state": "library-03",
            "kind": "size",
            "locator": "",
            "detail": "picture is 1280x720, declared 1280x800",
        }])
    );
}

#[test]
fn logged_errors_and_covered_content_are_faults() {
    let cap = Capture::clean(&["library-01"]);
    cap.json(
        "capture.json",
        &json!({"library-01": {
            "size": [1280, 800],
            "errors": ["TypeError: rows is undefined"],
            "covered": [{"locator": "button.help", "detail": "covers text of td.price by 24x24"}],
        }}),
    );
    let report = cap.check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [
            ("library-01", "error-logged", ""),
            ("library-01", "covered", "button.help"),
        ]
    );
    assert_eq!(
        report["faults"][0]["detail"],
        "TypeError: rows is undefined"
    );
}

#[test]
fn geometry_entries_are_breaks_under_their_own_kind() {
    let cap = Capture::clean(&["library-01"]);
    let entry = |kind: &str| json!({"kind": kind, "locator": "td", "detail": "by 4"});
    cap.json(
        "geometry.json",
        &json!({"library-01": [entry("overlap"), entry("clipping")]}),
    );
    let report = cap.check(&[], 1);
    assert_eq!(found(&report, "faults"), []);
    assert_eq!(
        found(&report, "breaks"),
        [
            ("library-01", "overlap", "td"),
            ("library-01", "clipping", "td"),
        ]
    );
}

#[test]
fn alignment_and_truncation_are_told_and_block_nothing() {
    let cap = Capture::clean(&["library-01"]);
    cap.json(
        "capture.json",
        &json!({"library-01": {
            "size": [1280, 800],
            "alignment": [{"locator": "li", "detail": "left edge 7 px off its 4 peers"}],
            "truncated": [{"locator": "td.title", "detail": "shortened with an ellipsis"}],
        }}),
    );
    let report = cap.check(&[], 0);
    assert_eq!(
        found(&report, "evidence"),
        [
            ("library-01", "alignment", "li"),
            ("library-01", "truncated", "td.title"),
        ]
    );
}

#[test]
fn a_file_that_cannot_be_read_is_a_fault_naming_it() {
    let cap = Capture::clean(&["library-01"]);
    fs::write(cap.dir.join("library-01.png"), "<html>").unwrap();
    fs::write(cap.dir.join("geometry.json"), "{").unwrap();
    cap.json("capture.json", &json!({"library-01": {"size": "big"}}));
    let report = cap.check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [
            ("", "unreadable", "geometry.json"),
            ("library-01", "unreadable", "library-01.png"),
            ("library-01", "unreadable", "capture.json"),
        ]
    );
}

#[test]
fn a_directory_that_is_not_there_is_an_error() {
    let cap = Capture::new();
    let out = cli(&cap.root)
        .args(["--error-format", "json", "capture", "check"])
        .args(["--dir", "nowhere"])
        .write_stdin("")
        .assert()
        .code(1);
    assert!(out.get_output().stdout.is_empty());
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], "not_found");
}

/// A capture of one page taller than its window, `must_fit` left out unless
/// given.
fn tall(must_fit: Option<bool>) -> Capture {
    let cap = Capture::clean(&["library-02"]);
    let mut entry = json!({"size": [1280, 800], "content": [1280, 1432]});
    if let Some(must_fit) = must_fit {
        entry["must_fit"] = json!(must_fit);
    }
    cap.json("capture.json", &json!({"library-02": entry}));
    cap
}

#[test]
fn must_fit_in_capture_json_makes_a_tall_page_a_fault() {
    let report = tall(Some(true)).check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [("library-02", "did-not-fit", "")]
    );
    tall(Some(false)).check(&[], 0);
}

#[test]
fn must_fit_flag_makes_a_tall_page_a_fault() {
    let cap = tall(None);
    assert_eq!(found(&cap.check(&[], 0), "evidence"), []);
    let report = cap.check(&["--must-fit", "library-02"], 1);
    assert_eq!(
        found(&report, "faults"),
        [("library-02", "did-not-fit", "")]
    );
}

#[test]
fn must_fit_leaves_a_page_that_fits_alone() {
    let cap = Capture::clean(&["library-01"]);
    cap.json(
        "capture.json",
        &json!({"library-01": {"size": [1280, 800], "content": [1280, 800.4], "must_fit": true}}),
    );
    cap.check(&[], 0);
}

#[test]
fn must_fit_with_no_content_to_judge_is_told() {
    let cap = Capture::clean(&["library-01"]);
    let report = cap.check(&["--must-fit", "library-01"], 0);
    assert_eq!(
        found(&report, "evidence"),
        [("library-01", "not-read", "capture.json")]
    );
}

#[test]
fn must_fit_naming_a_state_never_captured_is_missing() {
    let cap = Capture::clean(&["library-01"]);
    let report = cap.check(&["--must-fit", "library-09"], 1);
    assert_eq!(found(&report, "faults"), [("library-09", "missing", "")]);
}

/// Check one grid, declared `size` when given.
fn grid(text: &str, size: Option<[usize; 2]>, code: i32) -> Value {
    let cap = Capture::new();
    fs::write(cap.dir.join("tui.txt"), text).unwrap();
    if let Some(size) = size {
        cap.json("capture.json", &json!({"tui": {"size": size}}));
    }
    cap.check(&[], code)
}

fn assert_quiet(text: &str) {
    let report = grid(text, None, 0);
    assert_eq!(
        found(&report, "evidence"),
        [("", "not-read", "capture.json")],
        "{text}"
    );
}

#[test]
fn grid_faults_in_the_shipped_grids_are_found() {
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../claude/skills/ui-capture/fixtures");
    let declared = fs::read_to_string(fixtures.join("tui-sizes.txt")).unwrap();
    let cap = Capture::new();
    let mut sizes = serde_json::Map::new();
    for line in declared.lines() {
        let (state, size) = line.split_once(' ').unwrap();
        let (columns, rows) = size.split_once('x').unwrap();
        let cells = |n: &str| n.parse::<usize>().unwrap();
        let file = format!("{state}.txt");
        fs::copy(fixtures.join("tui").join(&file), cap.dir.join(&file)).unwrap();
        sizes.insert(
            state.to_string(),
            json!({"size": [cells(columns), cells(rows)]}),
        );
    }
    cap.json("capture.json", &Value::Object(sizes));

    // tui-05 cuts a title with no ellipsis and tui-09 starts its rows low: both
    // are planted, and neither shows in the lines and columns of a grid.
    let report = cap.check(&[], 1);
    assert_eq!(report["states"], 9);
    assert_eq!(found(&report, "faults"), []);
    assert_eq!(
        report["breaks"],
        json!([{
            "state": "tui-07",
            "kind": "border",
            "locator": "row 6, column 80",
            "detail": "`a` where the rows above and below hold a border",
        }])
    );
    assert_eq!(
        report["evidence"],
        json!([{
            "state": "tui-02",
            "kind": "number-column",
            "locator": "row 7",
            "detail": "ends 1 cell right of its column",
        }])
    );
}

#[test]
fn grid_lines_that_do_not_meet_are_a_break() {
    for (text, locator) in [
        ("╭──╮\n│  │\n╭──╯\n", "row 3, column 1"),
        ("╭──╰\n│  │\n╰──╯\n", "row 1, column 4"),
        ("╭──╮\n│  \n╰──╯\n", "row 2, column 4"),
        ("┌──┐\n   │\n└──┘\n", "row 2, column 1"),
        // A box with a wrong corner over a line, and a rule run past a box.
        ("╰──╭───╰──╯\n   │   │\n   ╰───╯\n", "row 1, column 4"),
        ("╭──╮\n├──┤─\n╰──╯\n", "row 2, column 5"),
    ] {
        let report = grid(text, None, 1);
        let breaks = found(&report, "breaks");
        assert!(breaks.contains(&("tui", "border", locator)), "{report}");
        assert!(breaks.iter().all(|b| b.1 == "border"), "{report}");
    }
}

#[test]
fn grid_lines_that_end_or_cross_whole_are_left_alone() {
    for text in [
        // A border that ends.
        "│ a\n│ b\nc\nd\n",
        // A rule from border to border, and a separator that stops at one.
        "╭──────╮\n│a │ b │\n│──────│\n╰──────╯\n",
        // Joints of mixed weight, panels side by side and one above another.
        "┏━━┯━━┓╔══╗\n┃  │  ┃║  ║\n┠──┼──┨╟──╢\n┗━━┷━━┛╚══╝\n╭─────╮    \n╰─────╯    \n",
        // A title set into a border, and a tree.
        "╭─ 3 tasks ─╮\n│ ├─ a     │\n│ │  └─ b  │\n│ └─ c     │\n╰──────────╯\n",
        // A scrollbar over the right border.
        "╭──╮\n│  ▲\n│  ║\n│  █\n│  ║\n│  ▼\n╰──╯\n",
        // A popup with its top, then its bottom, on the border row of two panes.
        "╭────────╮╭────────╮\n│ a      ││ b      │\n╰────╭ Delete? ──╮─╯\n     │ y / n     │\n     ╰───────────╯\n",
        "     ╭ Delete? ──╮\n     │ y / n     ▲\n     │           █\n╭────╰───────────╯─╮\n│ a      ││ b      │\n╰────────╯╰────────╯\n",
        // A popup with its sides on the panes' sides.
        "╭───┬───╮\n│   ╭───╮\n│   │ ? │\n│   ╰───╯\n│   │   │\n╰───┴───╯\n",
        // A popup whose plain side hides what a joint or a corner reaches for.
        "╭───┬───╮\n│ ╭───╮ │\n│ │ ? │ │\n│ ╰───╯ │\n╰───┴───╯\n",
        "╭───╮\n│ ? │╮\n╰───╯│\n  ╰──╯\n",
    ] {
        assert_quiet(text);
    }
}

#[test]
fn grid_number_off_its_column_is_told() {
    for (text, locator, detail) in [
        ("a  10\nb 200\nc   3\nd  4\n", "row 4", "1 cell left"),
        (
            "a  1.5\nb 20%\nc 200\nd 1,000\ne 100\nf   3\n",
            "row 1",
            "1 cell right",
        ),
        ("a 10\nb  2\nc  3\nd    4\n", "row 4", "2 cells right"),
    ] {
        let report = grid(text, None, 0);
        let told: Vec<_> = report["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "number-column" && e["locator"] == locator)
            .collect();
        assert_eq!(told.len(), 1, "{report}");
        assert_eq!(told[0]["detail"], format!("ends {detail} of its column"));
    }
}

#[test]
fn grid_numbers_of_no_shared_column_are_left_alone() {
    for text in [
        // Two numbers make no column.
        "a 10\nb 20\nc   3\n",
        // Further off than two cells.
        "a 10\nb  2\nc  3\nd     4\n",
        // An empty row, or a border row, starts another table.
        "a 10\nb  2\nc  3\n\nd   4\n",
        "│ 10 │\n│  2 │\n│  3 │\n├─ x ─┤\n│   4 │\n",
        // Aligned on the left.
        "8  a\n9  b\n10 c\n11 d\n12 e\n",
        // Another column of the same row.
        "10 1\n20 2\n30 3\n40\n",
        // Digits inside a word.
        "a 10\nb  2\nc  3\nd v2.1\n",
    ] {
        assert_quiet(text);
    }
}

#[test]
fn width_of_one_long_row_is_a_break() {
    let report = grid("abcd\nabcde\nabcd\n", Some([4, 3]), 1);
    assert_eq!(found(&report, "faults"), []);
    assert_eq!(
        report["breaks"],
        json!([{
            "state": "tui",
            "kind": "row-width",
            "locator": "row 2",
            "detail": "5 cells wide, declared 4",
        }])
    );
}

#[test]
fn width_of_every_row_or_a_wrong_row_count_is_a_size_fault() {
    for (text, detail) in [
        ("abc\nabc\n", "every row is 3 cells wide, declared 4"),
        (
            "abc\nabcde\n",
            "every row is off: 3 to 5 cells wide, declared 4",
        ),
        ("abcd\nabcd\nabcde\n", "grid has 3 rows, declared 2"),
        ("", "grid has 0 rows, declared 2"),
    ] {
        let report = grid(text, Some([4, 2]), 1);
        let want = json!([{"state": "tui", "kind": "size", "locator": "", "detail": detail}]);
        assert_eq!(report["faults"], want);
        assert_eq!(found(&report, "breaks"), []);
    }
}

#[test]
fn width_counts_a_wide_character_as_two_cells() {
    let rows = [
        "漢字かなab",
        "ＡＢＣab  ",
        "✅ 🚀 done",
        // A joined family, a skin tone, an emoji style and a flag.
        "👨\u{200D}👩\u{200D}👧👍\u{1F3FD}❤\u{FE0F}🇫🇷ab",
        "e\u{0301}23456789a",
        "│✓ ● … ○ │",
    ];
    grid(&rows.join("\n"), Some([10, rows.len()]), 0);
}

#[test]
fn width_of_a_grid_beside_a_picture_is_not_judged() {
    let cap = Capture::clean(&["tui"]);
    fs::write(cap.dir.join("tui.txt"), "abcd\n").unwrap();
    cap.check(&[], 0);
}

/// Copy the capture as it stands to `before`, the directory to compare with.
fn keep_before(cap: &Capture) -> PathBuf {
    let before = cap.root.join("before");
    fs::create_dir(&before).unwrap();
    for (path, bytes) in contents(&cap.dir) {
        fs::write(before.join(path.file_name().unwrap()), bytes).unwrap();
    }
    before
}

const AGAINST: &[&str] = &["--against", "before"];

const WIDTH: usize = 200;

/// The columns and rows of a rectangle of pixels.
type Area = (std::ops::Range<usize>, std::ops::Range<usize>);

/// A grey picture, 200 by 100, whose pixels in each of `areas` are lighter by
/// that many shades.
fn grey(areas: &[(Area, u8)], compression: png::Compression) -> Vec<u8> {
    let mut pixels = vec![[17u8; 3]; WIDTH * 100];
    for ((columns, rows), shades) in areas {
        for row in rows.clone() {
            for column in columns.clone() {
                pixels[row * WIDTH + column] = [17 + shades; 3];
            }
        }
    }
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, WIDTH as u32, 100);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_compression(compression);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels.as_flattened()).unwrap();
    writer.finish().unwrap();
    file
}

/// The report on a plain picture captured again with `areas` lighter.
fn drawn_again(areas: &[(Area, u8)]) -> Value {
    let cap = Capture::new();
    cap.json("geometry.json", &json!({"a": []}));
    cap.json("capture.json", &json!({"a": {"size": [WIDTH, 100]}}));
    let picture = cap.dir.join("a.png");
    fs::write(&picture, grey(&[], png::Compression::Fast)).unwrap();
    keep_before(&cap);
    fs::write(&picture, grey(areas, png::Compression::Fast)).unwrap();
    cap.check(AGAINST, 0)
}

/// `count` areas of `width` by `height`, none touching another.
fn apart(count: usize, width: usize, height: usize, shades: u8) -> Vec<(Area, u8)> {
    (0..count)
        .map(|n| {
            let (x, y) = (n % 10 * 20, n / 10 * 10);
            ((x..x + width, y..y + height), shades)
        })
        .collect()
}

#[test]
fn against_names_every_state_but_the_changed_picture() {
    let cap = Capture::clean(&["a", "b", "c"]);
    keep_before(&cap);
    assert_eq!(cap.check(AGAINST, 0)["unchanged"], json!(["a", "b", "c"]));
    let mut picture = fs::read(cap.dir.join("b.png")).unwrap();
    picture.push(0);
    fs::write(cap.dir.join("b.png"), picture).unwrap();
    assert_eq!(cap.check(AGAINST, 0)["unchanged"], json!(["a", "c"]));
    let named = cap.check(&["--against", "before", "--state", "c"], 0);
    assert_eq!(named["unchanged"], json!(["c"]));
}

#[test]
fn against_a_difference_nobody_sees_is_told_and_is_no_change() {
    let mut corners = apart(60, 5, 3, 2);
    corners.extend(apart(8, 1, 1, 17));
    let report = drawn_again(&corners);
    assert_eq!(report["unchanged"], json!(["a"]));
    assert_eq!(
        report["evidence"],
        json!([{
            "state": "a",
            "kind": "faint-difference",
            "locator": "a.png",
            "detail": "taken as unchanged: pixels that differ from the earlier picture: 900, \
                       by at most 17 of 255 shades",
        }])
    );
}

#[test]
fn against_the_smallest_change_of_a_look_is_a_change() {
    for (what, areas) in [
        ("one shade of a hairline", vec![((0..WIDTH, 50..51), 1)]),
        ("one shade of a small dot", vec![((50..55, 50..55), 1)]),
        ("a few shades on the corners", apart(3, 3, 1, 3)),
        ("one pixel that stands out", apart(1, 1, 1, 33)),
    ] {
        let report = drawn_again(&areas);
        assert_eq!(report["unchanged"], json!([]), "{what}");
        assert_eq!(report["evidence"], json!([]), "{what}");
    }
}

#[test]
fn against_the_same_pixels_in_other_bytes_is_no_change() {
    let cap = Capture::new();
    cap.json("geometry.json", &json!({"a": []}));
    cap.json("capture.json", &json!({"a": {"size": [WIDTH, 100]}}));
    let [fast, high] = [png::Compression::Fast, png::Compression::High].map(|c| grey(&[], c));
    assert_ne!(fast, high);
    fs::write(cap.dir.join("a.png"), fast).unwrap();
    keep_before(&cap);
    fs::write(cap.dir.join("a.png"), high).unwrap();
    let report = cap.check(AGAINST, 0);
    assert_eq!(report["unchanged"], json!(["a"]));
    assert_eq!(report["evidence"], json!([]));
}

#[test]
fn against_a_changed_geometry_value_is_a_change() {
    let cap = Capture::clean(&["a", "b"]);
    let entry = json!({"kind": "overlap", "locator": "td", "detail": "by 4"});
    cap.json("geometry.json", &json!({"a": [entry], "b": []}));
    let before = keep_before(&cap);
    assert_eq!(cap.check(AGAINST, 1)["unchanged"], json!(["a", "b"]));
    fs::write(before.join("geometry.json"), r#"{"b": [], "a": []}"#).unwrap();
    assert_eq!(cap.check(AGAINST, 1)["unchanged"], json!(["b"]));
}

#[test]
fn against_a_side_that_lacks_the_state_or_its_geometry_is_a_change() {
    let cap = Capture::clean(&["a", "b", "c"]);
    let before = keep_before(&cap);
    fs::remove_file(before.join("a.png")).unwrap();
    fs::remove_file(cap.dir.join("b.png")).unwrap();
    let report = cap.check(&["--against", "before", "--state", "b", "--state", "c"], 1);
    assert_eq!(report["unchanged"], json!(["c"]));
    assert_eq!(cap.check(AGAINST, 0)["unchanged"], json!(["c"]));

    fs::write(before.join("geometry.json"), "{").unwrap();
    let report = cap.check(AGAINST, 0);
    assert_eq!(report["unchanged"], json!([]));
    assert_eq!(
        found(&report, "evidence"),
        [("", "not-read", "geometry.json")]
    );

    for dir in [&before, &cap.dir] {
        fs::remove_file(dir.join("geometry.json")).unwrap();
    }
    assert_eq!(cap.check(AGAINST, 1)["unchanged"], json!([]));
}

#[test]
fn against_compares_grids_that_have_no_geometry() {
    let cap = Capture::new();
    for state in ["tui-01", "tui-02"] {
        fs::write(cap.dir.join(format!("{state}.txt")), "a row\n").unwrap();
    }
    keep_before(&cap);
    fs::write(cap.dir.join("tui-02.txt"), "b row\n").unwrap();
    assert_eq!(cap.check(AGAINST, 0)["unchanged"], json!(["tui-01"]));
}

#[test]
fn against_a_directory_that_is_not_there_is_an_error() {
    let cap = Capture::clean(&["a"]);
    let out = cli(&cap.root)
        .args(["--error-format", "json", "capture", "check"])
        .args(["--dir", "out", "--against", "nowhere"])
        .write_stdin("")
        .assert()
        .code(1);
    assert!(out.get_output().stdout.is_empty());
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], "not_found");
}

/// A clean capture whose project holds `fixture` against the sample `real`.
fn shaped(fixture: &Value, real: &Value) -> Capture {
    let cap = Capture::clean(&["a"]);
    fs::create_dir(cap.root.join("fixtures")).unwrap();
    fs::write(cap.root.join("fixtures/rows.json"), fixture.to_string()).unwrap();
    fs::write(cap.root.join("real.json"), real.to_string()).unwrap();
    shapes(&cap, "./fixtures/*.json", "real.json");
    cap
}

fn shapes(cap: &Capture, fixture: &str, real: &str) {
    let config = format!(
        "command = \"none\"\n\n[[shapes]]\nfixture = \"{fixture}\"\nreal = \"{real}\"\nnote = \"x\"\n"
    );
    fs::write(cap.root.join(".claude/ui-capture.toml"), config).unwrap();
}

#[test]
fn shape_of_a_renamed_key_is_a_fault_naming_it() {
    let row = |key: &str| json!({"id": 1, key: "x"});
    let cap = shaped(
        &json!({"rows": [row("title"), row("name"), row("name")]}),
        &json!({"rows": [row("title")]}),
    );
    let report = cap.check(&[], 1);
    let fault = |path: &str, detail: &str| {
        json!({
            "state": "",
            "kind": "shape",
            "locator": format!("fixtures/rows.json: {path}"),
            "detail": detail,
        })
    };
    assert_eq!(
        report["faults"],
        json!([
            fault(
                "rows[1].title",
                "missing, and real.json holds it; the same at 1 more"
            ),
            fault("rows[1].name", "not a key of real.json; the same at 1 more"),
        ])
    );
}

#[test]
fn shape_of_a_value_of_another_type_is_a_fault() {
    let cap = shaped(
        &json!({"price": "12", "a.b": {"c": []}}),
        &json!({"price": 12.5, "a.b": {"c": {}}}),
    );
    let report = cap.check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [
            ("", "shape", "fixtures/rows.json: price"),
            ("", "shape", "fixtures/rows.json: [\"a.b\"].c"),
        ]
    );
    assert_eq!(
        report["faults"][0]["detail"],
        "string, and number in real.json"
    );

    let report = shaped(&json!([]), &json!({})).check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [("", "shape", "fixtures/rows.json")]
    );
}

#[test]
fn shape_that_agrees_reports_nothing() {
    for (fixture, real) in [
        (
            json!([{"a": 1, "b": null}, {"a": 2.5, "b": "x"}]),
            json!([{"a": 0, "b": "y"}, {"other": 1}]),
        ),
        (json!({"a": {"b": 1}}), json!({"a": null})),
        (json!({"a": [1, "x"]}), json!({"a": []})),
        (json!({"a": []}), json!({"a": [1]})),
    ] {
        let report = shaped(&fixture, &real).check(&[], 0);
        assert_eq!(found(&report, "evidence"), [], "{fixture} {real}");
    }
}

#[test]
fn shape_with_nothing_to_compare_is_not_passed_over() {
    let cap = shaped(&json!({}), &json!({}));
    fs::remove_file(cap.root.join("real.json")).unwrap();
    let report = cap.check(&[], 0);
    assert_eq!(found(&report, "evidence"), [("", "not-read", "real.json")]);

    fs::write(cap.root.join("real.json"), "{").unwrap();
    let report = cap.check(&[], 1);
    assert_eq!(found(&report, "faults"), [("", "unreadable", "real.json")]);

    fs::write(cap.root.join("real.json"), "{}").unwrap();
    shapes(&cap, "gone/*.json", "real.json");
    let report = cap.check(&[], 1);
    assert_eq!(found(&report, "faults"), [("", "missing", "gone/*.json")]);

    shapes(&cap, "fixtures/*.json", "../real.json");
    let report = cap.check(&[], 1);
    assert_eq!(
        found(&report, "faults"),
        [("", "unreadable", "../real.json")]
    );

    let config = ".claude/ui-capture.toml";
    for text in [
        "shapes = 1\n",
        "[[shapes]]\nfixture = \"*\"\n",
        "shapes = [",
    ] {
        fs::write(cap.root.join(config), text).unwrap();
        let report = cap.check(&[], 1);
        assert_eq!(found(&report, "faults"), [("", "unreadable", config)]);
    }
}

/// The version constant `name` in one of the shipped scripts.
fn shipped_version(script: &str, name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../claude/skills/ui-capture/scripts")
        .join(script);
    let text = fs::read_to_string(&path).unwrap();
    let start = format!("var {name} = '");
    text.lines()
        .find_map(|line| line.trim().strip_prefix(start.as_str())?.strip_suffix("';"))
        .unwrap_or_else(|| panic!("no {name} in {}", path.display()))
        .to_string()
}

#[test]
fn old_probe_is_told_and_the_shipped_versions_are_those_of_the_scripts() {
    for (script, name) in [
        ("geometry-probe.js", "PROBE_VERSION"),
        ("geometry-walker.js", "WALKER_VERSION"),
    ] {
        let shipped = shipped_version(script, name);
        let (kind, number) = shipped.rsplit_once('-').unwrap();
        let older = format!("{kind}-{}", number.parse::<u32>().unwrap() - 1);
        let cap = Capture::clean(&["a"]);
        let measured_by = |probe: &str| {
            cap.json(
                "capture.json",
                &json!({"a": {"size": [1280, 800], "probe": probe}}),
            );
            cap.check(&[], 0)["evidence"].clone()
        };
        assert_eq!(measured_by(&shipped), json!([]));
        assert_eq!(
            measured_by(&older),
            json!([{
                "state": "a",
                "kind": "old-probe",
                "locator": "",
                "detail": format!("measured by {older}, and the shipped script is {shipped}"),
            }])
        );
    }
}

#[test]
fn old_probe_says_nothing_of_a_script_that_is_not_shipped() {
    let cap = Capture::clean(&["a"]);
    for probe in ["own-0", "web-9999", "web", "web-x"] {
        cap.json(
            "capture.json",
            &json!({"a": {"size": [1280, 800], "probe": probe}}),
        );
        assert_eq!(found(&cap.check(&[], 0), "evidence"), [], "{probe}");
    }
}
