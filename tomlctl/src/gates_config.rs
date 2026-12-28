// The project's gates config: how a wrapped gate command maps to a test
// runner, the named-files and apply forms of a format or lint gate, and the
// transient-failure patterns. Read from the working tree by `load`, or as
// committed at HEAD by `load_at_head` for a milestone that edits the file,
// which falls back to the working tree when git ignores the file.

// Some accessors have no caller yet.
#![allow(dead_code)]

use std::path::Path;

use regex::Regex;
use toml::{Table, Value};

use crate::config_fields::{optional_text, said_of, strings, text};
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::runner::ReportFormat;
use crate::generated::{PathGlobs, canonical_path};
use crate::git_stdin::{git_at, git_failed, git_output, git_stdout};
use crate::io::{parse_toml_reason, read_optional_table};

pub(crate) const CONFIG: &str = ".claude/gates.toml";

const TOP_KEYS: [&str; 4] = ["transient", "transient_defaults", "close", "gate"];

/// `close`'s values: skip the closing full run a covering narrow pass makes
/// redundant, or always run it.
const CLOSE_COVERED: &str = "covered";
const CLOSE_FULL: &str = "full";

/// The tier of a gate list's build entries, which run before every other
/// entry of a base list and write no block of their own.
pub(crate) const SETUP_TIER: &str = "setup";

const GATE_KEYS: [&str; 15] = [
    "match",
    "needs",
    "runner",
    "runners",
    "tier",
    "extra_args",
    "timeout_s",
    "rerun",
    "files",
    "fix",
    "paths",
    "build_lock",
    "transient",
    "retry",
    "rerun_max_s",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tier {
    Cheap,
    Suite,
}

impl Tier {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Tier::Cheap => "cheap",
            Tier::Suite => "suite",
        }
    }
}

#[derive(Debug)]
pub(crate) struct Gate {
    /// The `match` regex as written.
    pub(crate) pattern: String,
    matcher: Regex,
    pub(crate) runner: Option<String>,
    pub(crate) tier: Option<Tier>,
    pub(crate) extra_args: Option<String>,
    pub(crate) timeout_s: Option<u64>,
    pub(crate) rerun: Option<String>,
    pub(crate) files: Option<String>,
    pub(crate) fix: Option<String>,
    /// The `paths` globs as written; empty when the entry gives none.
    pub(crate) path_globs: Vec<String>,
    paths: PathGlobs,
    pub(crate) build_lock: Option<bool>,
    /// The entry's own `transient` patterns as written.
    pub(crate) transient_patterns: Vec<String>,
    /// `retry`: 0, or 1 to retry a failing run once whatever its log says.
    pub(crate) retry: u32,
    /// `rerun_max_s`: the longest a narrow rerun may be expected to take;
    /// none leaves the list's default.
    pub(crate) rerun_max_s: Option<u64>,
    /// `runners`: the test runners a wrapper command runs, each with the
    /// report it leaves; empty for an entry that is not a wrapper.
    pub(crate) runners: Vec<InnerRunner>,
    /// `needs`: the gate commands that build what this command runs, which a
    /// narrow or base list runs before it.
    pub(crate) needs: Vec<String>,
}

/// One test runner a wrapper gate runs.
#[derive(Debug)]
pub(crate) struct InnerRunner {
    pub(crate) runner: String,
    /// The report's path or glob as written, relative to the directory the
    /// gate runs from.
    pub(crate) report: String,
    /// The `match` regex as written, over an accept check's command.
    pub(crate) pattern: String,
    matcher: Regex,
    /// `format`; none leaves the runner's own report format.
    pub(crate) format: Option<ReportFormat>,
}

impl InnerRunner {
    /// Whether the runner's `match` regex finds a match anywhere in `command`.
    pub(crate) fn matches(&self, command: &str) -> bool {
        self.matcher.is_match(command)
    }
}

impl Gate {
    /// Whether the entry's `match` regex finds a match anywhere in `command`;
    /// an anchored pattern is how an entry claims the whole command.
    pub(crate) fn matches(&self, command: &str) -> bool {
        self.matcher.is_match(command)
    }

    /// Whether `path`, repo-relative, is one the entry's `files` and `fix`
    /// forms apply to, however it is spelt and in any letter case.
    pub(crate) fn covers(&self, path: &str) -> bool {
        self.paths.is_match(&canonical_path(path))
    }
}

#[derive(Debug)]
pub(crate) struct GatesConfig {
    /// The `transient` patterns as written, in file order.
    pub(crate) transient_patterns: Vec<String>,
    transient: Vec<Regex>,
    /// `transient_defaults`: whether a gate run prepends the built-in network
    /// patterns. True unless the file sets it `false`.
    pub(crate) transient_defaults: bool,
    /// `close = "full"`: a milestone always owes its closing full run, even
    /// after a narrow pass that covered every failure of the run before it.
    pub(crate) close_full: bool,
    gates: Vec<Gate>,
}

impl Default for GatesConfig {
    fn default() -> Self {
        GatesConfig {
            transient_patterns: Vec::new(),
            transient: Vec::new(),
            transient_defaults: true,
            close_full: false,
            gates: Vec::new(),
        }
    }
}

impl GatesConfig {
    pub(crate) fn entries(&self) -> &[Gate] {
        &self.gates
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.gates.is_empty() && self.transient.is_empty()
    }

    /// The first `[[gate]]` entry, in file order, whose `match` fits `command`.
    pub(crate) fn lookup(&self, command: &str) -> Option<&Gate> {
        self.gates.iter().find(|gate| gate.matches(command))
    }

    /// Whether any `transient` pattern matches `text`.
    pub(crate) fn is_transient(&self, text: &str) -> bool {
        self.transient.iter().any(|re| re.is_match(text))
    }
}

/// The config in the working tree under `root`. Empty with no file; `Err`
/// names the entry and key on a malformed file.
pub(crate) fn load(root: &Path) -> Result<GatesConfig, String> {
    match read_optional_table(&root.join(CONFIG)).map_err(|(_, reason)| reason)? {
        Some(table) => read(root, &table),
        None => Ok(GatesConfig::default()),
    }
}

/// [`load`] for a verb that cannot go on without it: a config it cannot read
/// is refused by name.
pub(crate) fn load_or_refusal(root: &Path) -> anyhow::Result<GatesConfig> {
    load(root).map_err(|reason| {
        tagged_err(
            ErrorKind::Validation,
            Some(root.join(CONFIG)),
            format!("{CONFIG}: {reason}"),
        )
    })
}

/// The config as committed at `HEAD` in the repository at `root`. When `HEAD`
/// has no such file, or no commit exists yet, the working tree's file is read
/// if git ignores it, since an ignored config is never committed, and the
/// config is empty otherwise. `Err` when git cannot be run or the file read is
/// malformed.
pub(crate) fn load_at_head(root: &Path) -> Result<GatesConfig, String> {
    let spec = format!("HEAD:./{CONFIG}");
    let what = format!("git rev-parse {spec}");
    let probe = git_output(
        git_at(root).args(["rev-parse", "--verify", "--quiet", &spec]),
        &what,
    )
    .map_err(|e| e.to_string())?;
    match probe.status.code() {
        Some(0) => {}
        // `--verify --quiet` exits 1, printing nothing, for an object that
        // does not exist, an unborn HEAD included.
        Some(1) if probe.stdout.is_empty() => {
            return if ignored(root)? {
                load(root).map_err(|reason| format!("{CONFIG}: {reason}"))
            } else {
                Ok(GatesConfig::default())
            };
        }
        _ => return Err(git_failed(&what, &probe).to_string()),
    }
    let oid = String::from_utf8_lossy(&probe.stdout).trim().to_string();
    let blob = git_stdout(
        git_at(root).args(["cat-file", "blob", &oid]),
        &format!("git cat-file blob {oid}"),
    )
    .map_err(|e| e.to_string())?;
    let text =
        String::from_utf8(blob).map_err(|_| format!("{CONFIG} at HEAD is not valid UTF-8"))?;
    parse(root, &text).map_err(|e| format!("{CONFIG} at HEAD: {e}"))
}

/// Whether git's ignore rules hide the config's path at `root`. A tracked
/// file is never reported ignored.
fn ignored(root: &Path) -> Result<bool, String> {
    let what = format!("git check-ignore {CONFIG}");
    let out = git_output(
        git_at(root).args(["check-ignore", "-q", "--", CONFIG]),
        &what,
    )
    .map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(git_failed(&what, &out).to_string()),
    }
}

fn parse(root: &Path, text: &str) -> Result<GatesConfig, String> {
    read(root, &parse_toml_reason(text)?)
}

fn read(root: &Path, table: &Table) -> Result<GatesConfig, String> {
    for key in table.keys() {
        if !TOP_KEYS.contains(&key.as_str()) {
            return Err(format!("unknown top-level key `{key}`"));
        }
    }
    let transient = transient(table, "")?;
    let mut config = GatesConfig {
        transient_patterns: as_written(&transient),
        transient,
        ..GatesConfig::default()
    };
    match table.get("transient_defaults") {
        None => {}
        Some(Value::Boolean(b)) => config.transient_defaults = *b,
        Some(_) => return Err("`transient_defaults` must be true or false".to_string()),
    }
    match table.get("close") {
        None => {}
        Some(Value::String(close)) if close == CLOSE_FULL => config.close_full = true,
        Some(Value::String(close)) if close == CLOSE_COVERED => {}
        Some(_) => {
            return Err(format!(
                "`close` must be \"{CLOSE_COVERED}\" or \"{CLOSE_FULL}\""
            ));
        }
    }
    if let Some(raw) = table.get("gate") {
        let entries = raw
            .as_array()
            .ok_or_else(|| "`gate` must be an array of tables".to_string())?;
        for (index, entry) in entries.iter().enumerate() {
            let table = entry
                .as_table()
                .ok_or_else(|| format!("gate[{index}] must be a table"))?;
            config.gates.push(parse_gate(root, table, index)?);
        }
    }
    Ok(config)
}

fn parse_gate(root: &Path, table: &Table, index: usize) -> Result<Gate, String> {
    let matcher = match_key(table, &format!("gate[{index}]"))?;
    let pattern = matcher.as_str().to_string();
    let who = format!("gate[{index}] (match {pattern:?})");
    for key in table.keys() {
        if !GATE_KEYS.contains(&key.as_str()) {
            return Err(format!("{who}: unknown key `{key}`"));
        }
    }
    let tier = match optional_text(table, "tier", &who)?.as_deref() {
        None => None,
        Some("cheap") => Some(Tier::Cheap),
        Some("suite") => Some(Tier::Suite),
        Some(other) => {
            return Err(format!(
                "{who}: `tier` {other:?} must be \"cheap\" or \"suite\""
            ));
        }
    };
    let timeout_s = match table.get("timeout_s") {
        None => None,
        Some(Value::Integer(n)) if *n > 0 => Some(*n as u64),
        Some(_) => return Err(format!("{who}: `timeout_s` must be a positive integer")),
    };
    let build_lock = match table.get("build_lock") {
        None => None,
        Some(Value::Boolean(b)) => Some(*b),
        Some(_) => return Err(format!("{who}: `build_lock` must be true or false")),
    };
    let retry = match table.get("retry") {
        None => 0,
        Some(Value::Integer(n)) if (0..=1).contains(n) => *n as u32,
        Some(_) => return Err(format!("{who}: `retry` must be 0 or 1")),
    };
    let rerun_max_s = match table.get("rerun_max_s") {
        None => None,
        Some(Value::Integer(n)) if *n > 0 => Some(*n as u64),
        Some(_) => return Err(format!("{who}: `rerun_max_s` must be a positive integer")),
    };
    let transient_patterns = as_written(&transient(table, &who)?);
    let runner = optional_text(table, "runner", &who)?;
    let runners = match table.get("runners") {
        None => Vec::new(),
        Some(raw) => parse_runners(raw, &who)?,
    };
    if runner.is_some() && !runners.is_empty() {
        return Err(format!(
            "{who}: give `runner` for one test runner or `runners` for a wrapper, not both"
        ));
    }
    let needs = strings(table, "needs", &who)?;
    let files = optional_text(table, "files", &who)?;
    let fix = optional_text(table, "fix", &who)?;
    let path_globs: Vec<String> = strings(table, "paths", &who)?
        .iter()
        .map(|glob| glob.trim_start_matches("./").to_string())
        .collect();
    if path_globs.is_empty() && table.contains_key("paths") {
        return Err(format!("{who}: `paths` must name at least one glob"));
    }
    for (key, form) in [("files", &files), ("fix", &fix)] {
        if form.is_some() && path_globs.is_empty() {
            return Err(format!(
                "{who}: a `{key}` form needs `paths` naming the files it applies to"
            ));
        }
    }
    let paths = PathGlobs::new(root, &path_globs).map_err(|e| format!("{who}: `paths` {e}"))?;
    Ok(Gate {
        pattern,
        matcher,
        runner,
        tier,
        extra_args: optional_text(table, "extra_args", &who)?,
        timeout_s,
        rerun: optional_text(table, "rerun", &who)?,
        files,
        fix,
        path_globs,
        paths,
        build_lock,
        transient_patterns,
        retry,
        rerun_max_s,
        runners,
        needs,
    })
}

/// A wrapper's `runners`: a non-empty array of tables, each naming a runner
/// once, in letters, digits, `-` and `_` since the id names its id files.
fn parse_runners(raw: &Value, who: &str) -> Result<Vec<InnerRunner>, String> {
    let shape = || format!("{who}: `runners` must be a non-empty array of tables");
    let items = raw
        .as_array()
        .filter(|items| !items.is_empty())
        .ok_or_else(shape)?;
    let mut runners: Vec<InnerRunner> = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let table = item.as_table().ok_or_else(shape)?;
        let here = format!("{who}: runners[{at}]");
        for key in table.keys() {
            if !["runner", "report", "match", "format"].contains(&key.as_str()) {
                return Err(format!("{here}: unknown key `{key}`"));
            }
        }
        let runner = text(table, "runner", &here)?;
        if !runner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!(
                "{here}: `runner` {runner:?} must be letters, digits, `-` or `_`"
            ));
        }
        if runners.iter().any(|known| known.runner == runner) {
            return Err(format!("{here}: runner {runner:?} is named twice"));
        }
        let report = text(table, "report", &here)?;
        let matcher = match_key(table, &here)?;
        let format = match optional_text(table, "format", &here)?.as_deref() {
            None => None,
            Some(text) => Some(
                ReportFormat::parse(text)
                    .filter(|format| *format != ReportFormat::Console)
                    .ok_or_else(|| {
                        format!(
                            "{here}: `format` {text:?} must be \"junit\", \"trx\" or \"vitest-json\""
                        )
                    })?,
            ),
        };
        runners.push(InnerRunner {
            runner,
            report,
            pattern: matcher.as_str().to_string(),
            matcher,
            format,
        });
    }
    Ok(runners)
}

/// The required `match` regex of `who`.
fn match_key(table: &Table, who: &str) -> Result<Regex, String> {
    let at = format!("{who}: `match`");
    let value = table
        .get("match")
        .ok_or_else(|| format!("{at} is missing"))?;
    regex_at(value, &at)
}

/// The `transient` regexes of `who`, none when the key is absent.
fn transient(table: &Table, who: &str) -> Result<Vec<Regex>, String> {
    let Some(raw) = table.get("transient") else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(|| said_of(who, "`transient` must be an array of regex strings"))?
        .iter()
        .enumerate()
        .map(|(index, item)| regex_at(item, &said_of(who, &format!("transient[{index}]"))))
        .collect()
}

/// The regex `value` holds, compiled untrimmed, since a space at its edge is
/// part of the pattern.
fn regex_at(value: &Value, at: &str) -> Result<Regex, String> {
    let pattern = value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("{at} must be a non-blank regex string"))?;
    Regex::new(pattern).map_err(|e| format!("{at} {pattern:?}: bad regex: {e}"))
}

fn as_written(patterns: &[Regex]) -> Vec<String> {
    patterns.iter().map(|re| re.as_str().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::test_support::{git as run_git, git_available};

    const FULL: &str = r#"
transient = ["rust-lld: failed to write output.*[Pp]ermission denied"]

[[gate]]
match = '^bun run --cwd web test\b'
runner = "vitest"
tier = "suite"
extra_args = "-- {args}"
timeout_s = 600
rerun = "bun run --cwd web test -- -t {ids}"
files = "bunx oxfmt --check {files}"
fix = "bunx oxfmt {files}"
paths = ["web/**/*.ts", "./web/*.vue"]
build_lock = true
transient = ["ECONNREFUSED 127\\.0\\.0\\.1"]
retry = 1
rerun_max_s = 120

[[gate]]
match = '^cargo clippy'
tier = "cheap"
files = "cargo clippy --workspace --locked"
paths = ["tomlctl/**/*.rs"]
"#;

    fn parse(text: &str) -> Result<GatesConfig, String> {
        super::parse(Path::new("no-such-root"), text)
    }

    #[test]
    fn reads_every_documented_key() {
        let config = parse(FULL).unwrap();
        assert_eq!(
            config.transient_patterns,
            ["rust-lld: failed to write output.*[Pp]ermission denied"]
        );
        assert!(config.is_transient("rust-lld: failed to write output foo: Permission denied"));
        assert!(!config.is_transient("error[E0308]: mismatched types"));
        let gate = &config.entries()[0];
        assert_eq!(gate.pattern, r"^bun run --cwd web test\b");
        assert_eq!(gate.runner.as_deref(), Some("vitest"));
        assert_eq!(gate.tier, Some(Tier::Suite));
        assert_eq!(gate.extra_args.as_deref(), Some("-- {args}"));
        assert_eq!(gate.timeout_s, Some(600));
        assert_eq!(
            gate.rerun.as_deref(),
            Some("bun run --cwd web test -- -t {ids}")
        );
        assert_eq!(gate.files.as_deref(), Some("bunx oxfmt --check {files}"));
        assert_eq!(gate.fix.as_deref(), Some("bunx oxfmt {files}"));
        assert_eq!(gate.path_globs, ["web/**/*.ts", "web/*.vue"]);
        assert_eq!(gate.build_lock, Some(true));
        assert_eq!(gate.transient_patterns, [r"ECONNREFUSED 127\.0\.0\.1"]);
        assert_eq!(gate.retry, 1);
        assert_eq!(gate.rerun_max_s, Some(120));
        assert!(config.transient_defaults);
        let clippy = &config.entries()[1];
        assert_eq!(clippy.tier, Some(Tier::Cheap));
        assert_eq!(clippy.runner, None);
        assert_eq!(clippy.build_lock, None);
        assert!(clippy.transient_patterns.is_empty());
        assert_eq!(clippy.retry, 0);
        assert_eq!(clippy.rerun_max_s, None);
    }

    #[test]
    fn transient_defaults_are_on_unless_the_file_turns_them_off() {
        assert!(GatesConfig::default().transient_defaults);
        assert!(parse("").unwrap().transient_defaults);
        let off = parse("transient_defaults = false\n").unwrap();
        assert!(!off.transient_defaults);
        let err = parse("transient_defaults = \"no\"\n").err().unwrap();
        assert!(err.contains("`transient_defaults`"), "{err}");
    }

    #[test]
    fn closing_run_close_reads_covered_by_default_and_full_when_set() {
        assert!(!GatesConfig::default().close_full);
        assert!(!parse("").unwrap().close_full);
        assert!(!parse("close = \"covered\"\n").unwrap().close_full);
        assert!(parse("close = \"full\"\n").unwrap().close_full);
        let err = parse("close = \"never\"\n").err().unwrap();
        assert!(err.contains("`close`"), "{err}");
    }

    #[test]
    fn paths_match_with_case_folded_and_dot_slash_ignored() {
        let config = parse(FULL).unwrap();
        let gate = &config.entries()[0];
        assert!(gate.covers("web/src/a.ts"));
        assert!(gate.covers("./Web/App.vue"));
        assert!(!gate.covers("web/src/App.vue"));
        assert!(!gate.covers("api/a.ts"));
    }

    #[test]
    fn a_gate_covers_an_uncanonical_path() {
        let text = "[[gate]]\nmatch = 'x'\npaths = [\"a/b\", \"src/*.rs\"]\n";
        let config = parse(text).unwrap();
        let gate = &config.entries()[0];
        for path in ["a/b", "a//b", "a/./b", ".\\a\\b", "src/.//x.rs"] {
            assert!(gate.covers(path), "{path}");
        }
        assert!(!gate.covers("a//c") && !gate.covers("src/./deep/x.rs"));
    }

    #[test]
    fn a_glob_that_does_not_parse_is_refused_by_gate_key_and_glob() {
        let text = "[[gate]]\nmatch = 'x'\npaths = [\"src/*.rs\", \"web/[\"]\n";
        let err = parse(text).expect_err("a malformed glob is refused");
        let said = "gate[0] (match \"x\"): `paths` glob \"web/[\": error parsing glob";
        assert!(err.starts_with(said), "{err}");
    }

    #[test]
    fn a_regex_keeps_the_spaces_at_its_edges() {
        let text = "transient = [\" busy \"]\n[[gate]]\nmatch = 'test '\ntransient = [\" late\"]\n";
        let config = parse(text).unwrap();
        assert_eq!(config.transient_patterns, [" busy "]);
        assert!(config.is_transient("is busy now") && !config.is_transient("busy"));
        assert_eq!(config.entries()[0].pattern, "test ");
        assert_eq!(config.entries()[0].transient_patterns, [" late"]);
    }

    #[test]
    fn lookup_returns_the_first_matching_entry() {
        let text = format!("{FULL}\n[[gate]]\nmatch = 'bun run'\nrunner = \"other\"\n");
        let config = parse(&text).unwrap();
        let hit = config
            .lookup("bun run --cwd web test -- --reporter=dot")
            .unwrap();
        assert_eq!(hit.runner.as_deref(), Some("vitest"));
        assert_eq!(
            config.lookup("bun run lint").unwrap().runner.as_deref(),
            Some("other")
        );
        assert!(
            config
                .lookup("bun run --cwd web tests")
                .is_some_and(|g| g.runner.as_deref() == Some("other"))
        );
        assert!(config.lookup("npm test").is_none());
    }

    #[test]
    fn narrow_build_needs_are_read_and_checked() {
        let text = "[[gate]]\nmatch = '^bun run test'\nneeds = [\"bun run build\"]\n";
        let config = parse(text).unwrap();
        assert_eq!(config.entries()[0].needs, ["bun run build"]);
        assert!(parse(FULL).unwrap().entries()[0].needs.is_empty());
        for bad in [
            "needs = \"bun run build\"",
            "needs = [\" \"]",
            "needs = [1]",
        ] {
            let text = format!("[[gate]]\nmatch = '^bun run test'\n{bad}\n");
            let err = parse(&text).expect_err("malformed needs are refused");
            assert!(err.contains("`needs`"), "{err}");
        }
    }

    #[test]
    fn missing_or_empty_config_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let config = load(dir.path()).unwrap();
        assert!(config.is_empty() && config.lookup("cargo test").is_none());
        assert!(parse("").unwrap().is_empty());
    }

    #[test]
    fn malformed_configs_name_the_entry() {
        let first = "gate[0] (match \"^bun run --cwd web test\\\\b\")";
        let cases = [
            (
                format!("{FULL}extra = 1\n"),
                "gate[1]",
                "unknown key `extra`",
            ),
            (
                FULL.replace("runner = \"vitest\"", "runner = \"vitest\"\nrunnr = \"x\""),
                first,
                "unknown key `runnr`",
            ),
            (
                FULL.replace("match = '^cargo clippy'", "match = '^cargo (clippy'"),
                "gate[1]",
                "bad regex",
            ),
            (
                FULL.replace("paths = [\"tomlctl/**/*.rs\"]\n", ""),
                "gate[1]",
                "`files` form needs `paths`",
            ),
            (
                FULL.replace("paths = [\"web/**/*.ts\", \"./web/*.vue\"]\n", ""),
                first,
                "`files` form needs `paths`",
            ),
            (
                FULL.replace("tier = \"suite\"", "tier = \"slow\""),
                first,
                "`tier`",
            ),
            (
                FULL.replace("timeout_s = 600", "timeout_s = 0"),
                first,
                "`timeout_s`",
            ),
            (
                FULL.replace("build_lock = true", "build_lock = \"yes\""),
                first,
                "`build_lock`",
            ),
            (FULL.replace("retry = 1", "retry = 2"), first, "`retry`"),
            (
                FULL.replace("rerun_max_s = 120", "rerun_max_s = 0"),
                first,
                "`rerun_max_s`",
            ),
            (
                FULL.replace("[\"ECONNREFUSED", "[\"(ECONNREFUSED"),
                first,
                "transient[0]",
            ),
            (
                FULL.replace("paths = [\"tomlctl/**/*.rs\"]", "paths = []"),
                "gate[1]",
                "`paths`",
            ),
            (
                FULL.replace("match = '^cargo clippy'\n", ""),
                "gate[1]",
                "`match` is missing",
            ),
        ];
        for (text, who, needle) in cases {
            let err = parse(&text).expect_err("malformed config is refused");
            assert!(err.contains(who) && err.contains(needle), "{err}");
        }
    }

    const WRAPPER: &str = r#"
[[gate]]
match = '^bun run gates$'
runners = [
  { runner = "vitest", report = "reports/vitest.json", match = 'vitest' },
  { runner = "pytest", report = "reports/py-*.xml", match = '^pytest\b', format = "junit" },
]
"#;

    #[test]
    fn wrapper_runners_are_read_in_order_with_their_reports() {
        let config = parse(WRAPPER).unwrap();
        let gate = config.lookup("bun run gates").unwrap();
        assert_eq!(gate.runner, None);
        let runners: Vec<(&str, &str, Option<ReportFormat>)> = gate
            .runners
            .iter()
            .map(|inner| (inner.runner.as_str(), inner.report.as_str(), inner.format))
            .collect();
        assert_eq!(
            runners,
            [
                ("vitest", "reports/vitest.json", None),
                ("pytest", "reports/py-*.xml", Some(ReportFormat::Junit)),
            ]
        );
        assert!(gate.runners[0].matches("npx vitest run src/a"));
        assert!(!gate.runners[1].matches("npx vitest run src/a"));
        assert!(gate.runners[1].matches("pytest tests/test_a.py"));
    }

    #[test]
    fn malformed_wrapper_runners_are_refused() {
        let cases = [
            (
                WRAPPER.replace("runners = [", "runner = \"vitest\"\nrunners = ["),
                "not both",
            ),
            (
                "[[gate]]\nmatch = 'x'\nrunners = []\n".to_string(),
                "non-empty array of tables",
            ),
            (
                WRAPPER.replace("runner = \"pytest\"", "runner = \"vitest\""),
                "named twice",
            ),
            (
                WRAPPER.replace("runner = \"pytest\"", "runner = \"py/test\""),
                "letters, digits",
            ),
            (
                WRAPPER.replace("report = \"reports/vitest.json\", ", ""),
                "`report` is missing",
            ),
            (
                WRAPPER.replace("match = 'vitest'", "match = '('"),
                "bad regex",
            ),
            (
                WRAPPER.replace("format = \"junit\"", "format = \"console\""),
                "`format`",
            ),
            (
                WRAPPER.replace("format = \"junit\"", "frmat = \"junit\""),
                "unknown key `frmat`",
            ),
        ];
        for (text, needle) in cases {
            let err = parse(&text).expect_err("malformed runners are refused");
            assert!(err.contains("gate[0]") && err.contains(needle), "{err}");
        }
    }

    #[test]
    fn a_fix_form_without_paths_is_refused() {
        let text = "[[gate]]\nmatch = '^rustfmt'\nfix = \"rustfmt {file}\"\n";
        let err = parse(text).err().unwrap();
        assert!(
            err.contains("gate[0]") && err.contains("`fix` form needs `paths`"),
            "{err}"
        );
    }

    #[test]
    fn malformed_top_level_is_refused() {
        let unknown = format!("budget = 3\n{FULL}");
        assert!(
            parse(&unknown)
                .err()
                .unwrap()
                .contains("unknown top-level key `budget`")
        );
        let bad = FULL.replace("[Pp]ermission", "[Pp ermission");
        let err = parse(&bad).err().unwrap();
        assert!(
            err.contains("transient[0]") && err.contains("bad regex"),
            "{err}"
        );
    }

    fn seed(root: &Path) {
        run_git(root, &["init", "-q"]);
        run_git(root, &["config", "user.email", "t@example.com"]);
        run_git(root, &["config", "user.name", "t"]);
        run_git(root, &["config", "commit.gpgsign", "false"]);
    }

    #[test]
    fn load_at_head_reads_the_committed_file() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        seed(root);
        assert!(load_at_head(root).unwrap().is_empty(), "unborn HEAD");
        fs::write(root.join("README"), "x\n").unwrap();
        run_git(root, &["add", "README"]);
        run_git(root, &["commit", "-q", "-m", "first"]);
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(CONFIG), "[[gate]]\nmatch = '^npm test'\n").unwrap();
        assert!(
            load_at_head(root).unwrap().is_empty(),
            "HEAD without the file"
        );
        assert_eq!(load(root).unwrap().entries().len(), 1);
        run_git(root, &["add", CONFIG]);
        run_git(root, &["commit", "-q", "-m", "second"]);
        fs::write(
            root.join(CONFIG),
            "[[gate]]\nmatch = '^bun test'\nbogus = 1\n",
        )
        .unwrap();
        let head = load_at_head(root).unwrap();
        assert_eq!(head.entries().len(), 1);
        assert!(head.lookup("npm test").is_some());
        assert!(load(root).err().unwrap().contains("unknown key `bogus`"));
    }

    #[test]
    fn load_at_head_refuses_a_malformed_committed_file() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        seed(root);
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(CONFIG), "[[gate]]\nmatch = '('\n").unwrap();
        run_git(root, &["add", CONFIG]);
        run_git(root, &["commit", "-q", "-m", "bad"]);
        let err = load_at_head(root).err().unwrap();
        assert!(err.contains("at HEAD") && err.contains("gate[0]"), "{err}");
    }

    #[test]
    fn local_mode_gates_config_reads_an_ignored_file_from_the_working_tree() {
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        seed(root);
        fs::write(root.join("README"), "x\n").unwrap();
        run_git(root, &["add", "README"]);
        run_git(root, &["commit", "-q", "-m", "first"]);
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(CONFIG), "[[gate]]\nmatch = '^npm test'\n").unwrap();
        assert!(load_at_head(root).unwrap().is_empty(), "not ignored");

        let exclude = root.join(".git").join("info").join("exclude");
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(&exclude, format!("/{CONFIG}\n")).unwrap();
        let config = load_at_head(root).unwrap();
        assert!(config.lookup("npm test").is_some(), "ignored");

        fs::write(root.join(CONFIG), "[[gate]]\nmatch = '('\n").unwrap();
        let err = load_at_head(root).err().unwrap();
        assert!(err.contains(CONFIG) && err.contains("gate[0]"), "{err}");
    }
}
