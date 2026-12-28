//! The whole-word symbol match a `file:symbol` anchor resolves through.

use std::path::Path;

/// Whether the file at `rel`, holding `bytes`, still has `symbol`: its
/// [`searched_text`] occurs whole-word, or is the file's own name, which is
/// what a single-file component is called.
pub(crate) fn symbol_occurs(bytes: &[u8], rel: &str, symbol: &str) -> bool {
    let text = searched_text(symbol);
    let stem = Path::new(rel).file_stem().and_then(|stem| stem.to_str());
    symbol_regex(text).is_some_and(|re| re.is_match(bytes)) || stem == Some(text)
}

/// What is looked for in a file to find `symbol`: the text after its last
/// `::`, `.` or `/`, or the whole of it when nothing follows that separator or
/// when it holds whitespace, as a heading does.
pub(crate) fn searched_text(symbol: &str) -> &str {
    if symbol.contains(char::is_whitespace) {
        return symbol;
    }
    let cut = [("::", 2), (".", 1), ("/", 1)]
        .into_iter()
        .filter_map(|(sep, len)| symbol.rfind(sep).map(|at| at + len))
        .max()
        .unwrap_or(0);
    let tail = &symbol[cut..];
    if tail.is_empty() { symbol } else { tail }
}

/// Whole-word presence of `symbol` in a file's bytes: a bare substring test
/// reports a renamed `id` as still present wherever `valid` or `paid`
/// survives. `(?-u:\b)` pins ASCII boundaries regardless of crate feature
/// flags, and is asked for only at an end that has a word character to
/// bound — `bar()` ends in `)`, and a boundary after it would demand a word
/// character next, which nothing at a call site supplies. `None` only when
/// the escaped pattern fails to compile.
pub(crate) fn symbol_regex(symbol: &str) -> Option<regex::bytes::Regex> {
    let bytes = symbol.as_bytes();
    let is_word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
    let lead = if bytes.first().is_some_and(is_word) {
        r"(?-u:\b)"
    } else {
        ""
    };
    let trail = if bytes.last().is_some_and(is_word) {
        r"(?-u:\b)"
    } else {
        ""
    };
    let pattern = format!("{lead}{}{trail}", regex::escape(symbol));
    regex::bytes::Regex::new(&pattern).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_searched_text_follows_the_last_separator_of_a_name() {
        assert_eq!(searched_text("lib::limit"), "limit");
        assert_eq!(searched_text("Store.load"), "load");
        assert_eq!(searched_text("src/a::b.c"), "c");
        assert_eq!(searched_text("plain"), "plain");
        assert_eq!(searched_text("trailing::"), "trailing::");
        assert_eq!(searched_text("Paths in src/a.rs"), "Paths in src/a.rs");
    }

    #[test]
    fn a_symbol_occurs_by_its_last_segment_or_the_files_own_name() {
        let occurs = |rel, symbol| symbol_occurs(b"fn limit() {}\n## Two words\n", rel, symbol);
        assert!(occurs("src/lib.rs", "lib::limit"));
        assert!(!occurs("src/lib.rs", "lib::lim"));
        assert!(occurs("src/lib/PageNav.svelte", "PageNav"));
        assert!(occurs("src/lib/PageNav.svelte", "ui::PageNav"));
        assert!(!occurs("src/lib/PageNav.svelte", "Page"));
        assert!(occurs("a.md", "Two words"));
        assert!(!occurs("a.md", "Three words"));
    }

    #[test]
    fn symbol_regex_matches_whole_words_in_any_bytes() {
        let re = symbol_regex("id").unwrap();
        assert!(re.is_match(b"let id = 1;"));
        assert!(re.is_match(b"\xE9 id \xE9"));
        assert!(!re.is_match(b"valid paid lived"));
        let re = symbol_regex("Foo::bar").unwrap();
        assert!(re.is_match(b"Foo::bar();"));
        assert!(!re.is_match(b"Foo::barn();"));
    }

    /// A boundary is demanded only where the symbol has a word character to
    /// bound: `bar()` ends in `)` and must still match a bare call site, while
    /// its leading `b` keeps `foobar()` out.
    #[test]
    fn symbol_regex_bounds_only_word_character_ends() {
        let re = symbol_regex("bar()").unwrap();
        assert!(re.is_match(b"bar()\n"));
        assert!(re.is_match(b"x = bar();"));
        assert!(!re.is_match(b"foobar();"));
        let re = symbol_regex("#[test]").unwrap();
        assert!(re.is_match(b"#[test]\nfn x() {}"));
        assert!(re.is_match(b"    #[test]"));
        let re = symbol_regex("$x").unwrap();
        assert!(re.is_match(b"let y = $x;"));
        assert!(!re.is_match(b"$xy"));
    }
}
