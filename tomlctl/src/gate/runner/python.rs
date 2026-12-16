//! Python's test runner: pytest (runner `pytest`), run as `pytest`,
//! `python -m pytest` or `uv run pytest`. Its console log names passed tests
//! only in the `PASSED <node id>` lines of the short summary that `-rA` turns
//! on, so that argument is its report. A pytest run inside a wrapper may
//! write a JUnit report instead, whose cases map back to the same node ids.

use std::collections::BTreeSet;
use std::path::{Component, Path};
use std::sync::LazyLock;

use regex::Regex;

use super::report::{Outcome, ReportCase};
use super::{
    Adapter, Command, Field, Matcher, Naming, Negation, Pattern, Recognised, ReportFormat,
    ReportIds, ReportSpec, Scope, Selection, TestId, normal_dir, rerun_text,
    selection_names_unless, selection_words,
};
use crate::gates_config::Tier;

pub(super) struct Python;

const PYTEST: &str = "pytest";
const REPORT_ARGS: &str = "-rA";
/// pytest's `-x` is `--maxfail=1` and the last of the two given wins, so a
/// trailing `--maxfail=0` lifts either.
const RUN_ALL: &str = "--maxfail=0";

/// Short options that take a value, attached or as the next word.
const SHORT_VALUED: &str = "kmcporWn";
/// Short options that take none.
const SHORT_BARE: &str = "vqslx";

/// Options that narrow which tests run in a way no node-id pattern spells:
/// `-k` also matches marker names and other keywords a log never shows.
const SELECTION_VALUED: &[&str] = &["-k", "-m", "--deselect", "--ignore", "--ignore-glob"];

/// How a pytest selection names tests: a node id or a `-k` expression does,
/// a marker expression or a path left out does not.
const NAMING: Naming = Naming {
    not_naming: &["-m", "--deselect", "--ignore", "--ignore-glob"],
    filtersets: &[],
    excluding: None,
};

/// A `-k` expression can match a test that matches none of its keywords,
/// as `not slow` or `cart or not slow` do, and then names none the run is
/// narrowed to; `cart and not slow` still needs `cart`.
const NEGATIONS: &[Negation] = &[("-k", keyword_negated)];

/// Whether a `-k` expression can match a test that matches none of its
/// keywords: some clause of a top-level `or` holds no keyword outside a
/// `not`. An expression that does not parse is read as negated when it
/// holds `not` at all.
fn keyword_negated(value: &str) -> bool {
    let tokens = keyword_tokens(value);
    let mut parser = KeywordParser {
        tokens: &tokens,
        at: 0,
    };
    match parser.or_expr() {
        Some(expr) if parser.at == tokens.len() => !expr.needs_keyword(false),
        _ => tokens.contains(&"not"),
    }
}

/// The words and parentheses of a `-k` expression.
fn keyword_tokens(value: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut start = None;
    for (i, c) in value.char_indices() {
        if c.is_whitespace() || c == '(' || c == ')' {
            if let Some(s) = start.take() {
                tokens.push(&value[s..i]);
            }
            if !c.is_whitespace() {
                tokens.push(&value[i..i + 1]);
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start {
        tokens.push(&value[s..]);
    }
    tokens
}

/// A parsed `-k` expression, with its keywords left out.
enum KeywordExpr {
    Keyword,
    Not(Box<KeywordExpr>),
    And(Vec<KeywordExpr>),
    Or(Vec<KeywordExpr>),
}

impl KeywordExpr {
    /// Whether every test the expression matches, or its negation when
    /// `negated`, must match one of its keywords.
    fn needs_keyword(&self, negated: bool) -> bool {
        match (self, negated) {
            (Self::Keyword, negated) => !negated,
            (Self::Not(inner), negated) => inner.needs_keyword(!negated),
            (Self::And(parts), false) | (Self::Or(parts), true) => {
                parts.iter().any(|part| part.needs_keyword(negated))
            }
            (Self::Or(parts), false) | (Self::And(parts), true) => {
                parts.iter().all(|part| part.needs_keyword(negated))
            }
        }
    }
}

/// pytest's `-k` grammar: `or` binds loosest, then `and`, then `not`.
struct KeywordParser<'a> {
    tokens: &'a [&'a str],
    at: usize,
}

impl<'a> KeywordParser<'a> {
    fn peek(&self) -> Option<&'a str> {
        self.tokens.get(self.at).copied()
    }

    fn or_expr(&mut self) -> Option<KeywordExpr> {
        let mut parts = vec![self.and_expr()?];
        while self.peek() == Some("or") {
            self.at += 1;
            parts.push(self.and_expr()?);
        }
        Some(if parts.len() == 1 {
            parts.remove(0)
        } else {
            KeywordExpr::Or(parts)
        })
    }

    fn and_expr(&mut self) -> Option<KeywordExpr> {
        let mut parts = vec![self.not_expr()?];
        while self.peek() == Some("and") {
            self.at += 1;
            parts.push(self.not_expr()?);
        }
        Some(if parts.len() == 1 {
            parts.remove(0)
        } else {
            KeywordExpr::And(parts)
        })
    }

    fn not_expr(&mut self) -> Option<KeywordExpr> {
        let token = self.peek()?;
        self.at += 1;
        match token {
            "not" => Some(KeywordExpr::Not(Box::new(self.not_expr()?))),
            "(" => {
                let inner = self.or_expr()?;
                (self.peek() == Some(")")).then(|| {
                    self.at += 1;
                    inner
                })
            }
            ")" | "and" | "or" => None,
            _ => Some(KeywordExpr::Keyword),
        }
    }
}

const SELECTION_BARE: &[&str] = &[
    "--lf",
    "--last-failed",
    "--co",
    "--collect-only",
    "--collectonly",
];

/// Options that skip tests a previous run passed and stop at a failure.
const STEPWISE: &[&str] = &["--sw", "--stepwise", "--sw-skip", "--stepwise-skip"];

/// Options that take a value and change only how a run reports or paces
/// itself.
const CONTROL_VALUED: &[&str] = &[
    "--tb",
    "--color",
    "--code-highlight",
    "--durations",
    "--durations-min",
    "--show-capture",
    "--verbosity",
    "--junitxml",
    "--junit-xml",
    "--junitprefix",
    "--junit-prefix",
    "--basetemp",
    "--capture",
    "-n",
    "--numprocesses",
    "--dist",
    "--log-level",
    "--log-cli-level",
    "--log-file",
    "--log-format",
    "--log-date-format",
];

const CONTROL_BARE: &[&str] = &[
    "-v",
    "--verbose",
    "-q",
    "--quiet",
    "-s",
    "-l",
    "--showlocals",
    "--no-showlocals",
    "--no-header",
    "--no-summary",
    "--disable-warnings",
    "--disable-pytest-warnings",
    "--full-trace",
    "--force-short-summary",
    "--no-fold-skipped",
    "--xfail-tb",
    "--ff",
    "--failed-first",
    "--nf",
    "--new-first",
];

/// Options known to take a value that can change what runs or how it ends.
const SCOPE_VALUED: &[&str] = &[
    "-c",
    "--config-file",
    "-p",
    "-o",
    "--override-ini",
    "--rootdir",
    "--confcutdir",
    "--import-mode",
    "-W",
    "--pythonwarnings",
    "--reruns",
    "--reruns-delay",
    "--timeout",
];

fn tool_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    base.strip_suffix(".exe").unwrap_or(base)
}

fn is_python(word: &str) -> bool {
    static PYTHON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^python(3(\.[0-9]+)?)?$").expect("valid regex"));
    PYTHON.is_match(tool_name(word))
}

/// How many words start a pytest run: `pytest`, `python -m pytest`,
/// `uv run pytest` or `uv run python -m pytest`.
fn head_len(words: &[String]) -> Option<usize> {
    let module = |rest: &[String]| matches!(rest, [python, m, pytest, ..] if is_python(python) && m == "-m" && pytest == PYTEST);
    match words {
        [first, ..] if tool_name(first) == PYTEST => Some(1),
        _ if module(words) => Some(3),
        [uv, run, rest @ ..] if tool_name(uv) == "uv" && run == "run" => match rest {
            [pytest, ..] if pytest == PYTEST => Some(3),
            _ if module(rest) => Some(5),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Default)]
struct Parsed {
    scope: Scope,
    /// The words that narrow the run, node ids and selecting options alike.
    selection: Vec<String>,
    /// Node-id arguments, each with its file part normalised.
    node_ids: Vec<String>,
    /// A selecting option no pattern over node ids spells.
    untranslated: bool,
    /// The `--maxfail` in force, `-x` being 1.
    maxfail: u64,
    stepwise: bool,
    /// The value of the last `-r`.
    report_chars: Option<String>,
    /// An option whose arity is unknown is followed by a word that may be its
    /// value, so which words are paths cannot be told.
    doubtful: bool,
    /// The words a rerun keeps: the head and every option but a selecting one.
    kept: Vec<String>,
}

impl Parsed {
    /// Whether the log's short summary lists passed tests without `-rA`.
    fn lists_passes(&self) -> bool {
        self.report_chars.as_deref().is_some_and(|chars| {
            let chars = chars.rsplit('N').next().unwrap_or(chars);
            chars.contains(['A', 'p', 'P'])
        })
    }

    /// Applies one option, `name` being its short or long spelling.
    fn option(&mut self, name: &str, value: Option<&str>, words: &[String]) {
        if name == "-x" || name == "--exitfirst" {
            self.maxfail = 1;
            self.kept.extend_from_slice(words);
        } else if name == "--maxfail" {
            match value.and_then(|v| v.parse().ok()) {
                Some(count) => self.maxfail = count,
                None => self.doubtful = true,
            }
            self.kept.extend_from_slice(words);
        } else if STEPWISE.contains(&name) {
            self.stepwise = true;
            self.untranslated = true;
            self.selection.extend_from_slice(words);
        } else if SELECTION_VALUED.contains(&name) || SELECTION_BARE.contains(&name) {
            self.untranslated = true;
            self.selection.extend_from_slice(words);
        } else if name == "-r" || name == "--report-chars" {
            self.report_chars = value.map(str::to_string);
            self.kept.extend_from_slice(words);
        } else if CONTROL_VALUED.contains(&name) || CONTROL_BARE.contains(&name) {
            self.kept.extend_from_slice(words);
        } else {
            self.scope.other.extend_from_slice(words);
            self.kept.extend_from_slice(words);
        }
    }
}

fn takes_value(name: &str) -> bool {
    name == "--maxfail"
        || name == "-r"
        || name == "--report-chars"
        || SELECTION_VALUED.contains(&name)
        || CONTROL_VALUED.contains(&name)
        || SCOPE_VALUED.contains(&name)
}

fn known_bare(name: &str) -> bool {
    matches!(name, "-x" | "--exitfirst")
        || STEPWISE.contains(&name)
        || SELECTION_BARE.contains(&name)
        || CONTROL_BARE.contains(&name)
}

fn parse_args(head: &[String], args: &[String]) -> Parsed {
    let mut parsed = Parsed {
        kept: head.to_vec(),
        ..Parsed::default()
    };
    if head.len() > 1 {
        let launcher: Vec<&str> = head[..head.len() - 1]
            .iter()
            .map(|word| tool_name(word))
            .collect();
        parsed.scope.other.push(launcher.join(" "));
    }
    let next_is_word = |index: usize| args.get(index).is_some_and(|w| !w.starts_with('-'));
    let mut index = 0;
    let mut positional_only = false;
    while index < args.len() {
        let word = args[index].as_str();
        index += 1;
        if positional_only || !word.starts_with('-') || word == "-" {
            positional(&mut parsed, word);
        } else if word == "--" {
            positional_only = true;
        } else if word.starts_with("--") {
            let (name, inline) = match word.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (word, None),
            };
            if takes_value(name) && inline.is_none() {
                let value = args.get(index).map(String::as_str);
                let words = &args[index - 1..(index + 1).min(args.len())];
                index += 1;
                parsed.option(name, value, words);
            } else {
                if inline.is_none() && !known_bare(name) && next_is_word(index) {
                    parsed.doubtful = true;
                }
                parsed.option(name, inline, &args[index - 1..index]);
            }
        } else {
            short_cluster(&mut parsed, args, &mut index, &next_is_word);
        }
    }
    parsed.scope.paths.sort();
    parsed.scope.paths.dedup();
    parsed
}

/// A word of short options such as `-vx` or `-rA`, argparse's way: a valued
/// option takes the rest of the word, or the next word when none is left.
fn short_cluster(
    parsed: &mut Parsed,
    args: &[String],
    index: &mut usize,
    next_is_word: &dyn Fn(usize) -> bool,
) {
    let start = *index - 1;
    let word = &args[start];
    let chars: Vec<char> = word[1..].chars().collect();
    for (at, c) in chars.iter().enumerate() {
        let name = format!("-{c}");
        if SHORT_VALUED.contains(*c) {
            let rest: String = chars[at + 1..].iter().collect();
            let value = if rest.is_empty() {
                *index += 1;
                args.get(*index - 1).cloned()
            } else {
                Some(rest)
            };
            parsed.option(
                &name,
                value.as_deref(),
                &args[start..(*index).min(args.len())],
            );
            return;
        }
        if SHORT_BARE.contains(*c) {
            parsed.option(&name, None, &[]);
        } else if at + 1 == chars.len() && next_is_word(*index) {
            parsed.doubtful = true;
        }
    }
    parsed.kept.push(word.clone());
    if chars.iter().any(|c| !SHORT_BARE.contains(*c)) {
        parsed.scope.other.push(word.clone());
    }
}

/// A path or node-id argument: a node id narrows the run, a path scopes it.
fn positional(parsed: &mut Parsed, word: &str) {
    match word.split_once("::") {
        Some((file, rest)) => {
            parsed
                .node_ids
                .push(format!("{}::{rest}", normal_dir(file)));
            parsed.selection.push(word.to_string());
        }
        None => parsed.scope.paths.push(normal_dir(word)),
    }
}

fn parse(command: &Command) -> Option<Parsed> {
    let head = head_len(&command.words)?;
    Some(parse_args(&command.words[..head], &command.words[head..]))
}

/// Whether a path, or a node id's file part, names a place outside the
/// directory the run starts in.
fn outside(path: &str) -> bool {
    let file = path.split("::").next().unwrap_or(path);
    let bytes = file.as_bytes();
    file.starts_with('/')
        || (bytes.get(1) == Some(&b':') && bytes.get(2) == Some(&b'/'))
        || file.split('/').any(|part| part == "..")
}

/// Whether `path`, a path or node id, lies inside `base`, a path.
fn within(path: &str, base: &str) -> bool {
    base == "."
        || path == base
        || path
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with('/') || rest.starts_with("::"))
}

/// The node ids under a path argument: the file's or the directory's.
fn path_pattern(path: &str) -> Option<Pattern> {
    let source = if path == "." {
        "^".to_string()
    } else {
        format!("^{}(?:/|::)", regex::escape(path))
    };
    Matcher::regex(&source).map(|m| Pattern::Leaf(Field::Name, m))
}

/// The node ids a node-id argument selects: itself, each parametrisation of
/// a function, or each test of a class.
fn node_pattern(id: &str) -> Option<Pattern> {
    Matcher::regex(&format!("^{}(?:$|::|\\[)", regex::escape(id)))
        .map(|m| Pattern::Leaf(Field::Name, m))
}

impl Adapter for Python {
    fn runners(&self) -> &'static [&'static str] {
        &[PYTEST]
    }

    fn recognise(&self, command: &Command) -> Option<Recognised> {
        let parsed = parse(command)?;
        let mut recognised = Recognised::new(Some(PYTEST), Tier::Suite, command);
        recognised.scope = Scope {
            cd: recognised.scope.cd.take(),
            ..parsed.scope.clone()
        };
        recognised.selection = (!parsed.selection.is_empty()).then(|| Selection {
            words: parsed.selection.clone(),
        });
        recognised.stops_early = parsed.maxfail > 0 || parsed.stepwise;
        recognised.run_all = (!parsed.stepwise).then(|| RUN_ALL.to_string());
        recognised.report = (!parsed.lists_passes())
            .then(|| self.report(PYTEST))
            .flatten();
        Some(recognised)
    }

    /// A run may also name a test file as a path instead.
    fn names_tests(&self, recognised: &Recognised, _wrapped: bool) -> bool {
        selection_names_unless(selection_words(recognised), &NAMING, NEGATIONS)
            || recognised
                .scope
                .paths
                .iter()
                .any(|path| path.ends_with(".py"))
    }

    fn is_pass_line(&self, line: &[u8]) -> bool {
        static VERBOSE: LazyLock<regex::bytes::Regex> = LazyLock::new(|| {
            regex::bytes::Regex::new(
                r"^(\[gw[0-9]+\] \[ *[0-9]+%\] PASSED \S+|\S+ PASSED( +\[ *[0-9]+%\])?)$",
            )
            .expect("valid regex")
        });
        line.starts_with(b"PASSED ") || VERBOSE.is_match(line)
    }

    fn summary(&self, lines: &[&str]) -> Vec<String> {
        static SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^=+ .*[0-9]+ (passed|failed|errors?)").expect("valid regex")
        });
        lines
            .iter()
            .rev()
            .find(|line| SUMMARY.is_match(line))
            .map(|line| (*line).to_string())
            .into_iter()
            .collect()
    }

    fn failed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static FAILED: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ *FAIL(ED)? +(\|[^|]*\| +)?([^ \[|][^ ]*)").expect("valid regex")
        });
        static ERRORED: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ *ERROR +([^ \[|][^ ]*)").expect("valid regex"));
        let mut in_summary = false;
        let mut ids = Vec::new();
        for line in lines {
            if line.starts_with('=') {
                in_summary = line.contains("short test summary info");
            }
            if let Some(capture) = FAILED.captures(line) {
                ids.push(TestId::named(&capture[3]));
            } else if in_summary && let Some(capture) = ERRORED.captures(line) {
                ids.push(TestId::named(&capture[1]));
            }
        }
        ids
    }

    fn passed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static PASSED: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ *PASSED +([^ \[|][^ ]*)").expect("valid regex"));
        lines
            .iter()
            .filter_map(|line| PASSED.captures(line))
            .map(|capture| TestId::named(&capture[1]))
            .collect()
    }

    fn is_flaky_marker(&self, line: &str) -> bool {
        static RERUN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[0-9]+ rerun").expect("valid regex"));
        RERUN.is_match(line)
    }

    fn report(&self, _runner: &str) -> Option<ReportSpec> {
        Some(ReportSpec {
            args: REPORT_ARGS.to_string(),
            format: ReportFormat::Console,
        })
    }

    /// A JUnit report's cases as the node ids the console log prints,
    /// relative to `root`, the directory pytest started in; a case whose
    /// module file cannot be found is left out.
    fn report_ids(
        &self,
        _runner: &str,
        cases: &[ReportCase],
        root: Option<&str>,
    ) -> Option<ReportIds> {
        let mut failed = BTreeSet::new();
        let mut passed = BTreeSet::new();
        for case in cases {
            let Some(id) = junit_node_id(case, root) else {
                continue;
            };
            match case.outcome {
                Outcome::Failed => failed.insert(id),
                Outcome::Passed => passed.insert(id),
                Outcome::Skipped => false,
            };
        }
        Some(ReportIds {
            passed: passed.difference(&failed).cloned().collect(),
            failed: failed.into_iter().collect(),
        })
    }

    /// Node-id and path arguments translate; every selecting option does not.
    fn narrows(
        &self,
        check: &Recognised,
        gate: &Recognised,
        _extra: Option<&[String]>,
    ) -> Option<Pattern> {
        let mine = parse(&check.command)?;
        let theirs = parse(&gate.command)?;
        if mine.doubtful || theirs.doubtful || mine.untranslated || theirs.untranslated {
            return None;
        }
        if !theirs.node_ids.is_empty() {
            return None;
        }
        let (scope, gate_scope) = (&check.scope, &gate.scope);
        if scope.cd != gate_scope.cd
            || scope.manifest_path != gate_scope.manifest_path
            || scope.cwd != gate_scope.cwd
            || scope.packages != gate_scope.packages
            || scope.other != gate_scope.other
        {
            return None;
        }
        let inside = |path: &str| {
            !outside(path)
                && (gate_scope.paths.is_empty()
                    || gate_scope.paths.iter().any(|base| within(path, base)))
        };
        if gate_scope.paths.iter().any(|path| outside(path))
            || !scope.paths.iter().all(|path| inside(path))
            || !mine.node_ids.iter().all(|id| inside(id))
        {
            return None;
        }
        if mine.node_ids.is_empty() && scope.paths == gate_scope.paths {
            return None;
        }
        scope
            .paths
            .iter()
            .map(|path| path_pattern(path))
            .chain(mine.node_ids.iter().map(|id| node_pattern(id)))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .reduce(Pattern::or)
    }

    fn default_rerun(&self, recognised: &Recognised) -> Option<String> {
        let parsed = parse(&recognised.command)?;
        if parsed.doubtful {
            return None;
        }
        let args = self.rerun_args(recognised.runner.as_deref()?)?;
        Some(rerun_text(
            &recognised.command,
            &parsed.kept,
            &format!(" {args}"),
        ))
    }

    fn rerun_args(&self, runner: &str) -> Option<String> {
        (runner == PYTEST).then(|| "{ids}".to_string())
    }
}

/// The node id of a pytest JUnit case, its module path relative to `root`.
///
/// pytest writes `classname` as the node id's module path relative to its
/// rootdir, `/` turned to `.` and `.py` dropped, followed by the enclosing
/// classes, and `name` as the test with its parametrisation; the xunit1
/// family adds the module path itself as `file`. The rootdir is an ancestor
/// of `root` the report does not name, so the module is found by trying
/// `root` and then each ancestor outward. A collection error has an empty
/// `classname` and the module's dotted path as `name`, and its id is the
/// module path alone. A dotted directory name or a `--junit-prefix` cannot
/// be undone, so such a case gives none.
fn junit_node_id(case: &ReportCase, root: Option<&str>) -> Option<String> {
    let root = Path::new(root.unwrap_or("."));
    let classname = case.classname.as_deref().unwrap_or("");
    let (module, classes, test) = if let Some(file) = &case.file {
        let file = file.replace('\\', "/");
        let dotted = file.strip_suffix(".py").unwrap_or(&file).replace('/', ".");
        let module = find_module(root, &file)?;
        if classname.is_empty() {
            if case.name != dotted {
                return None;
            }
            (module, "", None)
        } else {
            let classes = match classname.strip_prefix(dotted.as_str())? {
                "" => "",
                rest => rest.strip_prefix('.')?,
            };
            (module, classes, Some(case.name.as_str()))
        }
    } else if classname.is_empty() {
        let file = format!("{}.py", case.name.replace('.', "/"));
        (find_module(root, &file)?, "", None)
    } else {
        let segments: Vec<&str> = classname.split('.').collect();
        let (module, taken) = (1..=segments.len()).rev().find_map(|taken| {
            let file = format!("{}.py", segments[..taken].join("/"));
            find_module(root, &file).map(|module| (module, taken))
        })?;
        let classes = classname
            .splitn(taken + 1, '.')
            .nth(taken)
            .unwrap_or_default();
        (module, classes, Some(case.name.as_str()))
    };
    let mut id = module;
    for class in classes.split('.').filter(|class| !class.is_empty()) {
        id.push_str("::");
        id.push_str(class);
    }
    if let Some(test) = test {
        id.push_str("::");
        id.push_str(test);
    }
    Some(id)
}

/// `file`, a `/`-separated path relative to `root` or one of its ancestors,
/// as a path relative to `root`, from the nearest of `root` and its
/// ancestors under which it exists; an absolute `file` that exists is made
/// relative when it lies under `root`. None when it exists under none.
fn find_module(root: &Path, file: &str) -> Option<String> {
    let path = Path::new(file);
    if path.is_absolute() {
        if !path.is_file() {
            return None;
        }
        let shown = path.strip_prefix(root).unwrap_or(path);
        return Some(shown.to_string_lossy().replace('\\', "/"));
    }
    let below: Vec<String> = root
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    let parts: Vec<&str> = file.split('/').filter(|part| !part.is_empty()).collect();
    let up = root
        .ancestors()
        .take(below.len() + 1)
        .position(|ancestor| ancestor.join(path).is_file())?;
    let tail = &below[below.len() - up..];
    let shared = tail
        .iter()
        .zip(&parts)
        .take_while(|(dir, part)| dir == *part)
        .count();
    let mut shown: Vec<&str> = vec![".."; up - shared];
    shown.extend(&parts[shared..]);
    Some(shown.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::runner::{
        LogFacts, default_rerun, narrows, parse_command, parse_log, recognise, with_run_all,
        without_passes,
    };
    use crate::gates_config::GatesConfig;

    const PYTEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/python/pytest.log"
    ));
    const RERUN_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/python/rerun.log"
    ));
    const ERRORS_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/python/pytest-errors.log"
    ));
    const SUBDIR_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/python/pytest-subdir.log"
    ));
    const GATE: &str = "pytest -rA tests";

    fn config() -> GatesConfig {
        GatesConfig::default()
    }

    fn rec(command: &str) -> Recognised {
        recognise(command, &config()).expect("recognised")
    }

    fn narrowed(check: &str) -> Option<Pattern> {
        narrows(check, GATE, &config())
    }

    /// The ids of the fixture log the pattern surely selects.
    fn selected(pattern: &Pattern, facts: &LogFacts) -> Vec<String> {
        facts
            .passed
            .iter()
            .chain(&facts.failed)
            .filter(|name| pattern.matches_in(name, facts) == Some(true))
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    #[test]
    fn the_pytest_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(PYTEST_LOG, None);
        assert_eq!(
            facts.summary,
            "========================= 2 failed, 3 passed in 0.50s =========================="
        );
        assert!(facts.passed_any);
        assert_eq!(
            facts.failed,
            [
                "tests/test_a.py::TestG::test_p[2]",
                "tests/test_a.py::test_marked"
            ]
        );
        assert_eq!(facts.flaky_markers, 0);
        assert_eq!(facts, parse_log(PYTEST_LOG, Some("pytest")));
    }

    #[test]
    fn the_pytest_fixture_yields_the_passed_node_ids_of_its_short_summary() {
        let facts = parse_log(PYTEST_LOG, Some("pytest"));
        assert_eq!(
            facts.passed,
            [
                "tests/sub/test_b.py::test_b",
                "tests/test_a.py::TestG::test_p[1]",
                "tests/test_a.py::test_ok"
            ]
        );
        assert_eq!(facts.paths, ["tests/test_a.py"]);
        assert!(facts.binaries.is_empty());
    }

    #[test]
    fn an_errored_setup_is_a_failed_id() {
        let facts = parse_log(ERRORS_LOG, Some("pytest"));
        assert_eq!(
            facts.failed,
            [
                "pkg/tests/test_c.py",
                "tests/test_e.py::test_setup",
                "tests/test_e.py::test_teardown"
            ]
        );
        assert!(facts.failed.iter().all(|id| !id.contains("root:")));
    }

    #[test]
    fn ids_are_relative_to_the_start_directory() {
        let facts = parse_log(SUBDIR_LOG, Some("pytest"));
        assert_eq!(
            facts.passed,
            ["../other/test_far.py::test_far", "tests/test_e.py::test_ok"]
        );
        assert_eq!(facts.failed, ["tests/test_f.py::test_bad"]);
    }

    #[test]
    fn a_rerunfailures_log_counts_its_rerun_count_as_a_flaky_marker() {
        let facts = parse_log(RERUN_LOG, Some("pytest"));
        assert_eq!(
            facts.summary,
            "=============== 1 failed, 2 passed, 2 rerun in 0.31s ==============="
        );
        assert_eq!(facts.failed, ["tests/test_net.py::test_down"]);
        assert_eq!(
            facts.passed,
            [
                "tests/test_net.py::test_flaky_fetch",
                "tests/test_net.py::test_up"
            ]
        );
        assert_eq!(facts.flaky_markers, 1);
        assert_eq!(facts, parse_log(RERUN_LOG, None));
    }

    #[test]
    fn without_passes_drops_the_passed_lines_of_every_pytest_form() {
        let log = "PASSED tests/a.py::t\ntests/a.py::u PASSED                [ 50%]\n\
                   [gw0] [100%] PASSED tests/a.py::v\nFAILED tests/a.py::w - boom\n";
        assert_eq!(
            without_passes(log.as_bytes(), Some("pytest")),
            b"FAILED tests/a.py::w - boom\n"
        );
    }

    #[test]
    fn each_pytest_launch_form_is_recognised_as_a_suite() {
        for command in [
            "pytest",
            "./.venv/bin/pytest tests",
            "python -m pytest",
            "python3 -m pytest -q",
            "python3.13 -m pytest",
            "uv run pytest",
            "uv run python -m pytest",
            "cd py && PYTHONHASHSEED=0 pytest",
        ] {
            let recognised = rec(command);
            assert_eq!(recognised.runner.as_deref(), Some("pytest"), "{command}");
            assert_eq!(recognised.tier, Tier::Suite, "{command}");
            assert!(recognised.parallel_safe, "{command}");
        }
        for command in [
            "python -m mypy pkg",
            "uv run ruff check",
            "python -m pytestx",
        ] {
            assert_ne!(
                recognise(command, &config()).and_then(|r| r.runner),
                Some("pytest".to_string()),
                "{command}"
            );
        }
        assert!(
            Python
                .recognise(&parse_command("pip install pytest"))
                .is_none()
        );
    }

    #[test]
    fn a_pytest_command_keeps_its_scope_and_selection() {
        let recognised =
            rec("cd py && uv run pytest -p no:cacheprovider ./tests/unit/ tests/a.py::T::t -vx");
        assert_eq!(recognised.scope.cd.as_deref(), Some("py"));
        assert_eq!(recognised.scope.paths, ["tests/unit"]);
        assert_eq!(recognised.scope.other, ["uv run", "-p", "no:cacheprovider"]);
        assert_eq!(recognised.selection.unwrap().words, ["tests/a.py::T::t"]);
        assert!(rec("pytest tests").selection.is_none());
        assert_eq!(
            rec("pytest -k 'a or b' tests").selection.unwrap().words,
            ["-k", "a or b"]
        );
    }

    #[test]
    fn exitfirst_and_maxfail_stop_early_and_the_last_given_wins() {
        for command in [
            "pytest -x",
            "pytest --exitfirst",
            "pytest -vx",
            "pytest --maxfail 2",
            "pytest --maxfail=2",
            "pytest --maxfail=0 -x",
        ] {
            let recognised = rec(command);
            assert!(recognised.stops_early, "{command}");
            assert_eq!(
                recognised.run_all.as_deref(),
                Some("--maxfail=0"),
                "{command}"
            );
        }
        assert!(!rec("pytest").stops_early);
        assert!(!rec("pytest -x --maxfail=0").stops_early);
    }

    #[test]
    fn stepwise_stops_early_with_no_run_everything_argument() {
        let recognised = rec("pytest --sw");
        assert!(recognised.stops_early);
        assert_eq!(recognised.run_all, None);
    }

    #[test]
    fn the_run_everything_argument_follows_the_stopping_one() {
        let command = "pytest -x tests 2>&1";
        let recognised = rec(command);
        assert_eq!(
            with_run_all(command, &recognised).as_deref(),
            Some("pytest -x tests --maxfail=0 2>&1")
        );
        assert_eq!(with_run_all("pytest", &rec("pytest")), None);
    }

    #[test]
    fn the_report_is_ra_on_the_console_unless_the_command_lists_passes() {
        let report = rec("pytest").report.expect("report");
        assert_eq!(report.args, "-rA");
        assert_eq!(report.format, ReportFormat::Console);
        assert!(rec("pytest -rfE").report.is_some());
        assert!(rec("pytest -ra").report.is_some(), "a is all but passes");
        assert!(rec("pytest -rA -rN").report.is_some(), "the last -r wins");
        assert!(rec("pytest -rA").report.is_none());
        assert!(rec("pytest -vrp").report.is_none());
        assert!(rec("pytest --report-chars=P").report.is_none());
    }

    #[test]
    fn narrows_node_ids_to_the_tests_they_select() {
        let facts = parse_log(PYTEST_LOG, Some("pytest"));
        let pattern = narrowed("pytest -rA tests/test_a.py::TestG").expect("narrowed");
        assert_eq!(
            selected(&pattern, &facts),
            [
                "tests/test_a.py::TestG::test_p[1]",
                "tests/test_a.py::TestG::test_p[2]"
            ]
        );
        let pattern = narrowed("pytest -rA tests/test_a.py::TestG::test_p").unwrap();
        assert_eq!(selected(&pattern, &facts).len(), 2, "every parametrisation");
        let pattern = narrowed("pytest -rA './tests/test_a.py::TestG::test_p[1]'").unwrap();
        assert_eq!(
            selected(&pattern, &facts),
            ["tests/test_a.py::TestG::test_p[1]"]
        );
        let pattern = narrowed("pytest -rA tests/test_a.py::test_ok tests/sub").unwrap();
        assert_eq!(
            selected(&pattern, &facts),
            ["tests/sub/test_b.py::test_b", "tests/test_a.py::test_ok"]
        );
    }

    #[test]
    fn narrows_a_file_or_directory_to_the_node_ids_under_it() {
        let facts = parse_log(PYTEST_LOG, Some("pytest"));
        let pattern = narrows("pytest tests/test_a.py", "pytest", &config()).unwrap();
        assert_eq!(
            selected(&pattern, &facts),
            [
                "tests/test_a.py::TestG::test_p[1]",
                "tests/test_a.py::TestG::test_p[2]",
                "tests/test_a.py::test_marked",
                "tests/test_a.py::test_ok"
            ]
        );
        let pattern = narrows("pytest tests/sub/", "pytest", &config()).unwrap();
        assert_eq!(selected(&pattern, &facts), ["tests/sub/test_b.py::test_b"]);
    }

    #[test]
    fn a_pattern_reads_back_from_its_filterset() {
        let pattern = narrowed("pytest -rA tests/sub 'tests/a.py::T::t[x/y)]'").unwrap();
        assert_eq!(Pattern::parse(&pattern.to_string()), Some(pattern));
    }

    #[test]
    fn a_keyword_expression_names_no_test_when_a_clause_holds_no_positive_keyword() {
        for value in [
            "not slow",
            "cart or not slow",
            "not (cart and slow)",
            "not(cart)",
            "(cart or (not slow))",
            "not not not slow",
            "not",
        ] {
            assert!(keyword_negated(value), "{value}");
        }
        for value in [
            "cart",
            "cart and not slow",
            "cart or slow",
            "(not slow and cart) or bag",
            "(cart or bag) and not slow",
            "not not cart",
            "not_slow",
            "test_cart[not]",
        ] {
            assert!(!keyword_negated(value), "{value}");
        }
        assert!(names_tests_in("pytest -k 'cart and not slow'"));
        assert!(!names_tests_in("pytest -k 'not slow'"));
        assert!(!names_tests_in("pytest -k 'cart or not slow'"));
    }

    fn names_tests_in(command: &str) -> bool {
        Python.names_tests(&rec(command), false)
    }

    #[test]
    fn narrows_no_keyword_or_marker_expression() {
        // pytest's `-k` matches marker names and other keywords as well as
        // node ids, so `-k slow` selects the fixture's `test_marked`.
        for tail in [
            "-k slow",
            "-k 'a and not b'",
            "-kslow",
            "-m slow",
            "--deselect tests/a.py::t",
            "--lf",
            "--sw",
            "--ignore tests/sub",
            "--co",
        ] {
            assert_eq!(narrowed(&format!("{GATE} {tail}")), None, "{tail}");
        }
    }

    #[test]
    fn narrows_nothing_across_scopes_launchers_or_a_narrowed_gate() {
        assert_eq!(narrowed(GATE), None, "a whole run is not narrowed");
        assert_eq!(narrowed("pytest -rA tests -v"), None);
        assert_eq!(
            narrowed("pytest -rA other/a.py::t"),
            None,
            "outside the gate"
        );
        assert_eq!(narrowed("pytest -rA ../tests/a.py::t"), None);
        assert_eq!(
            narrowed("pytest tests/a.py::t"),
            Some(node("tests/a.py::t"))
        );
        assert_eq!(
            narrows("python -m pytest -rA tests/a.py::t", GATE, &config()),
            None
        );
        assert_eq!(
            narrows("pytest -p xdist tests/a.py::t", "pytest tests", &config()),
            None
        );
        assert_eq!(
            narrows("pytest tests/a.py::t", "pytest tests -k a", &config()),
            None
        );
        assert_eq!(
            narrows("pytest tests/a.py::t", "pytest tests/a.py::u", &config()),
            None
        );
        assert_eq!(
            narrows(
                "pytest --cov src tests/a.py::t",
                "pytest --cov src tests",
                &config()
            ),
            None,
            "an option of unknown arity hides which words are paths"
        );
        assert_eq!(narrowed("pytest -rA tests/a.py::t | tail"), None);
    }

    fn node(id: &str) -> Pattern {
        node_pattern(id).unwrap()
    }

    #[test]
    fn the_default_rerun_keeps_the_options_and_drops_paths_and_selection() {
        assert_eq!(
            default_rerun(&rec(
                "cd py && uv run pytest -x -p no:cacheprovider tests -k slow tests/a.py::t"
            ))
            .as_deref(),
            Some("cd py && uv run pytest -x -p no:cacheprovider {ids}")
        );
        assert_eq!(
            default_rerun(&rec("python -m pytest -vrA --tb=short")).as_deref(),
            Some("python -m pytest -vrA --tb=short {ids}")
        );
        assert_eq!(default_rerun(&rec("pytest --cov src tests")), None);
        assert_eq!(default_rerun(&rec("pytest tests | tail")), None);
    }

    #[test]
    fn junit_cases_map_to_node_ids() {
        let proj = tempfile::tempdir().unwrap();
        for file in [
            "pkg/tests/test_k.py",
            "pkg/tests/test_m.py",
            "pkg/tests/test_c.py",
            "other/test_far.py",
        ] {
            let path = proj.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
        }
        let root = proj.path().join("pkg");
        let root = root.to_string_lossy().replace('\\', "/");
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner/report/pytest-junit.xml");
        let cases = crate::gate::runner::report::read_report(&fixture, ReportFormat::Junit)
            .expect("the fixture reads");
        let ids = Python
            .report_ids(PYTEST, &cases, Some(&root))
            .expect("pytest maps a report");
        assert_eq!(
            ids.passed,
            [
                "../other/test_far.py::test_far",
                "tests/test_k.py::TestG::test_p[a.b]",
                "tests/test_m.py::TestH::test_q[x.y]"
            ]
        );
        assert_eq!(
            ids.failed,
            [
                "tests/test_c.py",
                "tests/test_k.py::test_top",
                "tests/test_m.py::test_r"
            ]
        );
    }
}
