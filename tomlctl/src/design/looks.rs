//! Looks written outside the token files and the shared parts: literal colours,
//! sizes and radii a new design would not reach. Each kind of file is read by
//! pattern, not parsed, so this is a report and never a verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde_json::{Value as JsonValue, json};

use super::{DesignHome, listed_on_disk, literal};
use crate::convert::one_line;
use crate::generated::PathGlob;
use crate::plan::claims::owns;
use crate::sweep::{DEFAULT_MAX_FILE_BYTES, Skip, SweepOptions, line_of, scan_file};

/// The `not_read` key of a file whose name has no ending.
const NO_ENDING: &str = "(none)";
/// Characters of a declaration shown before it is cut.
const SHOWN_CHARS: usize = 120;
/// How far back on its line a loose hex colour is judged from.
const CONTEXT_BYTES: usize = 200;

/// The looks in the files under `paths`, or in the whole project with none.
pub(crate) fn report(root: &Path, home: &DesignHome, paths: &[String]) -> Result<JsonValue> {
    // Flow records hold mocks, which are no screens of the project. Naming one
    // with a path still reads it.
    let exclude = if paths.is_empty() {
        SweepOptions::default().exclude
    } else {
        Vec::new()
    };
    let listed = listed_on_disk(root, &exclude)?;
    let mut warnings = listed.warnings;
    if listed.skipped_outside > 0 {
        warnings.push(format!(
            "{} files lead out of the repository through a link and were not read",
            listed.skipped_outside
        ));
    }
    let files: BTreeSet<&String> = if paths.is_empty() {
        listed.files.iter().collect()
    } else {
        let mut asked = BTreeSet::new();
        for path in paths {
            // A bracket may be part of a name, as in `[slug]`, so a path is
            // taken as written before it is taken as a glob.
            let glob = PathGlob::new(path).ok();
            let under: Vec<&String> = listed
                .files
                .iter()
                .filter(|file| owns(path, file) || glob.as_ref().is_some_and(|g| g.matches(file)))
                .collect();
            if under.is_empty() {
                warnings.push(format!(
                    "--path {path:?} matches no file git tracks or would track"
                ));
            }
            asked.extend(under);
        }
        asked
    };

    let exempt = |file: &str| {
        let mut globs = home.tokens.iter().chain(&home.parts);
        globs.any(|glob| glob.matches(file))
    };
    let mut looks = Vec::new();
    let mut not_read: BTreeMap<String, usize> = BTreeMap::new();
    for file in files.into_iter().filter(|file| !exempt(file)) {
        let ending = Path::new(file)
            .extension()
            .map(|ending| format!(".{}", ending.to_string_lossy().to_lowercase()));
        let Some(syntax) = ending.as_deref().and_then(Syntax::of) else {
            if !paths.is_empty() {
                let ending = ending.unwrap_or_else(|| NO_ENDING.to_string());
                *not_read.entry(ending).or_default() += 1;
            }
            continue;
        };
        let text = match scan_file(&root.join(file), DEFAULT_MAX_FILE_BYTES) {
            Ok(read) => String::from_utf8_lossy(&read.bytes).into_owned(),
            Err(skip) => {
                let why = match skip {
                    Skip::Unreadable => "it could not be opened",
                    Skip::Oversize => "it is too large",
                    Skip::Binary => "it is binary",
                };
                warnings.push(format!("{file} was not read: {why}"));
                continue;
            }
        };
        looks.extend(find(syntax, text).into_iter().map(|look| {
            json!({
                "path": file,
                "line": look.line,
                "kind": look.kind.as_str(),
                "text": look.text,
            })
        }));
    }
    Ok(json!({
        "looks": looks,
        "not_read": not_read,
        "warnings": warnings,
    }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Syntax {
    Css,
    /// `.scss` and `.less`, which also have `//` comments.
    Sass,
    /// Markup or script with styles in blocks, attributes, objects and classes.
    Markup,
    Qml,
}

impl Syntax {
    /// By a lowercase ending with its dot, `None` for a file that is not read.
    fn of(ending: &str) -> Option<Self> {
        match ending {
            ".css" => Some(Self::Css),
            ".scss" | ".less" => Some(Self::Sass),
            ".svelte" | ".vue" | ".jsx" | ".tsx" | ".html" | ".astro" => Some(Self::Markup),
            ".qml" => Some(Self::Qml),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Colour,
    Size,
    Radius,
    /// A utility class with a value of its own, as `text-[11px]`.
    Class,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Colour => "colour",
            Kind::Size => "size",
            Kind::Radius => "radius",
            Kind::Class => "class",
        }
    }

    fn of_property(name: &str) -> Self {
        if name.to_lowercase().ends_with("radius") {
            Kind::Radius
        } else {
            Kind::Size
        }
    }
}

struct Look {
    line: u64,
    kind: Kind,
    text: String,
}

static ALLOWED: LazyLock<Regex> =
    LazyLock::new(|| literal(r"(?m)(?:^|[^\w-])design-ok(?:$|[^\w-])"));
static COMMENT: LazyLock<Regex> = LazyLock::new(|| literal(r"(?s)/\*.*?\*/|<!--.*?-->|//[^\n]*"));
static STYLE: LazyLock<Regex> = LazyLock::new(|| literal(r"(?is)<style\b([^>]*)>(.*?)</style\s*>"));
static INDENTED: LazyLock<Regex> = LazyLock::new(|| literal(r"(?i)\b(?:sass|styl|stylus)\b"));

/// A call whose value follows a token when an argument of it is one.
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r"(?im)(?:^|[^\w-])((?:var|theme|token|calc|clamp|min|max|color-mix|rgba?|hsla?|oklch)\()",
    )
});
static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| literal(r"\bvar\(|\b(?:theme|token)\(|--[A-Za-z]|[$@][\w{]"));
/// Arithmetic on a preprocessor variable, as `$space + 2px`.
static SUM: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r"[$@][\w-]+(?:\s*[*+]\s*|\s+-\s+)[\d.]+[a-z%]*|[\d.]+[a-z%]*(?:\s*[*+]\s*|\s+-\s+)[$@][\w-]+",
    )
});

static CLASS: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r##"(?m)(?:^|[\s"'`:!{(,])(-?[a-z][a-z0-9-]*-\[([^\]\s]+)\](?:/[\w.%]+)?|\[([a-z-]+:[^\]\s]+)\])"##,
    )
});
static COLOUR_CALL: LazyLock<Regex> =
    LazyLock::new(|| literal(r"(?im)(?:^|[^\w-])((?:rgba?|hsla?|oklch)\()"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| literal(r"(?:^|[^\w])\d"));
static SIZE: LazyLock<Regex> =
    LazyLock::new(|| literal(r"(?i)(?:^|[^\w.#-])(-?(?:\d+(?:\.\d+)?|\.\d+))(px|rem|em)\b"));

const CSS_SIZED: &str = r"font-size|font|padding(?:-[a-z]+)*|margin(?:-[a-z]+)*|(?:row-|column-|grid-|grid-row-|grid-column-)?gap|border(?:-[a-z]+)*-radius|radius";
static SIZED: LazyLock<Regex> = LazyLock::new(|| literal(&format!("(?i)^(?:{CSS_SIZED})$")));
/// A property in an attribute, a style object or a block of CSS in a script.
static LOOSE_SIZED: LazyLock<Regex> = LazyLock::new(|| {
    literal(&format!(
        r#"(?m)(?:^|[^\w$@-])({CSS_SIZED}|fontSize|padding[A-Z]\w*|margin[A-Z]\w*|(?:row|column|grid|gridRow|gridColumn)Gap|border(?:[A-Z][a-z]+)*Radius)["']?\s*[:=]\s*\{{?\s*"#
    ))
});
/// Before a hex word that is an address or a selector.
static LINKED: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r##"(?i)(?:\b(?:href|hash|id)["']?\s*[:=!]=*\s*\{?|\b(?:to|for)=\{?|(?:\$|\bquerySelector(?:All)?|\bclosest|\bmatches)\()\s*["'`]?$"##,
    )
});
/// Before a hex word that belongs to a property holding a colour.
static COLOURED: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r#"(?i)(?:--[\w-]+|[\w-]*(?:colou?r|background|border|outline|shadow|fill|stroke|gradient)[\w-]*)["']?\s*[:=(][^;<>]*$"#,
    )
});

static QML_COLOUR: LazyLock<Regex> =
    LazyLock::new(|| literal(r"(?m)(?:^|\W)(?:property\s+color\s+\w+|color|\w*Color)\s*:\s*"));
static QML_WORD: LazyLock<Regex> = LazyLock::new(|| literal(r#""[A-Za-z]+""#));
static QML_CALL: LazyLock<Regex> = LazyLock::new(|| literal(r"\bQt\.(?:rgba|hsla|hsva)\("));
static QML_SIZED: LazyLock<Regex> = LazyLock::new(|| {
    literal(
        r"(?m)(?:^|\W)((?:font\.)?(?:pixelSize|pointSize)|radius|(?:top|bottom)(?:Left|Right)Radius)\s*:\s*",
    )
});

fn find(syntax: Syntax, text: String) -> Vec<Look> {
    let mut page = Page::new(text);
    let whole = 0..page.shown.len();
    match syntax {
        Syntax::Css | Syntax::Sass => {
            page.drop_comments(whole.clone(), syntax);
            page.settle_tokens();
            page.classes();
            page.sheet(whole);
        }
        Syntax::Markup => {
            page.drop_comments(whole.clone(), syntax);
            let blocks: Vec<(Range<usize>, bool)> = STYLE
                .captures_iter(&page.shown)
                .filter_map(|found| Some((found.get(2)?.range(), INDENTED.is_match(&found[1]))))
                .collect();
            for (block, _) in &blocks {
                page.drop_comments(block.clone(), Syntax::Css);
            }
            page.settle_tokens();
            page.classes();
            for (block, indented) in blocks {
                if indented {
                    continue;
                }
                page.sheet(block.clone());
                blank(&mut page.code, block, ' ');
            }
            page.loose_colours(whole);
            page.loose_sizes();
        }
        Syntax::Qml => {
            page.drop_comments(whole.clone(), syntax);
            page.loose_hex(whole);
            page.qml();
        }
    }
    page.into_looks()
}

/// One file while it is searched. `shown` and `code` keep every byte offset and
/// line of the file, so a place found in one is the same place in the other.
struct Page {
    /// The file without its comments.
    shown: String,
    /// `shown` without what was settled already: values that follow a token, and
    /// looks reported before.
    code: String,
    newlines: Vec<usize>,
    allowed: BTreeSet<u64>,
    /// By offset.
    found: Vec<(usize, Kind, String)>,
}

impl Page {
    fn new(text: String) -> Self {
        let newlines: Vec<usize> = memchr::memchr_iter(b'\n', text.as_bytes()).collect();
        let allowed = text
            .lines()
            .zip(1..)
            .filter(|(line, _)| ALLOWED.is_match(line))
            .map(|(_, number)| number)
            .collect();
        Self {
            code: text.clone(),
            shown: text,
            newlines,
            allowed,
            found: Vec::new(),
        }
    }

    fn into_looks(mut self) -> Vec<Look> {
        self.found.sort_by_key(|(at, _, _)| *at);
        self.found
            .into_iter()
            .map(|(at, kind, text)| Look {
                line: line_of(&self.newlines, at),
                kind,
                text,
            })
            .collect()
    }

    fn is_allowed(&self, at: usize) -> bool {
        self.allowed.contains(&line_of(&self.newlines, at))
    }

    fn add(&mut self, kind: Kind, range: Range<usize>) {
        if !self.is_allowed(range.start) {
            let text = squeezed(&self.shown[range.clone()]);
            self.found.push((range.start, kind, text));
        }
    }

    fn drop_comments(&mut self, within: Range<usize>, syntax: Syntax) {
        let mut from = within.start;
        while let Some(found) = COMMENT.find_at(&self.shown[..within.end], from) {
            let range = found.range();
            let before = &self.shown[within.start..range.start];
            // `image/*`, `https://` and `url(//host)` open no comment.
            let apart = before
                .chars()
                .next_back()
                .is_none_or(|c| c.is_whitespace() || "{}()[];,>".contains(c));
            let opens = match found.as_str().as_bytes() {
                [b'<', ..] => syntax == Syntax::Markup,
                [b'/', b'/', ..] => syntax != Syntax::Css && apart && !in_url(before),
                _ => matches!(syntax, Syntax::Css | Syntax::Sass) || apart,
            };
            if opens {
                blank(&mut self.shown, range.clone(), ' ');
                blank(&mut self.code, range.clone(), ' ');
                from = range.end;
            } else {
                from = range.start + 1;
            }
        }
    }

    /// Takes the values built from a token out of `code`.
    fn settle_tokens(&mut self) {
        let mut from = 0;
        while let Some(call) = CALL.captures_at(&self.code, from).and_then(|c| c.get(1)) {
            let range = call.range();
            from = range.end;
            let Some(end) = closing(&self.code, range.end - 1) else {
                continue;
            };
            let name = call.as_str().trim_end_matches('(').to_lowercase();
            let arguments = &self.code[range.end..end - 1];
            let follows = match name.as_str() {
                "var" => true,
                // A script may define its theme in a call of this name.
                "theme" | "token" => !arguments.contains('{'),
                _ => TOKEN.is_match(arguments),
            };
            if follows {
                blank(&mut self.code, range.start..end, '~');
                from = end;
            }
        }
        let sums: Vec<Range<usize>> = SUM.find_iter(&self.code).map(|m| m.range()).collect();
        for sum in sums {
            blank(&mut self.code, sum, '~');
        }
    }

    fn classes(&mut self) {
        let mut own = Vec::new();
        for class in CLASS.captures_iter(&self.code) {
            let (Some(whole), Some(value)) = (class.get(1), class.get(2).or(class.get(3))) else {
                continue;
            };
            // `min-[900px]:` is a condition on the class after it.
            if self.code[whole.end()..].starts_with(':') {
                continue;
            }
            let value = value.as_str().replace('_', " ");
            let coloured = value
                .char_indices()
                .any(|(at, _)| hex(&value, at).is_some())
                || COLOUR_CALL.is_match(&value);
            if coloured || sizes(&value).next().is_some() {
                own.push(whole.range());
            }
        }
        for range in own {
            self.add(Kind::Class, range.clone());
            blank(&mut self.code, range, '~');
        }
    }

    /// The statements of a stylesheet.
    fn sheet(&mut self, within: Range<usize>) {
        let mut statements = Vec::new();
        let bytes = self.code.as_bytes();
        let (mut start, mut at) = (within.start, within.start);
        let (mut depth, mut quote) = (0usize, None);
        while at < within.end {
            let byte = bytes[at];
            match (quote, byte) {
                (Some(_), b'\\') => at += 1,
                (Some(open), _) if byte == open || byte == b'\n' => quote = None,
                (Some(_), _) => {}
                (None, b'"' | b'\'') => quote = Some(byte),
                (None, b'(') => depth += 1,
                (None, b')') => depth = depth.saturating_sub(1),
                // `#{$name}` and `@{name}` stand for a word.
                (None, b'{') if at > start && matches!(bytes[at - 1], b'#' | b'@') => {
                    let end = bytes[at..within.end].iter().position(|b| *b == b'}');
                    at += end.unwrap_or(0);
                }
                (None, b'{' | b'}') => {
                    statements.push((start..at, byte == b'{'));
                    (start, depth) = (at + 1, 0);
                }
                (None, b';') if depth == 0 => {
                    statements.push((start..at, false));
                    start = at + 1;
                }
                _ => {}
            }
            at += 1;
        }
        statements.push((start..within.end, false));
        for (statement, opens) in statements {
            self.statement(statement, opens);
        }
    }

    /// `opens` is a statement before a `{`: a selector, or an at-rule.
    fn statement(&mut self, range: Range<usize>, opens: bool) {
        let text = &self.code[range.clone()];
        let start = range.start + (text.len() - text.trim_start().len());
        let rule = text.trim_start().starts_with('@');
        if opens && !rule {
            return;
        }
        let colon = text.find(':').map(|at| range.start + at);
        let value = match colon {
            _ if rule => start,
            Some(colon) => colon + 1,
            None => return,
        };
        let name = colon.map_or("", |colon| self.shown[start..colon].trim());
        let name = SIZED.is_match(name).then(|| name.to_string());
        self.colour_calls(value..range.end);
        self.hex_colours(value..range.end, |_, _| true);
        if let Some(name) = name {
            self.sized(&name, value..range.end);
        }
    }

    /// One look for a declaration, at the first literal size in it.
    fn sized(&mut self, name: &str, value: Range<usize>) {
        let at = sizes(&self.code[value.clone()])
            .map(|at| value.start + at)
            .find(|at| !self.is_allowed(*at));
        if let Some(at) = at {
            self.declared(name, value, at);
        }
    }

    fn declared(&mut self, name: &str, value: Range<usize>, at: usize) {
        let shown = squeezed(&format!("{name}: {}", &self.shown[value]));
        self.found.push((at, Kind::of_property(name), shown));
    }

    fn colour_calls(&mut self, within: Range<usize>) {
        let calls: Vec<Range<usize>> = COLOUR_CALL
            .captures_iter(&self.code[within.clone()])
            .filter_map(|call| call.get(1))
            .filter_map(|call| {
                let start = within.start + call.start();
                let end = closing(&self.code, within.start + call.end() - 1)?;
                // A function of the project's own is called with names.
                NUMBER
                    .is_match(&self.code[within.start + call.end()..end])
                    .then_some(start..end)
            })
            .collect();
        for call in calls {
            self.add(Kind::Colour, call.clone());
            blank(&mut self.code, call, '~');
        }
    }

    /// The hex colours `accept` takes, asked with the text and the place in it.
    fn hex_colours(&mut self, within: Range<usize>, accept: impl Fn(&str, &Range<usize>) -> bool) {
        let found: Vec<Range<usize>> =
            memchr::memchr_iter(b'#', &self.code.as_bytes()[within.clone()])
                .map(|at| within.start + at)
                .filter_map(|at| Some(at..hex(&self.code, at)?))
                .filter(|range| accept(&self.code, range))
                .collect();
        for range in found {
            self.add(Kind::Colour, range);
        }
    }

    fn loose_colours(&mut self, within: Range<usize>) {
        self.colour_calls(within.clone());
        self.loose_hex(within);
    }

    /// Outside a stylesheet `#add` may be an address, a selector or an issue
    /// number, so a hex word counts when it is a whole string or belongs to a
    /// property that holds a colour.
    fn loose_hex(&mut self, within: Range<usize>) {
        self.hex_colours(within, |code, range| {
            let line = code[..range.start].rfind('\n').map_or(0, |at| at + 1);
            let mut from = line.max(range.start.saturating_sub(CONTEXT_BYTES));
            while !code.is_char_boundary(from) {
                from += 1;
            }
            let before = &code[from..range.start];
            if LINKED.is_match(before) {
                return false;
            }
            let quote = before.chars().next_back().filter(|c| is_quote(*c));
            quote.is_some_and(|quote| code[range.end..].starts_with(quote))
                || COLOURED.is_match(before)
        });
    }

    fn loose_sizes(&mut self) {
        let found: Vec<(String, Range<usize>)> = LOOSE_SIZED
            .captures_iter(&self.code)
            .filter_map(|found| {
                let start = found.get(0)?.end();
                Some((found[1].to_string(), loose_value(&self.code, start)))
            })
            .collect();
        for (name, value) in found {
            self.sized(&name, value);
        }
    }

    fn qml(&mut self) {
        let mut colours: Vec<Range<usize>> = QML_CALL
            .find_iter(&self.code)
            .filter_map(|call| {
                let end = closing(&self.code, call.end() - 1)?;
                let arguments = &self.code[call.end()..end];
                let plain = !arguments.contains(|c: char| c.is_alphabetic());
                (plain && NUMBER.is_match(arguments)).then_some(call.start()..end)
            })
            .collect();
        for property in QML_COLOUR.find_iter(&self.code) {
            let value = &self.code[property.end()..qml_end(&self.code, property.end())];
            for word in QML_WORD.find_iter(value) {
                // Anywhere else, as after `==`, the word is no colour.
                let before = value[..word.start()].trim_end().chars().next_back();
                if before.is_none_or(|c| "?:".contains(c)) && word.as_str() != "\"transparent\"" {
                    colours.push(property.end() + word.start()..property.end() + word.end());
                }
            }
        }
        for colour in colours {
            self.add(Kind::Colour, colour);
        }

        let sized: Vec<(String, Range<usize>)> = QML_SIZED
            .captures_iter(&self.code)
            .filter_map(|found| {
                let start = found.get(0)?.end();
                Some((found[1].to_string(), start..qml_end(&self.code, start)))
            })
            .collect();
        for (name, value) in sized {
            // A number on its own or in a choice; one in a sum follows whatever
            // it is added to.
            let own = self.code[value.clone()].split(['?', ':']).any(|part| {
                let part = part.trim().trim_matches(['(', ')']).trim();
                part.starts_with(|c: char| c.is_ascii_digit() || c == '.')
                    && part.parse::<f64>().is_ok_and(|n| n != 0.0 && n != 1.0)
            });
            if own && !self.is_allowed(value.start) {
                self.declared(&name, value.clone(), value.start);
            }
        }
    }
}

/// Overwrites `range` with `fill`, keeping its length and its line ends.
fn blank(text: &mut String, range: Range<usize>, fill: char) {
    let filled: String = text[range.clone()]
        .bytes()
        .map(|byte| if byte == b'\n' { '\n' } else { fill })
        .collect();
    text.replace_range(range, &filled);
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '`')
}

/// Whether `before` ends just inside `url(`, space and an opening quote aside.
fn in_url(before: &str) -> bool {
    let before = before.trim_end();
    let before = before.strip_suffix(is_quote).unwrap_or(before);
    before
        .trim_end()
        .as_bytes()
        .last_chunk()
        .is_some_and(|tail: &[u8; 4]| tail.eq_ignore_ascii_case(b"url("))
}

/// On one line, cut when long.
fn squeezed(text: &str) -> String {
    let text = one_line(text);
    match text.char_indices().nth(SHOWN_CHARS) {
        Some((cut, _)) => format!("{}...", &text[..cut]),
        None => text,
    }
}

/// The end of the call whose `(` stands at `open`, its `)` included.
fn closing(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (at, byte) in text.as_bytes().iter().enumerate().skip(open) {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            b';' => return None,
            _ => {}
        }
    }
    None
}

/// The end of the hex colour starting at `at`, `None` when none does.
fn hex(text: &str, at: usize) -> Option<usize> {
    let digits = text[at..].strip_prefix('#')?;
    let length = digits.bytes().take_while(u8::is_ascii_hexdigit).count();
    let end = at + 1 + length;
    let before = &text[..at];
    let joined = |c: char| c.is_alphanumeric() || "_-".contains(c);
    let apart = !before.ends_with(|c: char| joined(c) || "&./".contains(c))
        && !text[end..].starts_with(joined)
        && !in_url(before);
    (matches!(length, 3 | 4 | 6 | 8) && apart).then_some(end)
}

/// Where each literal size stands, but for 0 and the 1px of a hairline.
fn sizes(value: &str) -> impl Iterator<Item = usize> + '_ {
    SIZE.captures_iter(value).filter_map(|size| {
        let number = size.get(1)?;
        let amount = number.as_str().parse::<f64>().ok()?.abs();
        let hairline = amount == 1.0 && size[2].eq_ignore_ascii_case("px");
        (amount != 0.0 && !hairline).then_some(number.start())
    })
}

/// The value starting at `start` in an attribute or a style object, without the
/// quotes around it.
fn loose_value(text: &str, start: usize) -> Range<usize> {
    let bytes = text.as_bytes();
    let string_end = |open: usize| {
        let rest = &bytes[open + 1..];
        let end = rest.iter().position(|b| *b == bytes[open] || *b == b'\n');
        open + 1 + end.unwrap_or(rest.len())
    };
    if bytes.get(start).is_some_and(|b| is_quote(*b as char)) {
        return start + 1..string_end(start);
    }
    let mut depth = 0usize;
    let mut last = b':';
    let mut at = start;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'$' if bytes.get(at + 1) == Some(&b'{') => {
                let end = bytes[at..].iter().position(|b| *b == b'}');
                at += end.unwrap_or(1);
            }
            b'\n' | b';' | b'}' | b'<' => break,
            b',' | b')' if depth == 0 => break,
            b'(' => depth += 1,
            b')' => depth -= 1,
            // A quote after an operator opens a string of the value; any other
            // closes the attribute the value stands in.
            _ if is_quote(byte as char) => {
                if !b"?:(|&=".contains(&last) {
                    break;
                }
                at = string_end(at);
            }
            _ => {}
        }
        if !byte.is_ascii_whitespace() {
            last = byte;
        }
        at += 1;
    }
    start..at.min(bytes.len())
}

/// The end of the QML binding whose value starts at `start`.
fn qml_end(text: &str, start: usize) -> usize {
    let mut quoted = false;
    for (at, byte) in text.bytes().enumerate().skip(start) {
        match byte {
            b'\n' => return at,
            b'"' => quoted = !quoted,
            b';' | b'}' | b',' if !quoted => return at,
            _ => {}
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(ending: &str, text: &str) -> Vec<(u64, &'static str, String)> {
        find(Syntax::of(ending).unwrap(), text.to_string())
            .into_iter()
            .map(|look| (look.line, look.kind.as_str(), look.text))
            .collect()
    }

    fn texts(ending: &str, text: &str) -> Vec<String> {
        found(ending, text).into_iter().map(|look| look.2).collect()
    }

    #[test]
    fn a_stylesheet_gives_its_colours_sizes_and_radii() {
        let sheet = "\
#add, a#fade:hover { color: #FFF; }
.a {
  background: linear-gradient(
    rgb(1 2 3 / 50%),
    #00000080
  );
  padding: 0 1px 12px;
  margin-inline-start: -.5rem;
  border: 1px solid oklch(70% 0.1 20);
  border-top-left-radius: 4px;
  width: 300px;
  mask: url(#abc) url('#def');
  gap: 2em
}
@media (min-width: 640px) { .b { font: italic 12px/1.5 serif } }
";
        assert_eq!(
            found(".css", sheet),
            [
                (1, "colour", "#FFF".to_string()),
                (4, "colour", "rgb(1 2 3 / 50%)".to_string()),
                (5, "colour", "#00000080".to_string()),
                (7, "size", "padding: 0 1px 12px".to_string()),
                (8, "size", "margin-inline-start: -.5rem".to_string()),
                (9, "colour", "oklch(70% 0.1 20)".to_string()),
                (10, "radius", "border-top-left-radius: 4px".to_string()),
                (13, "size", "gap: 2em".to_string()),
                (15, "size", "font: italic 12px/1.5 serif".to_string()),
            ]
        );
    }

    #[test]
    fn a_value_built_from_a_token_is_no_look() {
        let sheet = "\
.a {
  color: var(--ink, #fff);
  background: color-mix(in oklch, var(--ink) 80%, #000);
  border-color: rgb(from var(--ink) r g b / 50%);
  padding: calc(var(--space) * 2 + 3px) clamp(4px, var(--space), 12px);
  margin: $space + 2px;
  gap: 4px * $space;
}
";
        assert_eq!(texts(".scss", sheet), Vec::<String>::new());
        assert_eq!(
            texts(
                ".css",
                ".a { padding: var(--space) 12px; margin: calc(1px + 3px) }"
            ),
            ["padding: var(--space) 12px", "margin: calc(1px + 3px)"]
        );
    }

    #[test]
    fn a_comment_holds_no_look_and_hides_none() {
        let sheet = "/* #fff\n padding: 3px; */ a { color: #eee; /* #ddd */ } // #ccc\n";
        assert_eq!(found(".scss", sheet), [(2, "colour", "#eee".to_string())]);
        let markup = "\
<input accept=\"image/*\" color=\"#aaa\">
<a href=\"https://x.test\" style=\"color: #bbb\"> <!-- #ccc -->
{/* fill=\"#ddd\" */}
<style>b{color:red/* #eee */}</style>
";
        assert_eq!(texts(".svelte", markup), ["#aaa", "#bbb"]);
    }

    #[test]
    fn a_hash_address_in_url_is_no_colour() {
        let sheet = "a { mask: URL(#abc) url( #def ) Url( '#123' ) url(\"#456\"); color: #fff }";
        assert_eq!(texts(".css", sheet), ["#fff"]);
    }

    #[test]
    fn an_unquoted_address_in_url_opens_no_comment() {
        let rule = ".a {\n  background: url(//cdn.x/y.png);\n  padding: 12px;\n}\n";
        assert_eq!(texts(".scss", rule), ["padding: 12px"]);
        let component = format!("<style>\n{rule}</style>\n");
        assert_eq!(texts(".vue", &component), ["padding: 12px"]);
    }

    #[test]
    fn a_line_saying_design_ok_is_passed_over() {
        let sheet = "a { color: #fff; } /* design-ok */\nb { color: #eee; } /* design-okay */\n";
        assert_eq!(found(".css", sheet), [(2, "colour", "#eee".to_string())]);
        let qml = "radius: 9 // design-ok: a print size\n";
        assert_eq!(texts(".qml", qml), Vec::<String>::new());
    }

    #[test]
    fn a_class_with_a_value_of_its_own_is_one_look() {
        let markup = "<p class=\"md:text-[11px] bg-[#fff]/50 min-[900px]:flex -mt-[3px] p-[1px] \
                      w-[var(--w)] grid-cols-[1fr_auto] [color:#abc] \
                      shadow-[0_2px_4px_var(--ink)] p-[calc(var(--s)*2)]\">";
        assert_eq!(
            found(".html", markup),
            [
                "text-[11px]",
                "bg-[#fff]/50",
                "-mt-[3px]",
                "[color:#abc]",
                "shadow-[0_2px_4px_var(--ink)]"
            ]
            .map(|class| (1, "class", class.to_string()))
        );
        assert_eq!(texts(".css", "a { @apply text-[11px]; }"), ["text-[11px]"]);
    }

    #[test]
    fn styles_in_a_component_are_found_where_they_stand() {
        let markup = "\
const a = { fontSize: big ? '14px' : '1px', borderRadius: \"8px\", padding: s, top: '9px' };
const css = `
  border: 1px solid #ccc;
  padding: ${space} 6px;
`;
<b style=\"padding: 12px; margin: 0\" fill='#123456' />
<b style:font-size=\"11px\" style:--ink=\"rgba(0, 0, 0, .5)\" />
";
        assert_eq!(
            found(".tsx", markup),
            [
                (1, "size", "fontSize: big ? '14px' : '1px'".to_string()),
                (1, "radius", "borderRadius: 8px".to_string()),
                (3, "colour", "#ccc".to_string()),
                (4, "size", "padding: ${space} 6px".to_string()),
                (6, "size", "padding: 12px".to_string()),
                (6, "colour", "#123456".to_string()),
                (7, "size", "font-size: 11px".to_string()),
                (7, "colour", "rgba(0, 0, 0, .5)".to_string()),
            ]
        );
    }

    #[test]
    fn a_hex_word_that_is_no_colour_is_left_out() {
        let markup = "\
<a href=\"#add\">Fixes #123 &#123; #abc</a> <Link to='#fad' />
{#each rows as row}{/each}
document.querySelector('#fed'); location.hash = '#bad'; this.#ace();
rgb(red, green, blue)
";
        assert_eq!(texts(".svelte", markup), Vec::<String>::new());
    }

    #[test]
    fn qml_gives_colour_literals_and_bound_numbers() {
        let qml = "\
Rectangle { radius: 8; color: \"#80ffffff\" }
Text { font.pixelSize: compact ? 11 : Theme.body; color: on === \"high\" ? \"red\" : Theme.ink }
Item { font { pixelSize: 13 } border.color: Qt.rgba(1, 1, 1, 0.1) }
Item { radius: height / 2; color: Qt.rgba(Theme.ink.r, 0, 0, 0.5) }
Item { radius: 1; topLeftRadius: 0; width: 300; color: \"transparent\"; text: \"red\" }
Item { radius: Theme.radius * 2 }
";
        assert_eq!(
            found(".qml", qml),
            [
                (1, "radius", "radius: 8".to_string()),
                (1, "colour", "#80ffffff".to_string()),
                (
                    2,
                    "size",
                    "font.pixelSize: compact ? 11 : Theme.body".to_string()
                ),
                (2, "colour", "\"red\"".to_string()),
                (3, "size", "pixelSize: 13".to_string()),
                (3, "colour", "Qt.rgba(1, 1, 1, 0.1)".to_string()),
            ]
        );
    }

    #[test]
    fn a_broken_file_is_read_to_its_end() {
        for ending in [".css", ".tsx", ".qml"] {
            for text in [
                "a { color: rgb(",
                "padding: \"",
                "é { gap: 'é",
                "/* #fff",
                "<style>#",
                "radius:",
                "a { b: \\",
                "content: \"\\",
            ] {
                assert_eq!(texts(ending, text), Vec::<String>::new(), "{ending} {text}");
            }
        }
        assert_eq!(texts(".css", "a { color: #fff"), ["#fff"]);
    }
}
