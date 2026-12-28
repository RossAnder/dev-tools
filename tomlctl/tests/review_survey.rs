//! `tomlctl review survey` against sandbox repos with test-local detector
//! vocabularies. Every run starts with `--builtin` pointing at a temp-dir
//! catalogue, so no test reads the developer's claude dir or the shipped
//! vocabulary.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{cli, git_available, git_command, sandbox};
use serde_json::Value as JsonValue;

const SCOPE: &str = "t";

/// The concern and lens every fixture catalogue needs to validate.
const CONCERNS: &str = r#"
[concerns.logic]
meaning = "wrong output for a nameable input"
families = ["code"]
"#;

const CORRECTNESS: &str = r#"+++
id = "correctness"
status = "stable"
families = ["code"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["logic"]
activation = "floor"
slice = "per-subsystem"
+++
## Question
Does it compute the right thing?

## Owns
`logic` — wrong output.

## Probes — code
- off-by-one in ranges

## Does not flag
- confirmations
"#;

const STACKS: &str = r#"
[signals."lang:rust"]
kind = "stack"
meaning = "Rust crates"
detect = { files = ["**/Cargo.toml"] }

[signals."lang:ts"]
kind = "stack"
meaning = "TypeScript projects"
detect = { files = ["**/tsconfig.json"] }

[signals."lang:csharp"]
kind = "stack"
meaning = ".NET projects"
detect = { files = ["**/*.csproj"] }

[signals."framework:react"]
kind = "stack"
meaning = "React packages"
detect = { files = ["**/package.json"], manifest = ["dependencies.react", "devDependencies.react"] }

[signals."runtime:tokio"]
kind = "stack"
meaning = "tokio crates"
detect = { files = ["**/Cargo.toml"], manifest = ["dependencies.tokio", "workspace.dependencies.tokio"] }
"#;

struct Fixture {
    _dir: tempfile::TempDir,
    _catalogue: tempfile::TempDir,
    root: PathBuf,
    builtin: PathBuf,
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = git_command(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The moment `days` before now, as a git date.
fn days_ago(days: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("{} +0000", now - days * 86_400)
}

impl Fixture {
    /// A git sandbox and a catalogue whose vocabulary is `signals` plus the
    /// fixture concern.
    fn new(signals: &str) -> Option<Self> {
        if !git_available() {
            eprintln!("skipping: git is not available");
            return None;
        }
        let (dir, root) = sandbox();
        let catalogue = tempfile::tempdir().unwrap();
        let builtin = catalogue.path().join(tomlctl::layout::LENS_SKILL_DIR);
        fs::create_dir_all(builtin.join("lenses")).unwrap();
        fs::write(builtin.join("lenses/correctness.md"), CORRECTNESS).unwrap();
        let fixture = Self {
            _dir: dir,
            _catalogue: catalogue,
            root,
            builtin,
        };
        fixture.vocabulary(signals);
        Some(fixture)
    }

    fn vocabulary(&self, signals: &str) {
        fs::write(
            self.builtin.join("vocabulary.toml"),
            format!("{signals}\n{CONCERNS}"),
        )
        .unwrap();
    }

    fn write(&self, rel: &str, content: &str) -> &Self {
        let path = self.root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    fn remove(&self, rel: &str) -> &Self {
        fs::remove_file(self.root.join(rel)).unwrap();
        self
    }

    /// Stages everything and commits; returns the new HEAD.
    fn commit(&self, message: &str) -> String {
        git(&self.root, &["add", "-A"]);
        git(&self.root, &["commit", "-q", "-m", message]);
        git(&self.root, &["rev-parse", "HEAD"])
    }

    /// [`Self::commit`] with both the author and committer date set to `date`.
    fn commit_dated(&self, message: &str, date: &str) {
        git(&self.root, &["add", "-A"]);
        let out = git_command(&self.root)
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                message,
            ])
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git commit: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn store_path(&self) -> PathBuf {
        common::scope_review_store_path(&self.root, SCOPE)
    }

    fn tomlctl(&self) -> common::Command {
        let mut cmd = cli(&self.root);
        cmd.env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
        cmd
    }

    fn start(&self, base: &str) -> String {
        self.start_with(base, &[])
    }

    /// [`Self::start`] with extra `review run start` arguments.
    fn start_with(&self, base: &str, extra: &[&str]) -> String {
        let out = self
            .tomlctl()
            .args([
                "review",
                "run",
                "start",
                "--scope",
                SCOPE,
                "--command",
                "review",
                "--family",
                "code",
                "--depth",
                "quick",
                &format!("--base={base}"),
                "--builtin",
            ])
            .arg(&self.builtin)
            .args(extra)
            .assert()
            .success();
        let json: JsonValue =
            serde_json::from_slice(&out.get_output().stdout).expect("start prints JSON");
        json["run"].as_str().unwrap().to_string()
    }

    fn survey(&self, run: &str) -> JsonValue {
        let out = self
            .tomlctl()
            .args(["review", "survey", "--scope", SCOPE, "--run", run])
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("survey prints JSON")
    }

    fn stored_signals(&self) -> toml::Value {
        let path = self.store_path();
        let doc: toml::Value = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        doc["runs"][0]
            .get("signals")
            .cloned()
            .unwrap_or(toml::Value::Array(Vec::new()))
    }
}

/// The roots `survey` printed for a true signal; `None` when it was not true.
fn roots(out: &JsonValue, name: &str) -> Option<Vec<String>> {
    out["signals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .map(|s| {
            s["roots"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r.as_str().unwrap().to_string())
                .collect()
        })
}

fn unknown_reason(out: &JsonValue, name: &str) -> Option<String> {
    out["unknown"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .map(|s| s["reason"].as_str().unwrap().to_string())
}

fn stored(signals: &toml::Value, name: &str) -> Option<toml::Value> {
    signals
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"].as_str() == Some(name))
        .cloned()
}

#[test]
fn stack_signal_found_at_depth_three_with_roots() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write(
        "crates/inner/deep/Cargo.toml",
        "[package]\nname = \"deep\"\n\n[dependencies]\ntokio = \"1\"\n",
    )
    .write("crates/inner/deep/src/lib.rs", "pub fn f() {}\n")
    .write("README.md", "readme\n");
    let head = fx.commit("crate");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "lang:rust"),
        Some(vec!["crates/inner/deep".to_string()])
    );
    assert_eq!(
        roots(&out, "runtime:tokio"),
        Some(vec!["crates/inner/deep".to_string()]),
        "the manifest key is read from a Cargo.toml three levels down"
    );
    assert_eq!(roots(&out, "lang:ts"), None);
    let rust = stored(&fx.stored_signals(), "lang:rust").expect("lang:rust is stored");
    assert_eq!(rust["source"].as_str(), Some("detector"));
    assert_eq!(
        rust["roots"].as_array().unwrap()[0].as_str(),
        Some("crates/inner/deep")
    );
}

#[test]
fn central_package_management_detects_efcore() {
    let vocabulary = r#"
[signals."db:efcore"]
kind = "stack"
meaning = "Entity Framework Core"
detect = { files = ["**/*.csproj", "**/Directory.Packages.props", "**/packages.config"], contains = ['Microsoft\.EntityFrameworkCore'] }

[signals."db:dapper"]
kind = "stack"
meaning = "Dapper"
detect = { files = ["**/*.csproj", "**/Directory.Packages.props", "**/packages.config"], contains = ['(Include|id)="(Dapper|Microsoft\.Data\.SqlClient|System\.Data\.SqlClient)[",. ]'] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write(
        "Directory.Packages.props",
        "<Project>\r\n  <PropertyGroup>\r\n    <ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>\r\n  </PropertyGroup>\r\n  <ItemGroup>\r\n    <PackageVersion Include=\"Microsoft.EntityFrameworkCore.SqlServer\" Version=\"8.0.0\" />\r\n    <PackageVersion Include=\"Serilog\" Version=\"3.1.1\" />\r\n  </ItemGroup>\r\n</Project>\r\n",
    )
    .write(
        "src/App/App.csproj",
        "<Project Sdk=\"Microsoft.NET.Sdk\">\r\n  <ItemGroup>\r\n    <PackageReference Include=\"Serilog\" />\r\n  </ItemGroup>\r\n</Project>\r\n",
    );
    let head = fx.commit("cpm");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "db:efcore"),
        Some(vec![".".to_string()]),
        "the version lives only in the root Directory.Packages.props"
    );
    assert_eq!(roots(&out, "db:dapper"), None);
}

#[test]
fn polyglot_repo_records_separate_roots_per_stack() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write("server/Cargo.toml", "[package]\nname = \"server\"\n")
        .write("server/src/main.rs", "fn main() {}\n")
        .write(
            "web/package.json",
            r#"{"name": "web", "dependencies": {"react": "^18.0.0"}}"#,
        )
        .write("web/tsconfig.json", "{}\n")
        .write(
            "tools/package.json",
            r#"{"name": "tools", "dependencies": {"left-pad": "1"}}"#,
        )
        .write("api/Api.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />\n");
    let head = fx.commit("polyglot");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(roots(&out, "lang:rust"), Some(vec!["server".to_string()]));
    assert_eq!(roots(&out, "lang:ts"), Some(vec!["web".to_string()]));
    assert_eq!(roots(&out, "lang:csharp"), Some(vec!["api".to_string()]));
    assert_eq!(
        roots(&out, "framework:react"),
        Some(vec!["web".to_string()]),
        "tools/package.json has no react dependency"
    );
    assert_eq!(roots(&out, "runtime:tokio"), None);
}

#[test]
fn health_count_uses_per_stack_pattern_and_threshold() {
    let vocabulary = format!(
        "{STACKS}{}",
        r##"
[signals.test-ratio-high]
kind = "health"
meaning = "tests per kloc at HEAD"
[signals.test-ratio-high.detect]
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }
count."lang:ts" = { files = ["**/*.ts"], patterns = ["\ntest("] }
count."lang:csharp" = { files = ["**/*.cs"], patterns = ["[Fact"] }

[signals.test-growth]
kind = "health"
meaning = "tests per kloc added in the window"
[signals.test-growth.detect]
window = 90
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }
count."lang:ts" = { files = ["**/*.ts"], patterns = ["\ntest("] }

[signals.ts-tests]
kind = "health"
meaning = "at least two TypeScript tests"
[signals.ts-tests.detect]
threshold = 2
count."lang:ts" = { files = ["**/*.ts"], patterns = ["\ntest("] }
"##
    );
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    // core: 3 tests in 10 lines (300/kloc); ui: 1 test in 10 lines (100/kloc);
    // legacy: 1000/kloc of [Fact], but no .csproj makes lang:csharp false.
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write(
            "core/src/lib.rs",
            "#[test]\nfn a() {}\n#[test]\nfn b() {}\n#[test]\nfn c() {}\n\n\n\n// end\n",
        )
        .write("ui/tsconfig.json", "{}\n")
        .write(
            "ui/a.test.ts",
            "test('a', () => {});\nlatest();\nlatest();\n\n\n\n\n\n\n// end\n",
        )
        .write(
            "legacy/Tests.cs",
            "[Fact]\n[Fact]\n[Fact]\n[Fact]\n[Fact]\n",
        );
    let head = fx.commit("tests");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "test-ratio-high"),
        Some(vec!["core".to_string()]),
        "only the rust stack reaches 250/kloc; the csharp entry is skipped without its stack"
    );
    assert_eq!(
        roots(&out, "test-growth"),
        Some(vec!["core".to_string()]),
        "lines added in the window carry the same per-stack counts"
    );
    assert_eq!(
        roots(&out, "ts-tests"),
        None,
        "one TypeScript test is under the integer threshold of 2"
    );
}

#[test]
fn count_pattern_matches_literally() {
    let vocabulary = r#"
[signals.dotted]
kind = "health"
meaning = "a.b twice"
[signals.dotted.detect]
threshold = 2
count."*" = { files = ["notes/*.txt"], patterns = ["a.b"] }

[signals.line-start]
kind = "health"
meaning = "foo( at a line start once"
[signals.line-start.detect]
threshold = 1
count."*" = { files = ["notes/*.txt"], patterns = ["\nfoo("] }

[signals.line-start-twice]
kind = "health"
meaning = "foo( at a line start twice"
[signals.line-start-twice.detect]
threshold = 2
count."*" = { files = ["notes/*.txt"], patterns = ["\nfoo("] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("notes/n.txt", "axb axb a.b\nfoo(\r\nxfoo(\n foo(\n");
    let head = fx.commit("notes");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "dotted"),
        None,
        "`.` is a literal dot, so only one `a.b` counts"
    );
    assert_eq!(
        roots(&out, "line-start"),
        Some(vec!["notes".to_string()]),
        "a leading `\\n` matches the first line's start"
    );
    assert_eq!(
        roots(&out, "line-start-twice"),
        None,
        "`xfoo(` and ` foo(` are not at a line start"
    );
}

#[test]
fn diff_signal_from_base_range() {
    let vocabulary = r#"
[signals.rename-or-removal]
kind = "diff"
meaning = "a removed pub fn"
detect = { contains = ['^-[ \t]*pub fn'] }

[signals.docs-touched]
kind = "diff"
meaning = "docs"
detect = { files = ["**/*.md"] }

[signals.tests-touched]
kind = "diff"
meaning = "tests"
detect = { files = ["**/tests/**"] }

[signals.file-deleted]
kind = "diff"
meaning = "a deleted file"
detect = { contains = ['^deleted file mode '] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("src/lib.rs", "pub fn old() {}\npub fn keep() {}\n")
        .write("tests/t.rs", "#[test]\nfn t() {}\n")
        .write("tools/gone.txt", "bye\n");
    let base = fx.commit("first");
    fx.write("src/lib.rs", "pub fn keep() {}\n")
        .write("docs/readme.md", "# docs\n")
        .remove("tools/gone.txt");
    fx.commit("second");
    let run = fx.start(&base);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "rename-or-removal"),
        Some(vec!["src".to_string()])
    );
    assert_eq!(roots(&out, "docs-touched"), Some(vec!["docs".to_string()]));
    assert_eq!(
        roots(&out, "file-deleted"),
        Some(vec!["tools".to_string()]),
        "patch header lines are matched"
    );
    assert_eq!(
        roots(&out, "tests-touched"),
        None,
        "tests/t.rs changed only before the base"
    );
}

#[test]
fn survey_diff_stops_at_head() {
    let vocabulary = r#"
[signals.rename-or-removal]
kind = "diff"
meaning = "a removed pub fn"
detect = { contains = ['^-[ \t]*pub fn'] }

[signals.docs-touched]
kind = "diff"
meaning = "docs"
detect = { files = ["**/*.md"] }

[signals.tests-touched]
kind = "diff"
meaning = "tests"
detect = { files = ["**/tests/**"] }

[signals.tokio-touched]
kind = "diff"
meaning = "a changed manifest with tokio"
detect = { files = ["**/Cargo.toml"], manifest = ["dependencies.tokio"] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("src/lib.rs", "pub fn old() {}\npub fn keep() {}\n")
        .write("core/Cargo.toml", "[package]\nname = \"core\"\n");
    let base = fx.commit("first");
    fx.write("docs/readme.md", "# docs\n").write(
        "core/Cargo.toml",
        "[package]\nname = \"core\"\n\n[dependencies]\ntokio = \"1\"\n",
    );
    let head = fx.commit("bounded");
    fx.write("src/lib.rs", "pub fn keep() {}\n")
        .write("tests/t.rs", "#[test]\nfn t() {}\n")
        .write("core/Cargo.toml", "[package]\nname = \"core\"\n");
    fx.commit("after head");
    let run = fx.start_with(&base, &["--head", &head]);
    let out = fx.survey(&run);

    assert_eq!(roots(&out, "docs-touched"), Some(vec!["docs".to_string()]));
    assert_eq!(
        roots(&out, "tests-touched"),
        None,
        "tests/t.rs changed only after the head"
    );
    assert_eq!(
        roots(&out, "rename-or-removal"),
        None,
        "the pub fn was removed only after the head"
    );
    assert_eq!(
        roots(&out, "tokio-touched"),
        Some(vec!["core".to_string()]),
        "the manifest is read at the head, not in the working tree"
    );
}

#[test]
fn a_stored_range_never_reaches_git_as_an_option() {
    let vocabulary = r#"
[signals.docs-touched]
kind = "diff"
meaning = "docs"
detect = { files = ["**/*.md"] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    let outside = tempfile::tempdir().unwrap();
    let victim = outside.path().join("keep.txt");
    fs::write(&victim, "keep me\n").unwrap();
    fx.write("docs/readme.md", "# docs\n");
    let sha = fx.commit("first");
    let run = fx.start_with(&sha, &["--head", &sha]);

    // `base..head` then spells `--output=<outside>/x/../keep.txt`.
    fs::create_dir(outside.path().join("x")).unwrap();
    let dir = outside.path().to_str().unwrap().replace('\\', "/");
    let mut doc: toml::Table =
        toml::from_str(&fs::read_to_string(fx.store_path()).unwrap()).unwrap();
    let row = doc["runs"][0].as_table_mut().unwrap();
    row.insert("base".into(), format!("--output={dir}/x/").into());
    row.insert("head".into(), "/keep.txt".into());
    fs::write(fx.store_path(), toml::to_string(&doc).unwrap()).unwrap();

    let out = fx.survey(&run);
    assert_eq!(fs::read_to_string(&victim).unwrap(), "keep me\n");
    let reason = unknown_reason(&out, "docs-touched").expect("the range names no revision");
    assert!(reason.contains("git diff"), "{reason}");
}

#[cfg(unix)]
#[test]
fn a_file_replaced_by_a_symlink_keeps_the_diff_signals() {
    let vocabulary = r#"
[signals.file-deleted]
kind = "diff"
meaning = "a deleted file"
detect = { contains = ['^deleted file mode '] }

[signals.symlink-added]
kind = "diff"
meaning = "a new symlink"
detect = { contains = ['^new file mode 120000'] }

[signals.zebra-added]
kind = "diff"
meaning = "a line in the file after the symlink"
detect = { contains = ['^\+zebra'] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("a/link.txt", "a regular file\n")
        .write("z/after.txt", "horse\n");
    let base = fx.commit("first");
    fx.remove("a/link.txt").write("z/after.txt", "zebra\n");
    std::os::unix::fs::symlink("../z/after.txt", fx.root.join("a/link.txt")).unwrap();
    fx.commit("second");
    let out = fx.survey(&fx.start(&base));

    for name in ["file-deleted", "symlink-added"] {
        assert_eq!(unknown_reason(&out, name), None);
        assert_eq!(roots(&out, name), Some(vec!["a".to_string()]), "{name}");
    }
    assert_eq!(
        roots(&out, "zebra-added"),
        Some(vec!["z".to_string()]),
        "the file after the symlink keeps its own patch"
    );
}

#[test]
fn user_diff_config_does_not_change_the_signals() {
    let vocabulary = format!(
        "{STACKS}{}",
        r##"
[signals.docs-touched]
kind = "diff"
meaning = "docs"
detect = { files = ["**/*.md"] }

[signals.test-growth]
kind = "health"
meaning = "tests per kloc added in the window"
[signals.test-growth.detect]
window = 90
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }
"##
    );
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", "#[test]\nfn a() {}\n");
    let base = fx.commit("first");
    fx.write("docs/readme.md", "# docs\n");
    fx.commit("docs");
    // A gitlink in the index needs no submodule checkout.
    let gitlink = format!("160000,{base},vendor/dep");
    git(
        &fx.root,
        &["update-index", "--add", "--cacheinfo", &gitlink],
    );
    git(&fx.root, &["commit", "-q", "-m", "add submodule"]);
    git(&fx.root, &["config", "diff.noprefix", "true"]);
    git(&fx.root, &["config", "diff.submodule", "log"]);
    let out = fx.survey(&fx.start(&base));

    assert_eq!(unknown_reason(&out, "docs-touched"), None);
    assert_eq!(roots(&out, "docs-touched"), Some(vec!["docs".to_string()]));
    assert_eq!(roots(&out, "test-growth"), Some(vec!["core".to_string()]));
}

#[test]
fn survey_hotspots_are_limited_to_scope() {
    let vocabulary = r#"
[signals.churn-hotspot]
kind = "health"
meaning = "touched by two commits"
detect = { files = ["**/*.rs"], window = 90, threshold = 2 }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("a/hot.rs", "1\n").write("b/hot.rs", "1\n");
    fx.commit("one");
    fx.write("a/hot.rs", "2\n").write("b/hot.rs", "2\n");
    let head = fx.commit("two");
    let run = fx.start_with(&head, &["--set-json", r#"scope=["a/**"]"#]);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "churn-hotspot"),
        Some(vec!["a".to_string()]),
        "b/hot.rs is outside the scope"
    );
    let churn = out["signals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "churn-hotspot")
        .unwrap()
        .clone();
    assert_eq!(
        churn["evidence"],
        serde_json::json!(["a/hot.rs"]),
        "commits before the base still count toward a scope file"
    );
    let stored = stored(&fx.stored_signals(), "churn-hotspot").expect("the hotspot is stored");
    assert_eq!(
        stored["evidence"],
        toml::Value::Array(vec!["a/hot.rs".into()]),
        "the stored evidence keeps only scope files"
    );
}

#[test]
fn commits_per_file_filters_by_subject_and_threshold() {
    let vocabulary = r#"
[signals.churn-hotspot]
kind = "health"
meaning = "touched by two commits"
detect = { files = ["**/*.rs"], window = 90, threshold = 2 }

[signals.finding-hotspot]
kind = "health"
meaning = "touched by two fix commits"
detect = { files = ["**/*.rs"], window = 90, threshold = 2, contains = ['^(?i-u:fix)(\(|!|:)'] }
"#;
    let Some(fx) = Fixture::new(vocabulary) else {
        return;
    };
    fx.write("a/hot.rs", "1\n").write("b/cold.rs", "1\n");
    fx.commit("feat: start");
    fx.write("a/hot.rs", "2\n");
    fx.commit("fix: one");
    fx.write("a/hot.rs", "3\n").write("b/cold.rs", "2\n");
    let head = fx.commit("Fix(core): two");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "churn-hotspot"),
        Some(vec!["a".to_string(), "b".to_string()])
    );
    assert_eq!(
        roots(&out, "finding-hotspot"),
        Some(vec!["a".to_string()]),
        "b/cold.rs has one fix commit"
    );
    let churn = out["signals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "churn-hotspot")
        .unwrap()
        .clone();
    assert_eq!(
        churn["evidence"],
        serde_json::json!(["a/hot.rs", "b/cold.rs"]),
        "the evidence lists files by commit count, most first"
    );
}

#[test]
fn health_window_excludes_commits_before_it() {
    let vocabulary = format!(
        "{STACKS}{}",
        r##"
[signals.churn-hotspot]
kind = "health"
meaning = "touched by two commits"
detect = { files = ["**/*.rs"], window = 90, threshold = 2 }

[signals.churn-ever]
kind = "health"
meaning = "touched by two commits in a decade"
detect = { files = ["**/*.rs"], window = 3650, threshold = 2 }

[signals.test-growth]
kind = "health"
meaning = "tests per kloc added in the window"
[signals.test-growth.detect]
window = 90
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }

[signals.test-growth-ever]
kind = "health"
meaning = "tests per kloc added in a decade"
[signals.test-growth-ever.detect]
window = 3650
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }
"##
    );
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    // The old commit carries both tests and a first touch of hot.rs; the
    // recent one only touches hot.rs again, with no test.
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write(
            "core/src/lib.rs",
            "#[test]\nfn a() {}\n#[test]\nfn b() {}\n",
        )
        .write("core/hot.rs", "1\n");
    fx.commit_dated("old", &days_ago(200));
    fx.write("core/hot.rs", "2\n");
    let head = fx.commit("recent");
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "churn-hotspot"),
        None,
        "the commit older than the window does not count"
    );
    assert_eq!(roots(&out, "churn-ever"), Some(vec!["core".to_string()]));
    assert_eq!(
        roots(&out, "test-growth"),
        None,
        "the tests were added before the window"
    );
    assert_eq!(
        roots(&out, "test-growth-ever"),
        Some(vec!["core".to_string()])
    );
}

#[test]
fn health_window_above_cap_is_refused() {
    let at_cap = r#"
[signals.churn-century]
kind = "health"
meaning = "touched by two commits in a century"
detect = { files = ["**/*.rs"], window = 36500, threshold = 2 }
"#;
    let two_commits = |vocabulary: &str| {
        let fx = Fixture::new(vocabulary)?;
        fx.write("core/hot.rs", "1\n");
        fx.commit("one");
        fx.write("core/hot.rs", "2\n");
        let head = fx.commit("two");
        Some((fx, head))
    };
    let Some((over, head)) = two_commits(&at_cap.replace("36500", "36501")) else {
        return;
    };
    over.tomlctl()
        .args(["review", "run", "start", "--scope", SCOPE])
        .args(["--command", "review", "--family", "code"])
        .args(["--depth", "quick"])
        .arg(format!("--base={head}"))
        .arg("--builtin")
        .arg(&over.builtin)
        .assert()
        .failure()
        .stderr(predicates::str::contains("detect.window"))
        .stderr(predicates::str::contains("at most 36500 days"));

    let Some((fx, head)) = two_commits(at_cap) else {
        return;
    };
    let out = fx.survey(&fx.start(&head));
    assert_eq!(
        roots(&out, "churn-century"),
        Some(vec!["core".to_string()]),
        "the cap itself is accepted"
    );
}

#[test]
fn health_window_reaching_the_epoch_counts_all_history() {
    let vocabulary = format!(
        "{STACKS}{}",
        r##"
[signals.churn-epoch]
kind = "health"
meaning = "touched by two commits since the epoch"
detect = { files = ["**/*.rs"], window = 20800, threshold = 2 }

[signals.test-growth-epoch]
kind = "health"
meaning = "tests per kloc added since the epoch"
[signals.test-growth-epoch.detect]
window = 20800
threshold = { per_kloc = 250 }
count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }
"##
    );
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write(
            "core/src/lib.rs",
            "#[test]\nfn a() {}\n#[test]\nfn b() {}\n",
        )
        .write("core/hot.rs", "1\n");
    fx.commit_dated("old", &days_ago(3_000));
    fx.write("core/hot.rs", "2\n");
    fx.commit_dated("recent", &days_ago(2));
    let head = git(&fx.root, &["rev-parse", "HEAD"]);
    let run = fx.start(&head);
    let out = fx.survey(&run);

    assert_eq!(
        roots(&out, "churn-epoch"),
        Some(vec!["core".to_string()]),
        "a window older than the epoch counts every commit"
    );
    assert_eq!(
        roots(&out, "test-growth-epoch"),
        Some(vec!["core".to_string()])
    );
}

#[test]
fn survey_refuses_a_finished_run() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write("Cargo.toml", "[package]\nname = \"x\"\n");
    let head = fx.commit("crate");
    let run = fx.start(&head);
    let path = fx.store_path();
    let mut doc: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    doc["runs"][0]
        .as_table_mut()
        .unwrap()
        .insert("finished".into(), "2026-10-12T11:00:00Z".into());
    fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();
    let before = fs::read(&path).unwrap();

    fx.tomlctl()
        .args(["review", "survey", "--scope", SCOPE, "--run", &run])
        .assert()
        .failure()
        .stderr(predicates::str::contains(format!("run {run} is finished")));
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "a refused survey writes nothing"
    );
}

#[test]
fn failed_detector_records_unknown() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write("Cargo.toml", "[package]\nname = \"x\"\n")
        .write("web/package.json", "{ \"dependencies\": { \"react\": ")
        .write("tools/package.json", r#"{"dependencies": {}}"#);
    let head = fx.commit("broken manifest");
    let run = fx.start(&head);
    // The unparseable manifest fails one detector; the survey must still
    // evaluate every other detector.
    let out = fx.survey(&run);

    assert_eq!(roots(&out, "lang:rust"), Some(vec![".".to_string()]));
    let react = unknown_reason(&out, "framework:react").expect("react is unknown, not false");
    assert!(react.contains("web/package.json"), "{react}");
    assert!(react.contains("JSON"), "{react}");

    let signals = fx.stored_signals();
    let stored_react = stored(&signals, "framework:react").expect("an unknown signal is stored");
    assert_eq!(stored_react["source"].as_str(), Some("unknown"));
    assert!(stored_react.get("roots").is_none());
    assert!(
        stored(&signals, "lang:ts").is_none(),
        "a false signal is not stored"
    );
}

#[test]
fn survey_rerun_is_idempotent_and_keeps_judged_signals() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write("Cargo.toml", "[package]\nname = \"x\"\n");
    let head = fx.commit("crate");
    let run = fx.start(&head);
    fx.tomlctl()
        .args([
            "review",
            "run",
            "update",
            &run,
            "--scope",
            SCOPE,
            "--set-json",
        ])
        .arg(r#"signals=[{"name": "trust-boundary", "evidence": ["src/io.rs"]}]"#)
        .assert()
        .success();

    let first_out = fx.survey(&run);
    let first = fx.stored_signals();
    let second_out = fx.survey(&run);
    let second = fx.stored_signals();
    assert_eq!(first, second, "a second survey writes the same signals");
    assert_eq!(first_out["signals"], second_out["signals"]);
    assert_eq!(
        first
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["name"].as_str() == Some("lang:rust"))
            .count(),
        1
    );
    let judged = stored(&second, "trust-boundary").expect("the judged candidate survives");
    assert_eq!(judged["source"].as_str(), Some("judged"));

    fx.tomlctl()
        .args([
            "review",
            "run",
            "update",
            &run,
            "--scope",
            SCOPE,
            "--set-json",
        ])
        .arg(r#"signals=[{"name": "lang:rust", "accepted": true}]"#)
        .assert()
        .failure();
}

#[test]
fn survey_refuses_an_unknown_run() {
    let Some(fx) = Fixture::new(STACKS) else {
        return;
    };
    fx.write("Cargo.toml", "[package]\nname = \"x\"\n");
    let head = fx.commit("crate");
    fx.start(&head);
    fx.tomlctl()
        .args(["review", "survey", "--scope", SCOPE, "--run", "U9"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("no run U9"));
}

const UI_CHANGE: &str = r#"
[signals.ui-change]
kind = "diff"
meaning = "a UI change"
detect = { files = ["**/*.vue"], ui_capture_paths = true }

[signals.vue-only]
kind = "diff"
meaning = "a Vue change"
detect = { files = ["**/*.vue"] }

[signals.ui-only]
kind = "diff"
meaning = "m"
detect = { ui_capture_paths = true }
"#;

/// Commits `setup`, then a change to a Vue file, a file under `tui/src/` and a
/// server file, and surveys that change.
fn survey_ui_change(setup: impl FnOnce(&Fixture)) -> Option<JsonValue> {
    let fx = Fixture::new(UI_CHANGE)?;
    fx.write("README.md", "x\n");
    setup(&fx);
    let base = fx.commit("first");
    fx.write("web/App.vue", "<template/>\n")
        .write("tui/src/app.rs", "fn draw() {}\n")
        .write("tui/src/deep/view.rs", "fn view() {}\n")
        .write("server/src/main.rs", "fn main() {}\n");
    fx.commit("second");
    let run = fx.start(&base);
    Some(fx.survey(&run))
}

#[test]
fn ui_capture_paths_select_declared_files_beside_the_globs() {
    let Some(out) = survey_ui_change(|fx| {
        fx.write(".claude/ui-capture.toml", "paths = [\"./tui/src/*.rs\"]\n");
    }) else {
        return;
    };
    assert_eq!(
        roots(&out, "ui-change"),
        Some(vec!["tui/src".to_string(), "web".to_string()]),
        "a `*` stops at `/`, and server/ is outside every path"
    );
    assert_eq!(
        roots(&out, "vue-only"),
        Some(vec!["web".to_string()]),
        "a detector without the option ignores the config"
    );
    assert_eq!(
        roots(&out, "ui-only"),
        Some(vec!["tui/src".to_string()]),
        "a detector without files selects only the declared paths"
    );
}

#[test]
fn ui_capture_paths_without_a_config_select_nothing_extra() {
    let Some(out) = survey_ui_change(|_| {}) else {
        return;
    };
    assert_eq!(roots(&out, "ui-change"), Some(vec!["web".to_string()]));
    assert_ne!(
        roots(&out, "ui-only").map(|r| !r.is_empty()),
        Some(true),
        "ui-only selects no root"
    );
}

#[test]
fn ui_capture_paths_without_paths_select_nothing_extra() {
    let Some(out) = survey_ui_change(|fx| {
        fx.write(".claude/ui-capture.toml", "command = \"capture\"\n");
    }) else {
        return;
    };
    assert_eq!(roots(&out, "ui-change"), Some(vec!["web".to_string()]));
}

#[test]
fn ui_capture_paths_from_a_malformed_config_are_unknown() {
    let Some(out) = survey_ui_change(|fx| {
        fx.write(".claude/ui-capture.toml", "paths = \"tui/**\"\n");
    }) else {
        return;
    };
    let reason = unknown_reason(&out, "ui-change").expect("ui-change is unknown, not false");
    assert!(reason.contains(".claude/ui-capture.toml"), "{reason}");
    assert_eq!(roots(&out, "vue-only"), Some(vec!["web".to_string()]));
}

#[test]
fn ui_capture_paths_must_be_a_boolean_on_a_diff_signal() {
    for detect in [
        "[signals.ui-change]\nkind = \"diff\"\nmeaning = \"m\"\ndetect = { ui_capture_paths = \"yes\" }\n",
        "[signals.ui-stack]\nkind = \"stack\"\nmeaning = \"m\"\ndetect = { files = [\"**/*.qml\"], ui_capture_paths = true }\n",
    ] {
        let Some(fx) = Fixture::new(detect) else {
            return;
        };
        fx.write("README.md", "x\n");
        let head = fx.commit("first");
        fx.tomlctl()
            .args([
                "review",
                "run",
                "start",
                "--scope",
                SCOPE,
                "--command",
                "review",
                "--family",
                "code",
                "--depth",
                "quick",
            ])
            .arg(format!("--base={head}"))
            .arg("--builtin")
            .arg(&fx.builtin)
            .assert()
            .failure()
            .stderr(predicates::str::contains("ui_capture_paths"));
    }
}

/// Two health signals no fixture reaches by declaration count, one of them
/// also measuring test lines, both windowed when `window` names one.
fn test_lines_vocabulary(window: &str) -> String {
    let count = r##"count."lang:rust" = { files = ["**/*.rs"], patterns = ["#[test]"] }"##;
    format!(
        r#"{STACKS}
[signals.tests-touched]
kind = "diff"
meaning = "tests"
detect = {{ files = ["**/tests/**"] }}

[signals.long-tests]
kind = "health"
meaning = "test lines reach production lines"
[signals.long-tests.detect]
{window}
threshold = {{ per_kloc = 900 }}
test_lines = {{ per_kloc_source = 1000 }}
{count}

[signals.many-tests]
kind = "health"
meaning = "test declarations alone"
[signals.many-tests.detect]
{window}
threshold = {{ per_kloc = 900 }}
{count}
"#
    )
}

/// `code` production lines, then one test of `test` lines in an inline
/// `#[cfg(test)]` module whose string holds a closing brace.
fn rust_source(code: usize, test: usize) -> String {
    let body = "        work(\"}\");\n".repeat(test - 6);
    format!(
        "{}#[cfg(test)]\nmod tests {{\n    #[test]\n    fn t() {{\n{body}    }}\n}}\n",
        "// code\n".repeat(code)
    )
}

fn evidence(out: &JsonValue, name: &str) -> JsonValue {
    out["signals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .expect("the signal is true")["evidence"]
        .clone()
}

#[test]
fn test_lines_raise_a_signal_when_they_reach_the_production_lines() {
    let Some(fx) = Fixture::new(&test_lines_vocabulary("")) else {
        return;
    };
    // 40 production lines against 20 inline and 19 file test lines.
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(40, 20))
        .write("core/tests/t.rs", &"// test\n".repeat(19));
    let base = fx.commit("below");
    let out = fx.survey(&fx.start(&base));
    assert_eq!(
        roots(&out, "long-tests"),
        None,
        "39 test lines are under 40"
    );
    assert_eq!(unknown_reason(&out, "long-tests"), None);

    fx.write("core/tests/t.rs", &"// test\n".repeat(20));
    let head = fx.commit("level");
    let run = fx.start(&head);
    let out = fx.survey(&run);
    assert_eq!(roots(&out, "long-tests"), Some(vec!["core".to_string()]));
    assert_eq!(
        evidence(&out, "long-tests"),
        serde_json::json!(["lang:rust: 40 test lines, 40 production lines at HEAD"])
    );
    assert_eq!(
        roots(&out, "many-tests"),
        None,
        "one declaration is far under the count threshold"
    );
}

#[test]
fn test_lines_in_a_window_compare_net_growth() {
    let Some(fx) = Fixture::new(&test_lines_vocabulary("window = 90")) else {
        return;
    };
    // Far more tests than code, all older than the window.
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(10, 100));
    fx.commit_dated("old", &days_ago(200));

    fx.write("core/src/lib.rs", &rust_source(30, 119));
    let below = fx.commit("19 test lines for 20 of code");
    let out = fx.survey(&fx.start(&below));
    assert_eq!(roots(&out, "long-tests"), None);
    assert_eq!(unknown_reason(&out, "long-tests"), None);

    fx.write("core/src/lib.rs", &rust_source(30, 120));
    let level = fx.commit("20 test lines for 20 of code");
    let out = fx.survey(&fx.start(&level));
    assert_eq!(roots(&out, "long-tests"), Some(vec!["core".to_string()]));
    assert_eq!(
        evidence(&out, "long-tests"),
        serde_json::json!(["lang:rust: +20 net test lines, +20 net production lines in 90 days"])
    );
    assert_eq!(roots(&out, "many-tests"), None);

    fx.write("core/src/lib.rs", &rust_source(10, 150));
    let flat = fx.commit("tests grow, code does not");
    let out = fx.survey(&fx.start(&flat));
    assert_eq!(
        roots(&out, "long-tests"),
        None,
        "zero production growth raises nothing"
    );
}

#[test]
fn a_test_lines_signal_is_raised_by_its_count_alone() {
    let vocabulary = test_lines_vocabulary("").replace("per_kloc = 900", "per_kloc = 1");
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(40, 7));
    let head = fx.commit("one short test");
    let out = fx.survey(&fx.start(&head));
    assert_eq!(
        roots(&out, "long-tests"),
        Some(vec!["core".to_string()]),
        "7 test lines are far under 40, but the declaration count is reached"
    );
    assert_eq!(
        evidence(&out, "long-tests"),
        serde_json::json!(["lang:rust: 7 test lines, 40 production lines at HEAD"])
    );
}

#[test]
fn test_lines_of_every_file_root_at_the_directories_whose_tests_grew() {
    let vocabulary =
        test_lines_vocabulary("window = 90").replace(r#"count."lang:rust""#, r#"count."*""#);
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    fx.write("core/src/lib.rs", &"// code\n".repeat(10))
        .write("core/tests/t.rs", &"// test\n".repeat(50));
    fx.commit_dated("old", &days_ago(200));
    fx.write("core/src/lib.rs", &"// code\n".repeat(20))
        .write("core/tests/t.rs", &"// test\n".repeat(40))
        .write("app/tests/u.rs", &"// test\n".repeat(40));
    let head = fx.commit("net 30 test lines for 10 of code");
    let out = fx.survey(&fx.start(&head));
    assert_eq!(
        roots(&out, "long-tests"),
        Some(vec!["app/tests".to_string()]),
        "core/tests shrank"
    );
}

#[test]
fn test_lines_in_a_window_start_from_the_first_parent_line() {
    let Some(fx) = Fixture::new(&test_lines_vocabulary("window = 90")) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(10, 10));
    fx.commit_dated("fork point", &days_ago(120));
    let mainline = git(&fx.root, &["symbolic-ref", "--short", "HEAD"]);

    git(&fx.root, &["checkout", "-q", "-b", "side"]);
    fx.write("notes.txt", "side\n");
    fx.commit_dated("side work", &days_ago(95));

    git(&fx.root, &["checkout", "-q", &mainline]);
    fx.write("core/src/lib.rs", &rust_source(30, 100));
    fx.commit_dated("mainline growth", &days_ago(100));
    git(&fx.root, &["merge", "-q", "--no-ff", "--no-edit", "side"]);

    let head = git(&fx.root, &["rev-parse", "HEAD"]);
    let out = fx.survey(&fx.start(&head));
    assert_eq!(
        roots(&out, "long-tests"),
        None,
        "the merged side commit is newer than the growth but lacks it"
    );
    assert_eq!(unknown_reason(&out, "long-tests"), None);
}

#[test]
fn test_lines_in_a_window_older_than_the_repository_count_every_line() {
    let Some(fx) = Fixture::new(&test_lines_vocabulary("window = 90")) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(10, 10));
    let head = fx.commit("first");
    let out = fx.survey(&fx.start(&head));
    assert_eq!(
        evidence(&out, "long-tests"),
        serde_json::json!(["lang:rust: +10 net test lines, +10 net production lines in 90 days"])
    );
}

#[test]
fn test_lines_without_a_tests_touched_signal_are_unknown() {
    let vocabulary = test_lines_vocabulary("").replace("signals.tests-touched", "signals.other");
    let Some(fx) = Fixture::new(&vocabulary) else {
        return;
    };
    fx.write("core/Cargo.toml", "[package]\nname = \"core\"\n")
        .write("core/src/lib.rs", &rust_source(10, 100));
    let head = fx.commit("crate");
    let out = fx.survey(&fx.start(&head));
    let reason = unknown_reason(&out, "long-tests").expect("no globs name the test files");
    assert!(reason.contains("tests-touched"), "{reason}");
    assert_eq!(unknown_reason(&out, "many-tests"), None);
}

#[test]
fn test_lines_must_be_one_positive_threshold_on_a_count_health_signal() {
    let good = "test_lines = { per_kloc_source = 1000 }";
    for vocabulary in [
        test_lines_vocabulary("").replace(good, "test_lines = 1000"),
        test_lines_vocabulary("").replace(good, "test_lines = { per_kloc_source = 0 }"),
        test_lines_vocabulary("").replace(good, "test_lines = { per_kloc = 1000 }"),
        format!(
            "[signals.x]\nkind = \"stack\"\nmeaning = \"m\"\ndetect = {{ files = [\"**/*.rs\"], {good} }}\n"
        ),
        format!(
            "[signals.x]\nkind = \"health\"\nmeaning = \"m\"\ndetect = {{ files = [\"**/*.rs\"], window = 9, threshold = 2, {good} }}\n"
        ),
    ] {
        let Some(fx) = Fixture::new(&vocabulary) else {
            return;
        };
        fx.write("README.md", "x\n");
        let head = fx.commit("first");
        fx.tomlctl()
            .args(["review", "run", "start", "--scope", SCOPE])
            .args(["--command", "review", "--family", "code"])
            .args(["--depth", "quick"])
            .arg(format!("--base={head}"))
            .arg("--builtin")
            .arg(&fx.builtin)
            .assert()
            .failure()
            .stderr(predicates::str::contains("detect.test_lines"));
    }
}
