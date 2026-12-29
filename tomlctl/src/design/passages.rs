//! The passages of a design document. One starts at a heading, at a numbered
//! item or at a line opening in bold, runs to the next start of the same or a
//! higher rank, and is named by its opening words.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde_json::{Value as JsonValue, json};

use super::{DesignHome, literal};
use crate::convert::one_line;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::canonical_path;
use crate::io::strip_bom;
use crate::tasks::markdown::FenceState;

/// The most of one passage that is printed.
const LIMIT: usize = 12 * 1024;
/// The most of a passage's opening words its printed name holds.
const NAME_CHARS: usize = 80;

const ITEM: u8 = 7;
const BOLD: u8 = 8;

static HEADING: LazyLock<Regex> = LazyLock::new(|| literal(r"^ {0,3}(#{1,6})[ \t]+(.*\S)"));
static CLOSING_HASHES: LazyLock<Regex> = LazyLock::new(|| literal(r"(?:^|[ \t]+)#+$"));
static UNDERLINE: LazyLock<Regex> = LazyLock::new(|| literal(r"^ {0,3}(={2,}|-{2,})[ \t]*$"));
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| literal(r"^([0-9]{1,9})([.)])([ \t]+)(\S.*)$"));
static BULLET: LazyLock<Regex> = LazyLock::new(|| literal(r"^[-*+]([ \t]+)\S"));
static MARKERS: LazyLock<Regex> =
    LazyLock::new(|| literal(r"^[ \t]*(?:(?:[-*+]|[0-9]{1,9}[.)])[ \t]+)+"));
static BREAK: LazyLock<Regex> =
    LazyLock::new(|| literal(r"^(?:(?:-[ \t]*){3,}|(?:\*[ \t]*){3,}|(?:_[ \t]*){3,})$"));
static LINK: LazyLock<Regex> = LazyLock::new(|| literal(r"!?\[([^\]]*)\](?:\([^)]*\)|\[[^\]]*\])"));
/// An item of a table of contents, which would share its name with the heading
/// it links to.
static CONTENTS_ENTRY: LazyLock<Regex> = LazyLock::new(|| literal(r"^\[[^\]]*\]\(#[^)]*\)[ \t]*$"));
static QUOTE_MARKS: LazyLock<Regex> = LazyLock::new(|| literal(r"(?m)^[ \t]*(?:>[ \t]?)+"));
static FRONT_MATTER_KEY: LazyLock<Regex> = LazyLock::new(|| literal(r"^[A-Za-z_][\w-]*[ \t]*:"));

/// The documents of a design home, `document` first and then each of `also`.
pub(crate) struct Documents {
    documents: Vec<Document>,
}

struct Document {
    path: String,
    text: String,
    passages: Vec<Passage>,
}

struct Passage {
    rank: u8,
    /// The number of its first line, from 1.
    line: usize,
    name: String,
    /// Its text by [`key`], an item's both with its number and without.
    opens: Vec<String>,
    /// The openings that are the whole heading, item or bold opening.
    wholes: Vec<String>,
    text: String,
    /// The names of the passages inside it, in order.
    inside: Vec<String>,
}

impl Passage {
    fn kind(&self) -> String {
        match self.rank {
            ITEM => "item".to_string(),
            BOLD => "bold".to_string(),
            level => format!("h{level}"),
        }
    }

    /// Whether `other`, of the same document, starts within this passage.
    fn spans(&self, other: &Passage) -> bool {
        (self.line..self.line + self.text.lines().count()).contains(&other.line)
    }
}

/// One passage and the document it stands in.
#[derive(Clone, Copy)]
pub(crate) struct Found<'a> {
    document: &'a Document,
    passage: &'a Passage,
}

impl<'a> Found<'a> {
    pub(crate) fn text(&self) -> &'a str {
        &self.passage.text
    }

    pub(crate) fn name(&self) -> &'a str {
        &self.passage.name
    }

    /// `<document>:<line>`, which no two passages share.
    pub(crate) fn place(&self) -> String {
        format!("{}:{}", self.document.path, self.passage.line)
    }

    /// Whether `other` is this passage or stands inside it.
    pub(crate) fn holds(&self, other: &Found<'_>) -> bool {
        self.document.path == other.document.path && self.passage.spans(other.passage)
    }

    /// `{document, line, kind, name, bytes, text}`, and for a passage over the
    /// limit `left_out`, in bytes, and `inside`.
    fn to_json(self) -> JsonValue {
        let Found { document, passage } = self;
        let (kept, left_out) = cut(&passage.text);
        let mut shown = json!({
            "document": document.path,
            "line": passage.line,
            "kind": passage.kind(),
            "name": passage.name,
            "bytes": passage.text.len(),
            "text": kept,
        });
        if left_out > 0 {
            shown["text"] = json!(format!("{kept}\n\n[cut here: {left_out} bytes left out]"));
            shown["left_out"] = json!(left_out);
            shown["inside"] = json!(passage.inside);
        }
        shown
    }
}

/// Why a name means no passage.
pub(crate) enum Miss {
    Nothing,
    /// Each passage it opens, as its name and place.
    Several(Vec<String>),
}

impl Miss {
    /// To follow the name in a message.
    pub(crate) fn detail(&self) -> String {
        match self {
            Miss::Nothing => "opens no passage".to_string(),
            Miss::Several(all) => format!("opens {} passages: {}", all.len(), all.join(", ")),
        }
    }

    pub(crate) fn kind(&self) -> ErrorKind {
        match self {
            Miss::Nothing => ErrorKind::NotFound,
            Miss::Several(_) => ErrorKind::Validation,
        }
    }

    /// The `name` that missed, why, and what to do about it. A caller puts in
    /// front where the name stands.
    pub(crate) fn told(&self, name: &str) -> String {
        let hint = match self {
            Miss::Nothing => "`tomlctl design passages --outline` lists the names",
            Miss::Several(_) => "give more of its opening words",
        };
        format!("{name:?} {}; {hint}", self.detail())
    }
}

impl Documents {
    pub(crate) fn read(root: &Path, home: &DesignHome) -> Result<Self> {
        let mut seen = BTreeSet::new();
        let mut documents = Vec::new();
        for path in std::iter::once(&home.document).chain(&home.also) {
            let path = canonical_path(path);
            if !seen.insert(path.clone()) {
                continue;
            }
            let file = root.join(&path);
            let bytes = fs::read(&file).map_err(|e| {
                let kind = match e.kind() {
                    std::io::ErrorKind::NotFound => ErrorKind::NotFound,
                    _ => ErrorKind::Other,
                };
                tagged_err(kind, Some(file.clone()), format!("{path}: {e}"))
            })?;
            let text = String::from_utf8_lossy(&bytes);
            let text = strip_bom(&text).to_string();
            documents.push(Document {
                path,
                passages: split(&text),
                text,
            });
        }
        Ok(Self { documents })
    }

    /// The passage `name` means over all the documents.
    pub(crate) fn find(&self, name: &str) -> std::result::Result<Found<'_>, Miss> {
        // A heading may itself open with `#`, so the marks go only when the
        // name means nothing with them.
        match self.opened_by(name) {
            Err(Miss::Nothing) => self.opened_by(name.trim_start().trim_start_matches('#')),
            found => found,
        }
    }

    fn opened_by(&self, name: &str) -> std::result::Result<Found<'_>, Miss> {
        let wanted = key(name);
        let whole = trim_end_marks(&wanted);
        let has_words = !whole.is_empty();
        let mut opened = Vec::new();
        let mut wholes = Vec::new();
        for document in &self.documents {
            for passage in &document.passages {
                let found = Found { document, passage };
                let is_whole = has_words && passage.wholes.iter().any(|w| w == whole);
                if is_whole {
                    wholes.push(found);
                }
                // A printed name can be cut inside a word, or be marks alone.
                let is_opened = is_whole
                    || key(&passage.name) == wanted
                    || (has_words && passage.opens.iter().any(|text| opens_with(text, &wanted)));
                if is_opened {
                    opened.push(found);
                }
            }
        }
        match (opened.as_slice(), wholes.as_slice()) {
            ([], _) => Err(Miss::Nothing),
            ([one], _) | (_, [one]) => Ok(*one),
            (several, _) => Err(Miss::Several(
                several
                    .iter()
                    .map(|Found { document, passage }| {
                        format!("{:?} ({}:{})", passage.name, document.path, passage.line)
                    })
                    .collect(),
            )),
        }
    }

    /// The passages of the main document whose whole heading or bold opening is
    /// `title`.
    pub(crate) fn headed(&self, title: &str) -> Vec<Found<'_>> {
        let title = key(title);
        self.documents
            .iter()
            .take(1)
            .flat_map(|document| {
                document
                    .passages
                    .iter()
                    .map(move |passage| Found { document, passage })
            })
            .filter(|f| f.passage.rank != ITEM && f.passage.wholes.contains(&title))
            .collect()
    }

    /// The innermost passages `quote` stands in, over all the documents. Empty
    /// for one that stands outside every passage, `None` for one no document
    /// holds.
    pub(crate) fn quoting(&self, quote: &str) -> Option<Vec<Found<'_>>> {
        let mut found = Vec::new();
        let mut is_held = false;
        for document in &self.documents {
            if !says(&document.text, quote) {
                continue;
            }
            is_held = true;
            let holding: Vec<&Passage> = document
                .passages
                .iter()
                .filter(|passage| says(&passage.text, quote))
                .collect();
            for passage in &holding {
                let is_outer = holding
                    .iter()
                    .any(|other| other.line != passage.line && passage.spans(other));
                if !is_outer {
                    found.push(Found { document, passage });
                }
            }
        }
        is_held.then_some(found)
    }

    /// Per document, its size and every passage's name, kind and size.
    pub(crate) fn outline(&self) -> JsonValue {
        self.outline_without(&[])
    }

    /// [`Self::outline`] without the passages in `given` and all that stands
    /// inside them. A document with none left keeps its entry.
    pub(crate) fn outline_without(&self, given: &[Found<'_>]) -> JsonValue {
        let entry = |p: &Passage| json!({"kind": p.kind(), "name": p.name, "bytes": p.text.len()});
        self.documents
            .iter()
            .map(|document| {
                let left: Vec<JsonValue> = document
                    .passages
                    .iter()
                    .filter(|passage| {
                        let found = Found { document, passage };
                        !given.iter().any(|g| g.holds(&found))
                    })
                    .map(entry)
                    .collect();
                json!({
                    "document": document.path,
                    "bytes": document.text.len(),
                    "passages": left,
                })
            })
            .collect()
    }
}

/// The report on `found`, a passage named twice being given once.
pub(crate) fn report(found: &[Found<'_>]) -> JsonValue {
    let mut seen = BTreeSet::new();
    found
        .iter()
        .filter(|f| seen.insert((&f.document.path, f.passage.line)))
        .map(|f| f.to_json())
        .collect()
}

/// Whether `text` holds the words of `quote` in a row, whole ones, however
/// either is marked up, wrapped or cased.
pub(crate) fn says(text: &str, quote: &str) -> bool {
    let (text, quote) = (key(&unquoted(text)), key(&unquoted(quote)));
    !quote.is_empty()
        && text.match_indices(&quote).any(|(at, _)| {
            opens_with(&text[at..], &quote)
                && !(quote.starts_with(char::is_alphanumeric)
                    && text[..at].ends_with(char::is_alphanumeric))
        })
}

/// Whether two quotes are of the same words, compared as `says` reads them and
/// whatever marks stand before the first word or after the last.
pub(crate) fn same_quote(one: &str, two: &str) -> bool {
    let [one, two] = [one, two].map(|quote| key(&unquoted(quote)));
    let words = |key: &str| key.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    one == two || (!words(&one).is_empty() && words(&one) == words(&two))
}

/// `text` without its block-quote marks. They are known by opening a line, so
/// they have to go before the text is folded to one.
pub(crate) fn unquoted(text: &str) -> Cow<'_, str> {
    QUOTE_MARKS.replace_all(text, "")
}

/// Whether `text` starts with `words`, the last of them being a whole word.
fn opens_with(text: &str, words: &str) -> bool {
    text.strip_prefix(words).is_some_and(|rest| {
        !(words.ends_with(char::is_alphanumeric) && rest.starts_with(char::is_alphanumeric))
    })
}

/// `text` without its Markdown marks and with each run of space as one. An
/// underscore within a word is part of the word.
pub(super) fn plain(text: &str) -> String {
    let text = LINK.replace_all(text, "$1");
    let mut kept = String::with_capacity(text.len());
    let mut before = ' ';
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        let within = before.is_alphanumeric() && rest.peek().is_some_and(|n| n.is_alphanumeric());
        if !(matches!(c, '*' | '`' | '~' | '\\') || (c == '_' && !within)) {
            kept.push(c);
        }
        before = c;
    }
    one_line(&kept)
}

/// What two names are compared by.
pub(super) fn key(text: &str) -> String {
    plain(text).to_lowercase()
}

/// `**Cards.**` and `Cards` are the same opening.
fn trim_end_marks(key: &str) -> &str {
    key.trim_end_matches(|c: char| c.is_whitespace() || ".:;,!?-\u{2013}\u{2014}".contains(c))
}

/// The most of `text` within the limit, ending at a line when it can, and how
/// many bytes that leaves out.
fn cut(text: &str) -> (&str, usize) {
    if text.len() <= LIMIT {
        return (text, 0);
    }
    let mut end = LIMIT;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind('\n').unwrap_or(end);
    let kept = text[..end].trim_end();
    (kept, text.len() - kept.len())
}

/// The first words of `text`, themselves opening words the passage is found by.
fn short(text: &str) -> String {
    match text.char_indices().nth(NAME_CHARS) {
        None => text.to_string(),
        Some((end, _)) => {
            let end = text[..end].rfind(' ').unwrap_or(end);
            text[..end].to_string()
        }
    }
}

struct Start {
    line: usize,
    rank: u8,
    number: Option<String>,
    text: String,
    /// The bold words it opens with.
    lead: Option<String>,
}

fn split(source: &str) -> Vec<Passage> {
    let lines: Vec<&str> = source.lines().collect();
    let starts = starts(&visible(&lines));
    let names: Vec<String> = starts
        .iter()
        .map(|start| {
            let text = short(start.lead.as_ref().unwrap_or(&start.text));
            match &start.number {
                Some(number) => format!("{number} {text}"),
                None => text,
            }
        })
        .collect();
    starts
        .iter()
        .enumerate()
        .map(|(at, start)| {
            let next = starts[at + 1..]
                .iter()
                .position(|next| next.rank <= start.rank)
                .map_or(starts.len(), |ahead| at + 1 + ahead);
            let end = starts.get(next).map_or(lines.len(), |next| next.line);
            let numbered = |text: &str| {
                let bare = text.to_lowercase();
                let with = start.number.as_ref().map(|n| format!("{n} {bare}"));
                std::iter::once(bare).chain(with).collect::<Vec<_>>()
            };
            let wholes = std::iter::once(&start.text)
                .chain(&start.lead)
                .flat_map(|text| numbered(text))
                .map(|text| trim_end_marks(&text).to_string())
                .collect();
            Passage {
                rank: start.rank,
                line: start.line + 1,
                name: names[at].clone(),
                opens: numbered(&start.text),
                wholes,
                text: lines[start.line..end].join("\n").trim_end().to_string(),
                inside: names[at + 1..next].to_vec(),
            }
        })
        .collect()
}

/// Each line without the comments in it, `None` for one that is front matter or
/// belongs to a fenced block or a comment.
pub(super) fn visible(lines: &[&str]) -> Vec<Option<String>> {
    let mut shown = vec![None; front_matter(lines)];
    let mut fence = FenceState::default();
    let mut in_comment = false;
    for (at, line) in lines.iter().enumerate().skip(shown.len()) {
        if in_comment {
            in_comment = !line.contains("-->");
            shown.push(None);
            continue;
        }
        // An empty line is fenced only while a block is open. Outside one, a
        // block may open on the line of a list marker.
        let open = fence.consume("");
        let from = match MARKERS.find(line) {
            Some(markers) if !open => markers.end(),
            _ => 0,
        };
        if fence.consume(&line[from..]) {
            // The marker before an opening fence is still a list item's.
            shown.push((from > 0).then(|| line.to_string()));
            continue;
        }
        if let Some(rest) = line.trim_start().strip_prefix("<!--") {
            in_comment = !rest.contains("-->");
            shown.push(None);
            continue;
        }
        let (text, unclosed) = without_comments(line);
        // Within a paragraph a comment that never closes is ordinary text.
        in_comment = unclosed
            && lines[at + 1..]
                .iter()
                .take_while(|line| !line.trim().is_empty())
                .any(|line| line.contains("-->"));
        shown.push(Some(if unclosed && !in_comment {
            line.to_string()
        } else {
            text
        }));
    }
    shown
}

/// How many lines of YAML front matter the document opens with.
fn front_matter(lines: &[&str]) -> usize {
    let is_open = lines.first().is_some_and(|line| line.trim_end() == "---")
        && lines.get(1).is_some_and(|l| FRONT_MATTER_KEY.is_match(l));
    if !is_open {
        return 0;
    }
    lines[1..]
        .iter()
        .position(|line| matches!(line.trim_end(), "---" | "..."))
        .map_or(0, |close| close + 2)
}

/// `line` without its comments, and whether one is still open at its end. A
/// `<!--` in a code span is not a comment.
fn without_comments(line: &str) -> (String, bool) {
    let mut kept = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(['`', '<']) {
        let (before, from) = rest.split_at(at);
        kept.push_str(before);
        if let Some(comment) = from.strip_prefix("<!--") {
            match comment.find("-->") {
                Some(close) => rest = &comment[close + 3..],
                None => return (kept, true),
            }
            continue;
        }
        let ticks = from.len() - from.trim_start_matches('`').len();
        let taken = if ticks == 0 {
            1
        } else {
            code_span(from, ticks).unwrap_or(ticks)
        };
        kept.push_str(&from[..taken]);
        rest = &from[taken..];
    }
    kept.push_str(rest);
    (kept, false)
}

/// The length of the code span opening `text` with `ticks` backticks.
fn code_span(text: &str, ticks: usize) -> Option<usize> {
    let mut at = ticks;
    loop {
        at += text[at..].find('`')?;
        let run = text[at..].len() - text[at..].trim_start_matches('`').len();
        at += run;
        if run == ticks {
            return Some(at);
        }
    }
}

fn starts(lines: &[Option<String>]) -> Vec<Start> {
    let mut found = Vec::new();
    // The column the text of the open top-level list item stands at, 0 outside
    // a list.
    let mut content = 0;
    // The paragraph line just above, which a list or a bold opening may not
    // interrupt anywhere: wrapped prose can put `2024.` or `**not**` first.
    let mut above: Option<&str> = None;
    for (at, line) in lines.iter().enumerate() {
        let Some(line) = line.as_deref().filter(|line| !line.trim().is_empty()) else {
            above = None;
            continue;
        };
        let start = |rank, text: &str| Start {
            line: at,
            rank,
            number: None,
            text: plain(text),
            lead: None,
        };
        if let Some(heading) = HEADING.captures(line) {
            let title = CLOSING_HASHES.replace(&heading[2], "");
            let start = start(heading[1].len() as u8, &title);
            if !start.text.is_empty() {
                found.push(start);
            }
            (content, above) = (0, None);
            continue;
        }
        let text = line.trim();
        let indent = column(line);
        let numbered = NUMBERED.captures(text);
        let bullet = BULLET.captures(text);
        let is_break = BREAK.is_match(text) || UNDERLINE.is_match(line);
        let is_marker = numbered.is_some() || bullet.is_some();
        if indent < content && (is_break || (above.is_none() && !is_marker)) {
            content = 0;
        }
        let nested = content > 0 && indent >= content;
        let margin = if nested { content } else { 0 };
        let is_code = indent - margin > 3;
        if is_break || (is_code && above.is_none()) {
            above = None;
            continue;
        }
        let interrupts = above.is_none() || content > 0;
        let next = lines.get(at + 1).and_then(Option::as_deref);
        let underline = next
            .filter(|_| above.is_none() && !nested && !is_marker && !text.starts_with(['>', '|']))
            .and_then(|next| UNDERLINE.captures(next));
        if let Some(underline) = underline {
            let rank = if underline[1].starts_with('=') { 1 } else { 2 };
            found.push(start(rank, text));
        } else if is_code {
            // A wrapped line, however far in.
        } else if let Some(item) = numbered.filter(|item| interrupts || &item[1] == "1") {
            if !nested {
                let paragraph = paragraph(&item[4], &lines[at + 1..]);
                if !CONTENTS_ENTRY.is_match(&paragraph) {
                    found.push(Start {
                        number: Some(format!("{}{}", &item[1], &item[2])),
                        lead: bold_lead(&paragraph),
                        ..start(ITEM, &paragraph)
                    });
                }
                content = indent + item[1].len() + 1 + gap(&item[3]);
            }
        } else if let Some(bullet) = bullet {
            if !nested {
                content = indent + 1 + gap(&bullet[1]);
            }
        } else if text.starts_with(['>', '|']) {
            above = None;
            continue;
        } else if above.is_none_or(ends_a_sentence) {
            let paragraph = paragraph(text, &lines[at + 1..]);
            if let Some(lead) = bold_lead(&paragraph) {
                found.push(Start {
                    lead: Some(lead),
                    ..start(BOLD, &paragraph)
                });
            }
        }
        above = Some(line);
    }
    found
}

/// The column of the first character that is no space, a tab going to the next
/// multiple of four.
fn column(line: &str) -> usize {
    let mut column = 0;
    for c in line.chars() {
        match c {
            ' ' => column += 1,
            '\t' => column += 4 - column % 4,
            _ => break,
        }
    }
    column
}

/// The columns between a list marker and its text. More than four of them are
/// one, and then an indented block.
fn gap(space: &str) -> usize {
    if space.len() > 4 { 1 } else { space.len() }
}

/// Whether the text after a paragraph line begins anew: the line ends a
/// sentence or breaks hard.
fn ends_a_sentence(line: &str) -> bool {
    line.ends_with("  ")
        || line.ends_with('\\')
        || line
            .trim_end_matches(|c: char| c.is_whitespace() || "*_`)\"'\u{201d}\u{2019}".contains(c))
            .ends_with(['.', ':', ';', '!', '?'])
}

/// The paragraph `first` opens, its wrapped lines joined.
fn paragraph(first: &str, rest: &[Option<String>]) -> String {
    let mut text = first.to_string();
    for line in rest.iter().map_while(Option::as_deref) {
        let next = line.trim();
        let ends = next.is_empty()
            || next.starts_with(['>', '|'])
            || [&HEADING, &NUMBERED, &BULLET, &BREAK]
                .iter()
                .any(|p| p.is_match(next));
        if ends {
            break;
        }
        text.push(' ');
        text.push_str(next);
    }
    text
}

fn bold_lead(text: &str) -> Option<String> {
    let mark = ["**", "__"].into_iter().find(|m| text.starts_with(m))?;
    let rest = &text[mark.len()..];
    if rest.starts_with(char::is_whitespace) {
        return None;
    }
    let lead = plain(&rest[..rest.find(mark)?]);
    (!lead.is_empty()).then_some(lead)
}

#[cfg(test)]
mod tests {
    use super::{same_quote, says};

    #[test]
    fn quotes_are_the_same_by_their_whole_words() {
        let whole = "Well-known rules hold.";
        for other in [
            "> Well-known\n> rules hold.",
            "well-known **rules** hold",
            "- Well-known rules hold",
        ] {
            assert!(same_quote(whole, other), "{other}");
            assert!(same_quote(other, whole), "{other}");
        }
        for part in ["rules hold.", "known rules hold.", "Well-known rules"] {
            assert!(!same_quote(whole, part), "{part}");
        }
    }

    #[test]
    fn a_rule_wrapped_in_a_blockquote_is_found_with_and_without_its_marks() {
        let text = "Before it.\n\n> Nothing scrolls\n> sideways at any width.\n\nAfter it.\n";
        for quote in [
            "Nothing scrolls sideways at any width",
            "> Nothing scrolls\n> sideways at any width.",
            "scrolls\n  >sideways",
        ] {
            assert!(says(text, quote), "{quote}");
        }
        assert!(says("> > Nothing\n> > scrolls", "nothing scrolls"));
        assert!(!says(text, "Nothing scrolls at any width"));
        assert!(!says(text, ">"));
        assert!(says("a column > 600 px wide", "column > 600 px"));
    }
}
