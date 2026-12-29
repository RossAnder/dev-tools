//! Black-box coverage for `plan page`: what the page of drawn directions and the
//! page of finished surfaces each show, over an invented library.

use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, flow_dir, git_command, parse_json_error_envelope,
    sandbox, seed_tasks, stdout_json,
};

/// Set to write the stored example afresh from what the verb gives.
const WRITE_EXAMPLE: &str = "PLAN_PAGE_WRITE_EXAMPLE";

const DOCUMENT: &str = "# Design\n\n## Choosing a part\n\n\
    | Job | Part | Not for | Use instead |\n|---|---|---|---|\n\
    | show many books at once | `BookRow` | one book | `BookCard` |\n\
    | choose one of a few filters | `SegmentedControl` | many | `Menu` |\n";

const OLD_LOANS: &str = "Loans\n Dune        due 3 May\n";
const NEW_LOANS: &str = "+- Loans ------------------+\n| Dune        due  3 May   |\n\
    | Emma        due <late>   |\n+--------------------------+\n";

/// The critic's note on a reading that compares the build with the old screen.
const WHOLE: &str = r#"
better = "{before}"
order = ["{before}", "{build}"]

[[candidate]]
letter = "{build}"
dull = true
particular = "the covers"
bolder = "let the shelf carry the page"

[[candidate]]
letter = "{before}"
dull = true
particular = "none"
bolder = "drop the grid lines"

[[state]]
name = "library-02"
better = "{before}"
order = ["{before}", "{build}"]
why = "the titles in {before} read first"

[[blocker]]
candidate = "{build}"
state = "library-02"
kind = "must-have"
text = "the title stays readable"
detail = "the <b>title</b> is cut"

[[part]]
candidate = "{build}"
part = "BookCard"
verdict = "forced"
instead = "BookRow"
why = "the reader compares years down a column"

[[part]]
candidate = "{build}"
part = "SegmentedControl"
verdict = "right"

[[remark]]
text = "the count is louder than the title"
change = "text-muted on the count"
"#;

/// The note on a reading of the build alone.
const ALONE: &str = "\n[[candidate]]\nletter = \"{build}\"\ndull = false\n\
    particular = \"the due dates stand in one column\"\nbolder = \"\"\n";

const DIRECTIONS: &str = r#"
better = "{shelf}"
order = ["{shelf}", "{today}", "{columns}"]

[[candidate]]
letter = "{shelf}"
dull = false
particular = "the shelf the covers stand on"
bolder = ""

[[candidate]]
letter = "{columns}"
dull = true
particular = "none"
bolder = "give one book the middle"

[[candidate]]
letter = "{today}"
dull = false
particular = "none"
bolder = ""

[[state]]
name = "library-02"
better = "{shelf}"
order = ["{shelf}", "{today}", "{columns}"]
why = "the covers are found by eye"
"#;

/// The note on the reading of the directions without today's screen.
const UNSEEN: &str = "\n[[candidate]]\nletter = \"{shelf}\"\ndull = false\n\
    particular = \"\"\nbolder = \"\"\n\
    [[candidate]]\nletter = \"{columns}\"\ndull = false\n\
    particular = \"\"\nbolder = \"\"\n";

struct Rig {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Rig {
    /// Milestone `M` with the surface `library`, which replaces a screen and
    /// has one state more than it, and the new surface `loans`, each built by a
    /// row whose builder left a note.
    fn new() -> Self {
        let (dir, root) = sandbox();
        assert!(
            git_command(&root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        let store = json!({
            "schema_version": TASKS_SCHEMA_VERSION,
            "milestones": [{ "id": "M", "rationale": "r", "surfaces": [
                {
                    "id": "library",
                    "job": "find one book among many & open it",
                    "replaces": true,
                    "paths": ["web/library/**"],
                    "states": [
                        { "name": "library-02", "shows": "four hundred books", "size": "1280x720" },
                        { "name": "library-none", "shows": "no books yet", "size": "1280x720" },
                    ],
                    "must_haves": [
                        { "text": "a count of the books", "by": "drafter" },
                        { "text": "the title stays readable", "by": "user" },
                    ],
                    "parts": [
                        { "use": "show many books at once", "part": "BookShelf", "how": "new",
                          "why": "covers are found by eye" },
                        { "use": "choose one of a few filters", "part": "SegmentedControl",
                          "how": "reused", "why": "the document names it" },
                    ],
                },
                {
                    "id": "loans",
                    "job": "see what is due back",
                    "states": [{ "name": "loans-01", "shows": "two loans", "size": "30x4" }],
                },
            ]}],
            "items": [row(1), row(2)],
            "specs": [
                { "ref": "row-1", "surface": "library" },
                { "ref": "row-2", "surface": "loans" },
            ],
        });
        seed_tasks(&root, &toml::to_string(&store).unwrap());
        let rig = Self { _dir: dir, root };
        rig.plan("");
        rig.write("docs/DESIGN.md", DOCUMENT);
        rig.write(
            ".claude/design.toml",
            "document = \"docs/DESIGN.md\"\ngrade = \"forming\"\ngraded_on = 2026-01-31\n\
             reason = \"r\"\ntokens = [\"web/tokens.css\"]\n",
        );
        rig.write("web/library/shelf.css", ".shelf { color: #c2552d; }\n");
        rig.write("web/library/shelf.ts", "export const rows = 2;\n");
        rig
    }

    fn plan(&self, more: &str) {
        let attempts = json!({ "attempt": [
            {
                "task": 1, "milestone": "M", "status": "done", "block": "present",
                "deviations": [
                    { "what": "the filters moved into the heading", "why": "the shelf needs the room" },
                    { "what": "BookCard stays", "why": "a row would hide the <cover>" },
                ],
                "new_patterns": ["BookShelf", "Ledge: the bar the covers stand on"],
            },
            { "task": 2, "milestone": "M", "status": "done", "block": "present" },
        ]});
        let text = format!(
            "schema_version = 11\n\n{}\n{more}",
            toml::to_string(&attempts).unwrap()
        );
        fs::write(flow_dir(&self.root, TASKS_SLUG).join("plan.toml"), text).unwrap();
    }

    fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn surface(surface: &str) -> String {
        format!(".implement-runs/{TASKS_SLUG}/ui/M/{surface}")
    }

    /// A capture of a surface, each file with its bytes, and nothing wrong in it.
    fn capture(&self, surface: &str, folder: &str, files: &[(&str, &[u8])]) {
        let dir = format!("{}/{folder}", Self::surface(surface));
        let mut measured = serde_json::Map::new();
        for (file, bytes) in files {
            self.write(&format!("{dir}/{file}"), bytes);
            measured.insert(file.rsplit_once('.').unwrap().0.to_string(), json!([]));
        }
        let measured = Value::Object(measured).to_string();
        self.write(&format!("{dir}/geometry.json"), measured);
    }

    /// Opens the round, writes the critic's note on each reading and reads it,
    /// giving back what `open` printed. A reading that lacks a candidate `whole`
    /// names is noted with `fewer`.
    fn judge(&self, surface: &str, round: &str, whole: &str, fewer: &str) -> Value {
        let verb = |verb: &str| {
            let done = cli(&self.root)
                .args(["plan", "critique", verb, "--slug", TASKS_SLUG])
                .args(["--milestone", "M", "--surface", surface, "--round", round])
                .assert()
                .success();
            stdout_json(&done)
        };
        let opened = verb("open");
        let key = format!("{}/round-{round}/key.toml", Self::surface(surface));
        let key: toml::Value =
            toml::from_str(&fs::read_to_string(self.root.join(key)).unwrap()).unwrap();
        for reading in key["reading"].as_array().unwrap() {
            let letters = reading["letters"].as_table().unwrap();
            let lettered = |note: &str| {
                letters
                    .iter()
                    .fold(note.to_string(), |note, (letter, name)| {
                        let name = name.as_str().unwrap();
                        note.replace(&format!("{{{name}}}"), letter.as_str())
                    })
            };
            let mut block = lettered(whole);
            if block.contains('{') {
                block = lettered(fewer);
            }
            self.write(
                &format!(
                    "docs/flows/{TASKS_SLUG}/notes/run/ui-M-{surface}-{round}-{}.md",
                    reading["number"]
                ),
                format!("A verdict.\n\n```toml ui-critique\n{block}```\n"),
            );
        }
        let read = verb("read");
        assert_eq!(read["unread"], json!([]), "{read}");
        opened
    }

    /// Both surfaces built once, judged, and captured again after the gate.
    fn finished() -> Self {
        let rig = Self::new();
        let (old, new, empty) = (old_library(), new_library(), empty_library());
        rig.capture("library", "before", &[("library-02.png", &old)]);
        for folder in ["round-1", "final"] {
            let files = [
                ("library-02.png", new.as_slice()),
                ("library-none.png", &empty),
            ];
            rig.capture("library", folder, &files);
            rig.capture("loans", folder, &[("loans-01.txt", NEW_LOANS.as_bytes())]);
        }
        rig.judge("library", "1", WHOLE, ALONE);
        rig.judge("loans", "1", WHOLE, ALONE);
        rig
    }

    fn page(&self, kind: &str) -> String {
        let done = cli(&self.root)
            .args(["plan", "page", "--slug", TASKS_SLUG])
            .args(["--milestone", "M", "--kind", kind])
            .assert()
            .success();
        let path = format!(".implement-runs/{TASKS_SLUG}/pages/M-{kind}.html");
        assert_eq!(stdout_json(&done)["path"], json!(path));
        fs::read_to_string(self.root.join(path)).unwrap()
    }

    fn refusal(&self, kind: &str) -> (String, String) {
        let refused = cli(&self.root)
            .args(["--error-format", "json", "plan", "page"])
            .args(["--slug", TASKS_SLUG, "--milestone", "M", "--kind", kind])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        let envelope = parse_json_error_envelope(&stderr);
        let text = |key: &str| envelope[key].as_str().unwrap().to_string();
        (text("kind"), text("message"))
    }
}

fn row(id: u32) -> Value {
    json!({
        "id": id, "ref": format!("row-{id}"), "title": "t", "effort": "S",
        "status": "done", "milestone": "M", "files": [format!("web/{id}.css")],
    })
}

/// Across in units of four pixels, down in pixels, and one of four colours.
type Block = (usize, usize, usize, usize, u8);

fn old_library() -> Vec<u8> {
    let mut blocks = vec![(0, 0, 320, 56, 2)];
    for row in 0..11 {
        blocks.push((20, 136 + 48 * row, 70 + 10 * (row % 4), 14, 2));
        blocks.push((225, 136 + 48 * row, 30, 14, 1));
        blocks.push((20, 168 + 48 * row, 280, 2, 1));
    }
    picture([0xf4f4f0, 0xc8ccd0, 0x5b6470, 0xffffff], &blocks)
}

fn new_library() -> Vec<u8> {
    let mut blocks = vec![
        (20, 72, 110, 40, 2),
        (15, 400, 290, 12, 2),
        (15, 640, 290, 12, 2),
    ];
    for (book, colour) in [1, 2, 3, 2, 1, 3, 2, 1, 2].into_iter().enumerate() {
        let short = 20 * (book % 3);
        blocks.push((20 + 31 * book, 180 + short, 25, 220 - short, colour));
        blocks.push((20 + 31 * book, 500 - short, 25, 140 + short, 4 - colour));
    }
    picture([0xf7f1e6, 0xc2552d, 0x2f4858, 0xe0b45c], &blocks)
}

fn empty_library() -> Vec<u8> {
    let blocks = [
        (20, 72, 110, 40, 2),
        (15, 400, 290, 12, 2),
        (110, 300, 100, 20, 1),
    ];
    picture([0xf7f1e6, 0xc2552d, 0x2f4858, 0xe0b45c], &blocks)
}

/// A PNG of 1280 by 720 with four colours. Its data is deflated with the fixed
/// codes and one kind of match, 258 bytes as they stand one row above.
fn picture(colours: [u32; 4], blocks: &[Block]) -> Vec<u8> {
    const WIDTH: usize = 320;
    const HEIGHT: usize = 720;
    const STRIDE: usize = WIDTH + 1;
    let mut rows = vec![0u8; STRIDE * HEIGHT];
    for &(x, y, width, height, colour) in blocks {
        for row in y..y + height {
            let from = row * STRIDE + 1 + x;
            rows[from..from + width].fill(colour * 0b0101_0101);
        }
    }

    let mut bits = Bits::default();
    bits.push(0b011, 3);
    let mut at = 0;
    while at < rows.len() {
        let is_as_above = at >= STRIDE
            && at + 258 <= rows.len()
            && (at..at + 258).all(|i| rows[i] == rows[i - STRIDE]);
        if is_as_above {
            bits.code(0b1100_0101, 8);
            bits.code(16, 5);
            bits.push(STRIDE as u32 - 257, 7);
            at += 258;
        } else {
            match u32::from(rows[at]) {
                byte @ 0..144 => bits.code(0x30 + byte, 8),
                byte => bits.code(0x190 + byte - 144, 9),
            }
            at += 1;
        }
    }
    bits.code(0, 7);
    let (mut low, mut high) = (1u32, 0u32);
    for byte in &rows {
        low = (low + u32::from(*byte)) % 65521;
        high = (high + low) % 65521;
    }
    let mut data = vec![0x78, 0x01];
    data.extend(bits.bytes);
    data.extend((high << 16 | low).to_be_bytes());

    let mut head = Vec::new();
    head.extend((WIDTH as u32 * 4).to_be_bytes());
    head.extend((HEIGHT as u32).to_be_bytes());
    head.extend([2, 3, 0, 0, 0]);
    let palette: Vec<u8> = colours
        .iter()
        .flat_map(|c| c.to_be_bytes()[1..].to_vec())
        .collect();
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, body) in [
        (b"IHDR", &head),
        (b"PLTE", &palette),
        (b"IDAT", &data),
        (b"IEND", &Vec::new()),
    ] {
        let named = [kind.as_slice(), body].concat();
        png.extend((body.len() as u32).to_be_bytes());
        png.extend(&named);
        png.extend(crc32(&named).to_be_bytes());
    }
    png
}

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    used: usize,
}

impl Bits {
    /// The lowest bit first, as deflate stores a number.
    fn push(&mut self, value: u32, count: usize) {
        for bit in 0..count {
            if self.used.is_multiple_of(8) {
                self.bytes.push(0);
            }
            let last = self.bytes.len() - 1;
            self.bytes[last] |= ((value >> bit & 1) as u8) << (self.used % 8);
            self.used += 1;
        }
    }

    /// The highest bit first, as deflate stores a Huffman code.
    fn code(&mut self, code: u32, count: usize) {
        for bit in (0..count).rev() {
            self.push(code >> bit & 1, 1);
        }
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            crc >> 1 ^ if crc & 1 == 1 { 0xedb8_8320 } else { 0 }
        })
    })
}

/// The part of `page` from the first `from` up to the next `to`.
fn between<'a>(page: &'a str, from: &str, to: &str) -> &'a str {
    let start = page.find(from).unwrap_or_else(|| panic!("no {from}"));
    let rest = &page[start..];
    &rest[..rest[from.len()..]
        .find(to)
        .map_or(rest.len(), |at| at + from.len())]
}

fn section<'a>(page: &'a str, surface: &str) -> &'a str {
    between(page, &format!("<section id=\"{surface}\">"), "</section>")
}

fn pictures(html: &str) -> usize {
    html.matches("src=\"data:image/png;base64,").count()
}

/// `page` with the time it was written left out.
fn undated(page: &str) -> String {
    let page = page.replace('\r', "");
    let time = between(&page, "<time>", "</time>").to_string();
    page.replace(&time, "<time>")
}

#[test]
fn finished_page_shows_each_state_beside_what_it_replaces() {
    let page = Rig::finished().page("finished");
    let library = section(&page, "library");
    let state = between(library, "<h3>library-02 ", "<h3>");
    assert_eq!(pictures(state), 2, "{state}");
    assert!(state.contains("The old screen</figcaption>"));
    assert!(state.contains("Worse than before"));
    assert!(state.contains("Round 1, reading 2: the titles in"));

    let new = between(library, "<h3>library-none ", "<h4>");
    assert_eq!(pictures(new), 1);
    assert!(new.contains("New: the old screen had no such state."));

    let loans = section(&page, "loans");
    assert!(loans.contains("| Emma        due &lt;late&gt;   |"));
    assert!(!loans.contains("The old screen"));
}

#[test]
fn finished_page_says_what_blocks_and_what_the_critic_thinks() {
    let page = Rig::finished().page("finished");
    let library = section(&page, "library");
    assert!(library.contains("The critic calls this surface dull."));
    assert!(library.contains("It is worse than the old screen."));
    assert!(library.contains("Worse than before in library-02."));
    assert!(library.contains("To make it bolder: let the shelf carry the page"));
    let blocks = between(library, "<h4>What still blocks</h4>", "<h3>");
    assert!(blocks.contains("a must-have of yours, “the title stays readable”"));
    assert!(blocks.contains("the &lt;b&gt;title&lt;/b&gt; is cut"));
    assert!(library.contains("the filters moved into the heading: the shelf needs the room"));

    let loans = section(&page, "loans");
    assert!(loans.contains("The critic does not call this surface dull."));
    assert!(between(loans, "What still blocks", "<h3>").contains("<p>Nothing.</p>"));
}

#[test]
fn finished_page_escapes_what_it_is_given_and_loads_nothing() {
    let page = Rig::finished().page("finished");
    assert!(page.contains("a row would hide the &lt;cover&gt;"));
    assert!(page.contains("find one book among many &amp; open it"));
    for raw in [
        "<cover>", "<late>", "<b>", "http:", "https:", "url(", "@import",
    ] {
        assert!(!page.contains(raw), "{raw}");
    }
    let loaded = page.matches("src=").count() + page.matches("<link").count();
    assert_eq!(loaded, pictures(&page));
}

#[test]
fn finished_page_lists_looks_outside_the_tokens_and_what_it_could_not_read() {
    let page = Rig::finished().page("finished");
    let library = section(&page, "library");
    let looks = &library[library.find("Looks written outside").unwrap()..];
    assert!(looks.contains("web/library/shelf.css:1"), "{looks}");
    assert!(looks.contains("#c2552d"));
    assert!(looks.contains("Could not be read for looks: 1 file ending in .ts."));
    assert!(section(&page, "loans").contains("names no file it is built from"));
}

#[test]
fn finished_page_says_when_the_critic_never_saw_a_picture() {
    let rig = Rig::finished();
    rig.write(
        &format!("{}/final/loans-01.txt", Rig::surface("loans")),
        OLD_LOANS,
    );
    fs::remove_file(
        rig.root
            .join(format!("{}/round-1/critique.json", Rig::surface("library"))),
    )
    .unwrap();
    rig.write(
        &format!("{}/final/geometry.json", Rig::surface("loans")),
        r#"{"loans-01":[{"kind":"overlap","locator":"nav > a","detail":"8x4 px"}]}"#,
    );
    let page = rig.page("finished");
    let loans = section(&page, "loans");
    assert!(loans.contains("Changed since the critic read it: loans-01."));
    let blocks = between(loans, "What still blocks", "<h3>");
    assert!(
        blocks.contains(
            "<strong>loans-01</strong>: a measured break, <code>nav &gt; a</code>: overlap: 8x4 px"
        ),
        "{blocks}"
    );
    assert!(!blocks.contains("<p>Nothing.</p>"), "{blocks}");
    let library = section(&page, "library");
    assert!(library.contains("No critic has read this surface."));
    assert!(!library.contains("<p>Nothing.</p>"));
}

#[test]
fn finished_page_leaves_out_a_surface_whose_old_screen_was_kept() {
    let rig = Rig::finished();
    rig.plan(
        "[[look]]\nmilestone = \"M\"\nat = 2026-11-06T12:30:00Z\nanswer = \"change\"\n\
         why = \"warmer\"\nsurfaces = [{ id = \"library\", answer = \"keep-old\" }, \
         { id = \"loans\", answer = \"change\" }]\n",
    );
    let page = rig.page("finished");
    let library = section(&page, "library");
    assert!(library.contains("You kept the old screen"));
    assert_eq!(pictures(library), 0);
    assert!(section(&page, "loans").contains("You asked for a change: warmer"));
}

#[test]
fn finished_page_needs_the_capture_after_the_gate() {
    let rig = Rig::new();
    let (kind, message) = rig.refusal("finished");
    assert_eq!(kind, "not_found");
    assert!(message.contains("library/final"), "{message}");
    let (kind, message) = rig.refusal("both");
    assert_eq!(kind, "validation");
    assert!(message.contains("directions or finished"), "{message}");
}

/// The example `self-test.sh` drives in a browser.
#[test]
fn finished_page_is_the_stored_example() {
    let page = Rig::finished().page("finished");
    let stored = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../claude/skills/ui-capture/fixtures/drive/plan-page.html");
    if std::env::var_os(WRITE_EXAMPLE).is_some() {
        fs::write(&stored, &page).unwrap();
    }
    let example = fs::read_to_string(&stored).unwrap_or_default();
    assert!(
        undated(&example) == undated(&page),
        "{} is not what the verb writes today: run this test once with {WRITE_EXAMPLE}=1",
        stored.display()
    );
}

#[test]
fn finished_parts_stand_beside_the_part_the_document_names() {
    let page = Rig::finished().page("finished");
    let parts = between(section(&page, "library"), "New parts and patterns", "<h4>");
    let row = between(parts, "<td>BookShelf</td>", "</tr>");
    assert!(row.contains("<strong>BookRow</strong>, for “show many books at once”"));
    assert_eq!(parts.matches("<td>BookShelf").count(), 1, "{parts}");
    let pattern = between(
        parts,
        "<td>Ledge: the bar the covers stand on</td>",
        "</tr>",
    );
    assert!(pattern.contains("No row is for this job."), "{pattern}");
    assert!(!parts.contains("SegmentedControl"));
}

#[test]
fn finished_parts_the_critic_objects_to_have_the_builders_answer() {
    let page = Rig::finished().page("finished");
    let library = section(&page, "library");
    let parts = between(library, "Parts the critic calls other than right", "<h4>");
    assert!(parts.contains("<td>BookCard</td>"));
    assert!(parts.contains("forced into a use it does not fit"));
    assert!(parts.contains("it would use <strong>BookRow</strong>"));
    assert!(parts.contains("<td>BookCard stays: a row would hide the &lt;cover&gt;</td>"));
    assert!(!parts.contains("SegmentedControl"));
}

#[test]
fn finished_parts_carried_over_name_the_round_that_said_them() {
    // It names no part.
    const LATER: &str = r#"
better = "{build}"
order = ["{build}", "{previous}", "{before}"]

[[candidate]]
letter = "{build}"
dull = false
particular = "the covers"
bolder = ""

[[candidate]]
letter = "{previous}"
dull = false
particular = "none"
bolder = ""

[[candidate]]
letter = "{before}"
dull = false
particular = "none"
bolder = ""

[[state]]
name = "library-02"
better = "{build}"
order = ["{build}", "{previous}", "{before}"]
why = "the titles read first"
"#;
    let rig = Rig::finished();
    // The state that stays has no word of its own, so only the part brings
    // round 1 into the legend.
    let files = [
        ("library-02.png", old_library()),
        ("library-none.png", empty_library()),
    ];
    let files = files.each_ref().map(|(name, png)| (*name, png.as_slice()));
    rig.capture("library", "final", &files);
    let opened = rig.judge("library", "after-0", LATER, ALONE);
    assert_eq!(opened["unchanged"], json!(["library-none"]));

    let page = rig.page("finished");
    let library = section(&page, "library");
    let parts = between(
        library,
        "Parts the critic calls other than right",
        "</table>",
    );
    let row = between(parts, "<td>BookCard</td>", "</tr>");
    assert!(
        row.contains("Round 1, reading 1: the reader compares years"),
        "{row}"
    );
    assert!(row.contains("Round 1, reading 2: "), "{row}");
    assert!(!row.contains("Round after-0"), "{row}");
    assert!(!parts.contains("SegmentedControl"));
    let legend = between(library, "What the critic's letters stand for", "</details>");
    for reading in ["Round after-0, reading 1: ", "Round 1, reading 1: "] {
        assert!(legend.contains(reading), "{legend}");
    }

    let path = format!("{}/round-after-0/critique.json", Rig::surface("library"));
    let critique = fs::read_to_string(rig.root.join(&path)).unwrap();
    let wordless = critique.replace("the reader compares years down a column", "");
    assert_ne!(wordless, critique);
    rig.write(&path, wordless);
    let page = rig.page("finished");
    let row = between(section(&page, "library"), "<td>BookCard</td>", "</tr>");
    assert!(row.contains("</strong>. Round 1, reading 1<br>"), "{row}");
}

/// The note on a first build nothing blocks.
const SOUND: &str = r#"
better = "{build}"
order = ["{build}", "{before}"]

[[candidate]]
letter = "{build}"
dull = true
particular = "one plain list"
bolder = "give the newest book room"

[[candidate]]
letter = "{before}"
dull = false
particular = "none"
bolder = ""

[[state]]
name = "library-02"
better = "{build}"
order = ["{build}", "{before}"]
why = "the list is read at a glance"

[[part]]
candidate = "{build}"
part = "BookCard"
verdict = "forced"
instead = "BookRow"
why = "a card for each line"
"#;

/// The note on a second build. `BEST` and `NEXT` stand for the builds in the
/// order the critic has them, or for letters.
const COMPARED: &str = r#"
better = "BEST"
order = ["BEST", "NEXT", "{before}"]

[[candidate]]
letter = "{build}"
dull = false
particular = "the shelf the covers stand on"
bolder = ""

[[candidate]]
letter = "{previous}"
dull = false
particular = "none"
bolder = ""

[[candidate]]
letter = "{before}"
dull = false
particular = "none"
bolder = ""

[[state]]
name = "library-02"
better = "BEST"
order = ["BEST", "NEXT", "{before}"]
why = "the covers <pull> the eye"

[[part]]
candidate = "{build}"
part = "Ledge"
verdict = "needless-new"
instead = "Divider"
why = "a line would do"
"#;

const GRIDS: [(&str, &[u8]); 2] = [
    ("library-02.txt", b"FIRST full"),
    ("library-none.txt", b"FIRST empty"),
];
const SECOND_GRIDS: [(&str, &[u8]); 2] = [
    ("library-02.txt", b"SECOND full"),
    ("library-none.txt", b"SECOND empty"),
];

fn prefers(best: &str, next: &str) -> String {
    COMPARED.replace("BEST", best).replace("NEXT", next)
}

/// `library` built twice, both builds saved and judged, with `landed` captured
/// after the gate. Round 2 also holds a capture at a size between the declared.
fn built_twice(second: &[(&str, &[u8])], note: &str, landed: &[(&str, &[u8])]) -> Rig {
    let rig = Rig::new();
    rig.capture("library", "before", &[("library-02.txt", b"OLD full")]);
    rig.capture("loans", "final", &[("loans-01.txt", NEW_LOANS.as_bytes())]);
    let between = ("library-02-900.txt", b"BETWEEN".as_slice());
    let second = [second, &[between]].concat();
    for (round, files, whole) in [("1", &GRIDS[..], SOUND), ("2", &second, note)] {
        rig.capture("library", &format!("round-{round}"), files);
        let patch = format!("{}/round-{round}/changes.patch", Rig::surface("library"));
        rig.write(&patch, "a patch\n");
        rig.judge("library", round, whole, ALONE);
    }
    rig.capture("library", "final", landed);
    rig
}

fn state_of<'a>(page: &'a str, name: &str) -> &'a str {
    between(
        section(page, "library"),
        &format!("<h3>{name} "),
        "<div class=\"state\">",
    )
}

/// Panics unless `texts` stand in `html` in this order.
fn assert_in_order(html: &str, texts: &[&str]) {
    let mut rest = html;
    for text in texts {
        let at = rest
            .find(text)
            .unwrap_or_else(|| panic!("no {text} in its place: {html}"));
        rest = &rest[at + text.len()..];
    }
}

#[test]
fn finished_page_shows_both_versions_of_a_surface() {
    let better = prefers("{build}", "{previous}");
    let worse = prefers("{previous}", "{build}");
    for (note, landed, texts, second) in [
        (
            &better,
            SECOND_GRIDS,
            ["SECOND", "FIRST"],
            "the version in place",
        ),
        (&worse, GRIDS, ["FIRST", "SECOND"], "the other version"),
    ] {
        let page = built_twice(&SECOND_GRIDS, note, &landed).page("finished");
        let library = section(&page, "library");
        let ahead = &library[..library.find("<h3>").unwrap()];
        // The critic's pick stands in the tree, whichever round it is.
        assert!(
            ahead.contains(
                "The critic prefers the version in place, for the reasons beside each state, \
                 and which one lands is your choice."
            ),
            "{ahead}"
        );
        assert!(!library.contains("first version"));

        let [now, other] = texts;
        let full = state_of(&page, "library-02");
        assert_in_order(
            full,
            &[
                "The critic prefers the version in place here.",
                "--across: 3",
                "The old screen<",
                "OLD full",
                "The version in place<",
                &format!("{now} full"),
                "The other version<",
                &format!("{other} full"),
                "Round 2, reading 1: the covers &lt;pull&gt; the eye",
                "Round 2, reading 2: ",
            ],
        );
        assert!(!full.contains("read at a glance"), "{full}");
        let empty = state_of(&page, "library-none");
        assert_in_order(
            empty,
            &[
                "did not compare the two versions here",
                "New: the old screen had no such state.",
                &format!("{now} empty"),
                &format!("{other} empty"),
            ],
        );
        assert!(!library.contains("BETWEEN"));

        let legend = between(library, "What the critic's letters stand for", "</details>");
        assert!(legend.contains(&format!("was {second}")), "{legend}");
        assert!(!legend.contains("the build"), "{legend}");
    }
}

#[test]
fn finished_page_after_a_pick_shows_the_picked_version_in_place() {
    let rig = built_twice(&SECOND_GRIDS, &prefers("{build}", "{previous}"), &GRIDS);
    // Until the pick is recorded the capture is compared with round 2.
    assert!(rig.page("finished").contains("Changed since the critic"));
    rig.plan(
        "[[look]]\nmilestone = \"M\"\nat = 2026-11-06T12:30:00Z\nanswer = \"change\"\n\
         why = \"the plain one\"\nsurfaces = [{ id = \"library\", answer = \"other-version\", \
         departures = [\"the list lost its <lines>\"], new_patterns = [\"Strip\"] }]\n",
    );
    let page = rig.page("finished");
    let library = section(&page, "library");
    assert!(library.contains("The critic prefers the other version, for the reasons"));
    assert!(!library.contains("Changed since the critic"), "{library}");
    assert_in_order(
        state_of(&page, "library-02"),
        &[
            "The version in place<",
            "FIRST",
            "The other version<",
            "SECOND",
        ],
    );
    let left = between(library, "Where the builder left the direction", "<h4>");
    assert!(left.contains("the list lost its &lt;lines&gt;"), "{left}");
    assert!(!library.contains("the filters moved into the heading"));
    let parts = between(library, "New parts and patterns", "<h4>");
    assert!(parts.contains("<td>Strip</td>"), "{parts}");
    assert!(!parts.contains("Ledge"), "{parts}");
}

#[test]
fn finished_versions_without_a_clear_difference_are_said_to_have_none() {
    // The letters change places between the two readings.
    let note = COMPARED
        .replace(
            "[\"BEST\", \"NEXT\", \"{before}\"]",
            "[\"a\", \"b\", \"c\"]",
        )
        .replace("BEST", "a");
    let page = built_twice(&SECOND_GRIDS, &note, &SECOND_GRIDS).page("finished");
    let library = section(&page, "library");
    assert!(library.contains(
        "The critic sees no clear difference between the two versions, and which one lands is \
         your choice."
    ));
    assert!(state_of(&page, "library-02").contains("sees no clear difference here"));
    assert!(!library.contains("The critic prefers"));
}

#[test]
fn finished_versions_never_compared_are_said_to_be_so() {
    let second = [GRIDS[0], SECOND_GRIDS[1]];
    let page = built_twice(&second, ALONE, &second).page("finished");
    let library = section(&page, "library");
    assert!(library.contains(
        "The critic did not compare the two versions, and which one lands is your choice."
    ));
    assert!(!library.contains("no clear difference between"));
    assert!(!library.contains("The critic prefers"));
    // A reading of one new state says nothing of the whole, so round 1's word stands.
    assert!(library.contains("The critic calls the version in place dull."));
    assert!(state_of(&page, "library-02").contains("The two versions were the same here"));
    assert!(state_of(&page, "library-none").contains("did not compare the two versions here"));
}

#[test]
fn finished_versions_leave_out_a_blocked_one() {
    let blocked = format!(
        "{}\n[[blocker]]\ncandidate = \"{{build}}\"\nstate = \"library-02\"\n\
         kind = \"must-have\"\ntext = \"the title stays readable\"\ndetail = \"cut\"\n",
        prefers("{build}", "{previous}")
    );
    let page = built_twice(&SECOND_GRIDS, &blocked, &GRIDS).page("finished");
    let library = section(&page, "library");
    assert!(state_of(&page, "library-02").contains("--across: 2"));
    assert!(library.contains("<figcaption>Finished</figcaption>"));
    for words in ["other version", "version in place", "SECOND"] {
        assert!(!library.contains(words), "{words}");
    }
}

#[test]
fn finished_page_tells_of_each_version_by_its_name() {
    let note = prefers("{build}", "{previous}");
    let page = built_twice(&SECOND_GRIDS, &note, &SECOND_GRIDS).page("finished");
    let library = section(&page, "library");
    assert_in_order(
        library,
        &[
            "The critic does not call the version in place dull.",
            "Particular to it: the shelf the covers stand on",
            "The critic calls the other version dull.",
            "Particular to it: one plain list",
            "To make it bolder: give the newest book room",
            "<h3>",
        ],
    );
    let parts = |version: &str| {
        let heading = format!("Parts the critic calls other than right: {version}<");
        between(library, &heading, "<h4>")
    };
    let now = parts("the version in place");
    assert!(now.contains("<td>Ledge</td>"), "{now}");
    assert!(now.contains("The builder's note gives none."), "{now}");
    assert!(!now.contains("BookCard"), "{now}");
    let other = parts("the other version");
    assert!(other.contains("<td>BookCard</td>"), "{other}");
    assert!(other.contains("Round 1, reading 1: a card for each line"));
    assert!(!other.contains("The builder's answer"), "{other}");
}

/// The critic's word on `library`, from `ahead` of its first state.
fn word_of(page: &str) -> &str {
    let library = section(page, "library");
    &library[..library.find("<h3>").unwrap()]
}

#[test]
fn finished_page_says_when_the_critic_would_rather_have_the_old_screen() {
    let preference = "better = \"BEST\"\norder = [\"BEST\", \"NEXT\", \"{before}\"]";
    let old_first = "better = \"{before}\"\norder = [\"{before}\", \"{build}\", \"{previous}\"]";
    let undecided = "better = \"none\"\norder = [\"{before}\", \"{build}\", \"{previous}\"]";
    let note = COMPARED
        .replacen(preference, old_first, 1)
        .replace(preference, undecided);

    let rig = built_twice(&SECOND_GRIDS, &note, &SECOND_GRIDS);
    let page = rig.page("finished");
    let word = word_of(&page);
    assert!(
        word.contains("The critic would rather have the old screen than the version in place."),
        "{word}"
    );
    // The first version, which the critic puts ahead of the old screen.
    assert_eq!(word.matches("would rather").count(), 1, "{word}");
    assert_eq!(word.matches("No state is clearly worse").count(), 1);

    // With no patch of the first version, one version is shown.
    let patch = format!("{}/round-1/changes.patch", Rig::surface("library"));
    fs::remove_file(rig.root.join(patch)).unwrap();
    let page = rig.page("finished");
    let word = word_of(&page);
    assert!(word.contains("The critic would rather have the old screen.<"));
    assert!(!word.contains("No state is clearly worse"), "{word}");
}

#[test]
fn finished_page_says_which_states_the_word_was_judged_on() {
    let rig = Rig::finished();
    let path = format!("{}/round-1/critique.json", Rig::surface("library"));
    let stored = fs::read_to_string(rig.root.join(&path)).unwrap();
    let judged = |judged_on: Value| {
        let mut critique: Value = serde_json::from_str(&stored).unwrap();
        critique["states"].as_array_mut().unwrap()[1]["new"] = json!(false);
        critique["judged_on"] = judged_on;
        rig.write(&path, critique.to_string());
        rig.page("finished")
    };
    let part = judged(json!(["library-02"]));
    assert!(word_of(&part).contains("That was judged on library-02 alone"));
    let whole = judged(json!(["library-02", "library-none"]));
    assert!(!word_of(&whole).contains("That was judged on"));
}

#[test]
fn finished_page_says_when_nobody_judged_the_whole() {
    let rig = Rig::finished();
    let path = format!("{}/round-1/critique.json", Rig::surface("library"));
    let stored = fs::read_to_string(rig.root.join(&path)).unwrap();
    let mut critique: Value = serde_json::from_str(&stored).unwrap();
    for key in ["dull", "against", "against_old", "worse_states"] {
        critique[key] = Value::Null;
    }
    rig.write(&path, critique.to_string());
    let page = rig.page("finished");
    let word = word_of(&page);
    assert!(word.contains("The critic did not judge the whole of this surface."));
    for claim in ["dull", "clearly worse"] {
        assert!(!word.contains(claim), "{claim}: {word}");
    }
}

fn drawn() -> Rig {
    let rig = Rig::new();
    let (old, new, empty) = (old_library(), new_library(), empty_library());
    let round = "round-directions";
    let today = format!("{round}/today");
    rig.capture("library", &today, &[("library-02.png", &old)]);
    for direction in ["shelf", "columns"] {
        let files = [
            ("library-02.png", new.as_slice()),
            ("library-none.png", &empty),
        ];
        rig.capture("library", &format!("{round}/{direction}"), &files);
    }
    rig
}

#[test]
fn directions_stand_beside_todays_screen_with_the_critics_word() {
    let rig = drawn();
    let opened = rig.judge("library", "directions", DIRECTIONS, UNSEEN);
    assert_eq!(opened["new_states"], json!(["library-none"]));

    let page = rig.page("directions");
    let library = section(&page, "library");
    let state = between(library, "<h3>library-02 ", "<h3>");
    assert_eq!(pictures(state), 3, "{state}");
    for caption in ["Today&#39;s screen", "Shelf", "Columns"] {
        assert!(
            state.contains(&format!("<figcaption>{caption}<")),
            "{caption}"
        );
    }
    assert!(state.contains("best first, shelf, today&#39;s screen, columns"));
    assert_eq!(
        pictures(between(library, "<h3>library-none ", "<details")),
        2
    );
    assert!(library.contains("New: today&#39;s screen has no such state."));
    let word = |name: &str| between(library, &format!("<strong>{name}</strong>"), "<p");
    assert!(word("shelf").contains("does not call it dull"));
    assert!(word("shelf").contains("the shelf the covers stand on"));
    assert!(word("columns").contains("calls it dull"));
    assert!(word("columns").contains("give one book the middle"));
    assert!(section(&page, "loans").contains("No direction is drawn for this surface."));
}

#[test]
fn directions_mark_the_drafters_must_haves_and_list_the_parts() {
    let page = drawn().page("directions");
    let library = section(&page, "library");
    let keep = between(library, "What it must keep", "<h4>");
    assert!(keep.contains("<li>the title stays readable</li>"), "{keep}");
    assert!(keep.contains("<li>a count of the books <span class=\"mark\">proposed by the drafter"));
    let parts = between(library, "<h4>Parts</h4>", "<h4>");
    assert!(parts.contains("<td>SegmentedControl</td><td>reused</td>"));
    assert!(library.contains("No critic has read these directions."));
}

#[test]
fn directions_page_needs_a_direction() {
    let (kind, message) = Rig::new().refusal("directions");
    assert_eq!(kind, "not_found");
    assert!(message.contains("round-directions/"), "{message}");
}
