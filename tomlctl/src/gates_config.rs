// The project's gates config: how a wrapped gate command maps to a test
// runner, the named-files and apply forms of a format or lint gate, and the
// transient-failure patterns. Read from the working tree by `load`, or as
// committed at HEAD by `load_at_head` for a milestone that edits the file.

// Some accessors have no caller yet.
#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::process::Command;

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use regex::Regex;
use toml::{Table, Value};

pub(crate) const CONFIG: &str = ".claude/gates.toml";

const TOP_KEYS: [&str; 2] = ["transient", "gate"];

const GATE_KEYS: [&str; 10] = [
    "match",
    "runner",
    "tier",
    "extra_args",
    "timeout_s",
    "rerun",
    "files",
    "fix",
    "paths",
    "build_lock",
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
    paths: GlobSet,
    pub(crate) build_lock: Option<bool>,
}

impl Gate {
    /// Whether the entry's `match` regex finds a match anywhere in `command`;
    /// an anchored pattern is how an entry claims the whole command.
    pub(crate) fn matches(&self, command: &str) -> bool {
        self.matcher.is_match(command)
    }

    /// Whether `path`, repo-relative, is one the entry's `files` and `fix`
    /// forms apply to. A leading `./` is ignored and case is folded.
    pub(crate) fn covers(&self, path: &str) -> bool {
        self.paths
            .is_match(path.replace('\\', "/").trim_start_matches("./"))
    }
}

#[derive(Debug, Default)]
pub(crate) struct GatesConfig {
    /// The `transient` patterns as written, in file order.
    pub(crate) transient_patterns: Vec<String>,
    transient: Vec<Regex>,
    gates: Vec<Gate>,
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
    let text = match fs::read_to_string(root.join(CONFIG)) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(GatesConfig::default()),
        Err(e) => return Err(format!("{CONFIG}: {e}")),
    };
    parse(&text)
}

/// The config as committed at `HEAD` in the repository at `root`. Empty when
/// `HEAD` has no such file or no commit exists yet; `Err` when git cannot be
/// run or the committed file is malformed.
pub(crate) fn load_at_head(root: &Path) -> Result<GatesConfig, String> {
    let spec = format!("HEAD:./{CONFIG}");
    let probe = git(root)
        .args(["rev-parse", "--verify", "--quiet", &spec])
        .output()
        .map_err(|e| format!("git rev-parse {spec}: {e}"))?;
    match probe.status.code() {
        Some(0) => {}
        // `--verify --quiet` exits 1, printing nothing, for an object that
        // does not exist, an unborn HEAD included.
        Some(1) if probe.stdout.is_empty() => return Ok(GatesConfig::default()),
        _ => {
            return Err(format!(
                "git rev-parse {spec} failed: {}",
                String::from_utf8_lossy(&probe.stderr).trim()
            ));
        }
    }
    let oid = String::from_utf8_lossy(&probe.stdout).trim().to_string();
    let out = git(root)
        .args(["cat-file", "blob", &oid])
        .output()
        .map_err(|e| format!("git cat-file blob {oid}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git cat-file blob {oid} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8(out.stdout)
        .map_err(|_| format!("{CONFIG} at HEAD is not valid UTF-8"))?;
    parse(&text).map_err(|e| format!("{CONFIG} at HEAD: {e}"))
}

/// `git -C root`, cleared of the discovery variables a git hook exports, so
/// `root` alone decides which repository is read.
fn git(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY");
    cmd
}

fn parse(text: &str) -> Result<GatesConfig, String> {
    let table: Table = toml::from_str(text)
        .map_err(|e| e.to_string().lines().next().unwrap_or_default().to_string())?;
    for key in table.keys() {
        if !TOP_KEYS.contains(&key.as_str()) {
            return Err(format!("unknown top-level key `{key}`"));
        }
    }
    let mut config = GatesConfig::default();
    if let Some(raw) = table.get("transient") {
        let items = raw
            .as_array()
            .ok_or_else(|| "`transient` must be an array of regex strings".to_string())?;
        for (index, item) in items.iter().enumerate() {
            let pattern = item
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| format!("transient[{index}] must be a non-blank regex string"))?;
            let re = Regex::new(pattern)
                .map_err(|e| format!("transient[{index}] {pattern:?}: bad regex: {e}"))?;
            config.transient_patterns.push(pattern.to_string());
            config.transient.push(re);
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
            config.gates.push(parse_gate(table, index)?);
        }
    }
    Ok(config)
}

fn parse_gate(table: &Table, index: usize) -> Result<Gate, String> {
    let pattern = match table.get("match").and_then(Value::as_str) {
        Some(text) if !text.trim().is_empty() => text.to_string(),
        _ => return Err(format!("gate[{index}]: `match` is missing or blank")),
    };
    let who = format!("gate[{index}] (match {pattern:?})");
    for key in table.keys() {
        if !GATE_KEYS.contains(&key.as_str()) {
            return Err(format!("{who}: unknown key `{key}`"));
        }
    }
    let matcher =
        Regex::new(&pattern).map_err(|e| format!("{who}: `match` is a bad regex: {e}"))?;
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
    let files = optional_text(table, "files", &who)?;
    let fix = optional_text(table, "fix", &who)?;
    let path_globs = match table.get("paths") {
        None => Vec::new(),
        Some(raw) => {
            let blank = || format!("{who}: `paths` must be a non-empty array of glob strings");
            let items = raw.as_array().ok_or_else(blank)?;
            let mut globs = Vec::new();
            for item in items {
                match item.as_str().map(str::trim) {
                    Some(text) if !text.is_empty() => {
                        globs.push(text.trim_start_matches("./").to_string());
                    }
                    _ => return Err(blank()),
                }
            }
            if globs.is_empty() {
                return Err(blank());
            }
            globs
        }
    };
    for (key, form) in [("files", &files), ("fix", &fix)] {
        if form.is_some() && path_globs.is_empty() {
            return Err(format!(
                "{who}: a `{key}` form needs `paths` naming the files it applies to"
            ));
        }
    }
    let mut builder = GlobSetBuilder::new();
    for glob in &path_globs {
        let built = GlobBuilder::new(glob)
            .literal_separator(true)
            .case_insensitive(true)
            .build()
            .map_err(|e| format!("{who}: `paths` glob {glob:?}: {e}"))?;
        builder.add(built);
    }
    let paths = builder
        .build()
        .map_err(|e| format!("{who}: `paths`: {e}"))?;
    Ok(Gate {
        pattern,
        matcher,
        runner: optional_text(table, "runner", &who)?,
        tier,
        extra_args: optional_text(table, "extra_args", &who)?,
        timeout_s,
        rerun: optional_text(table, "rerun", &who)?,
        files,
        fix,
        path_globs,
        paths,
        build_lock,
    })
}

/// An optional string key: `None` when absent, `Err` when present but not a
/// non-blank string.
fn optional_text(table: &Table, key: &str, who: &str) -> Result<Option<String>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(value) => match value.as_str() {
            Some(text) if !text.trim().is_empty() => Ok(Some(text.to_string())),
            _ => Err(format!("{who}: `{key}` must be a non-blank string")),
        },
    }
}

#[cfg(test)]
mod tests {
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

[[gate]]
match = '^cargo clippy'
tier = "cheap"
files = "cargo clippy --workspace --locked"
paths = ["tomlctl/**/*.rs"]
"#;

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
        let clippy = &config.entries()[1];
        assert_eq!(clippy.tier, Some(Tier::Cheap));
        assert_eq!(clippy.runner, None);
        assert_eq!(clippy.build_lock, None);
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
}
