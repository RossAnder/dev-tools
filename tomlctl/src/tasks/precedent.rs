//! The one parser of a spec's `precedent` entry, which names code a task builds
//! on and may open with what the task does with it: `call`, `extend` or
//! `follow` before a path, or `none found: <search>`. It also writes the entry.

/// What a task does with the code its entry names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    /// Uses the code as it stands.
    Call,
    /// Changes the code and uses it, so the task holds its file.
    Extend,
    /// Copies only its shape.
    Follow,
    /// A search found nothing to build on.
    NoneFound,
    /// No use word, which leaves open whether the task extends or follows it.
    Untyped,
}

impl Use {
    /// The word that opens an entry with a path.
    pub(crate) fn word(self) -> Option<&'static str> {
        match self {
            Use::Call => Some("call"),
            Use::Extend => Some("extend"),
            Use::Follow => Some("follow"),
            Use::NoneFound | Use::Untyped => None,
        }
    }
}

/// The entry that [`parse`] reads back as `usage` of `path`, with `about` after
/// a colon unless it is empty.
pub(crate) fn entry(usage: Use, path: &str, about: &str) -> String {
    let mut entry = match usage.word() {
        Some(word) => format!("{word} {path}"),
        None => path.to_owned(),
    };
    if !about.is_empty() {
        entry.push_str(": ");
        entry.push_str(about);
    }
    entry
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Precedent<'a> {
    pub(crate) usage: Use,
    pub(crate) path: Option<&'a str>,
    pub(crate) symbol: Option<&'a str>,
}

/// Reads any entry; none is refused. The path is the first word after the use
/// word. Without a use word that word may be prose, so it is a path only when
/// it looks like one.
pub(crate) fn parse(entry: &str) -> Precedent<'_> {
    let (first, rest) = split_word(entry);
    let lower = first.to_lowercase();
    let usage = [Use::Call, Use::Extend, Use::Follow]
        .into_iter()
        .find(|usage| usage.word() == Some(lower.as_str()))
        .unwrap_or(if lower == "none" && opens_with_found(rest) {
            Use::NoneFound
        } else {
            Use::Untyped
        });
    // A full stop may end a sentence such as `e.g.`, so without a slash it
    // leaves the word prose.
    let stopped = first
        .trim_end_matches(['`', ',', ';', ':', ')'])
        .ends_with('.');
    let (path, symbol) = match usage {
        Use::NoneFound => (None, None),
        Use::Untyped => match target(first) {
            (Some(path), symbol)
                if looks_like_path(path) && (!stopped || path.contains(['/', '\\'])) =>
            {
                (Some(path), symbol)
            }
            _ => (None, None),
        },
        Use::Call | Use::Extend | Use::Follow => target(split_word(rest).0),
    };
    Precedent {
        usage,
        path,
        symbol,
    }
}

/// The first word of `text`, and the text after it.
fn split_word(text: &str) -> (&str, &str) {
    let text = text.trim_start();
    text.split_once(char::is_whitespace).unwrap_or((text, ""))
}

fn opens_with_found(rest: &str) -> bool {
    split_word(rest)
        .0
        .trim_end_matches(':')
        .eq_ignore_ascii_case("found")
}

/// The path and symbol a word such as `` `src/a.rs::fetch`, `` names. The path
/// loses a `#anchor` or a `:line` too.
fn target(word: &str) -> (Option<&str>, Option<&str>) {
    let quoted = word
        .starts_with('`')
        .then(|| word.trim_start_matches('`'))
        .and_then(|rest| rest.split_once('`'));
    let (path, symbol) = match quoted {
        Some((span, after)) => span.split_once("::").unwrap_or_else(|| {
            let symbol = after.strip_prefix("::").map_or("", unpunctuated);
            (span, symbol)
        }),
        None => {
            let word = unpunctuated(word);
            word.split_once("::").unwrap_or((word, ""))
        }
    };
    let path = path.split_once('#').map_or(path, |(path, _)| path);
    let line = path
        .match_indices(':')
        .map(|(at, _)| at)
        .find(|at| path[at + 1..].starts_with(|ch: char| ch.is_ascii_digit()));
    let path = line.map_or(path, |at| &path[..at]).trim_end_matches('`');
    let filled = |text| Some(text).filter(|text: &&str| !text.is_empty());
    (filled(path), filled(symbol))
}

/// `word` without the punctuation of the sentence around it. A `)` that closes
/// a `(` inside the word stays.
fn unpunctuated(mut word: &str) -> &str {
    loop {
        let mut next = word
            .trim_matches(['`', ',', ';', ':'])
            .trim_start_matches('(')
            .trim_end_matches('.');
        next = next.strip_suffix("'s").unwrap_or(next);
        if next.matches(')').count() > next.matches('(').count() {
            next = next.strip_suffix(')').unwrap_or(next);
        }
        if next == word {
            return word;
        }
        word = next;
    }
}

/// A slash, or a file extension. An extension holds a letter, so a version
/// number is no path.
fn looks_like_path(word: &str) -> bool {
    word.contains(['/', '\\'])
        || word.rsplit_once('.').is_some_and(|(_, extension)| {
            extension.chars().all(|ch| ch.is_ascii_alphanumeric())
                && extension.contains(|ch: char| ch.is_ascii_alphabetic())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_gives_its_use_path_and_symbol() {
        for (entry, usage, path, symbol) in [
            ("call src/a.rs", Use::Call, Some("src/a.rs"), None),
            (
                "extend src/a.rs::fetch",
                Use::Extend,
                Some("src/a.rs"),
                Some("fetch"),
            ),
            (
                "follow `src/a.rs::fetch`, a small verb",
                Use::Follow,
                Some("src/a.rs"),
                Some("fetch"),
            ),
            (
                "  Extend   src/a.rs: parsing a date",
                Use::Extend,
                Some("src/a.rs"),
                None,
            ),
            ("extend Makefile", Use::Extend, Some("Makefile"), None),
            ("extend", Use::Extend, None, None),
            ("none found: rg -n 'a/b' src", Use::NoneFound, None, None),
            ("none found for widths: rg w", Use::NoneFound, None, None),
            ("extend src/a.rs.", Use::Extend, Some("src/a.rs"), None),
            (
                "follow `src/a.rs`'s loop",
                Use::Follow,
                Some("src/a.rs"),
                None,
            ),
            ("call (src/a.rs)", Use::Call, Some("src/a.rs"), None),
            (
                "call src/a.rs::fetch.",
                Use::Call,
                Some("src/a.rs"),
                Some("fetch"),
            ),
            (
                "call `src/a.rs`::fetch's loop",
                Use::Call,
                Some("src/a.rs"),
                Some("fetch"),
            ),
            (
                "call src/a.rs::fetch().",
                Use::Call,
                Some("src/a.rs"),
                Some("fetch()"),
            ),
        ] {
            let expected = Precedent {
                usage,
                path,
                symbol,
            };
            assert_eq!(parse(entry), expected, "{entry}");
        }
    }

    #[test]
    fn a_written_entry_reads_back_its_use_and_path() {
        for usage in [Use::Call, Use::Extend, Use::Follow] {
            for about in ["", "parsing a date"] {
                let written = entry(usage, "src/a.rs", about);
                let parsed = parse(&written);
                assert_eq!(
                    (parsed.usage, parsed.path),
                    (usage, Some("src/a.rs")),
                    "{written}"
                );
            }
        }
    }

    #[test]
    fn an_entry_with_no_use_word_gives_a_path_only_when_it_opens_with_one() {
        for (entry, path) in [
            ("src/a.rs", Some("src/a.rs")),
            ("src/a.rs, fn fetch", Some("src/a.rs")),
            ("src/a.rs:40", Some("src/a.rs")),
            ("src/a.rs:40-52, the loop", Some("src/a.rs")),
            ("`src/a.rs`:40", Some("src/a.rs")),
            ("src/a.rs#fetch", Some("src/a.rs")),
            ("design/tokens/, the shipped set", Some("design/tokens/")),
            ("render.sh in the same folder", Some("render.sh")),
            ("extends src/a.rs", None),
            ("see items.rs", None),
            ("fetch::retry", None),
            ("1.5 of the format", None),
            ("e.g. the retry helper", None),
            (" ", None),
        ] {
            let parsed = parse(entry);
            assert_eq!((parsed.usage, parsed.path), (Use::Untyped, path), "{entry}");
        }
    }
}
