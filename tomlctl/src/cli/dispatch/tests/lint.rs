//! Carrier/skill markdown lint tests for the dispatch layer.

use crate::cli::dispatch::*;
use std::fs;
use std::path::{Path, PathBuf};

/// The harness markdown `command_lint` parses, rooted at a `claude/` dir so
/// the set is testable against a temp tree rather than only the live repo.
///
/// Every skill body plus one level of `references/*.md`: an unscanned skill
/// is an ungated skill, so the skills glob carries no name prefix. The lens
/// catalogue's `lenses/`, `facets/`, `methods/` and `checks/` entries are
/// scanned too: agents read them as instructions.
/// `templates/`, `scripts/` and anything nested deeper stay out — template
/// argv is placeholder text that is not meant to parse. std `read_dir`; no
/// glob crate is in the dependency tree.
fn command_lint_scan_set(claude_dir: &Path) -> Vec<PathBuf> {
    let md = |p: &Path| p.extension().and_then(|e| e.to_str()) == Some("md");
    let mut files: Vec<PathBuf> = Vec::new();

    if let Ok(entries) = fs::read_dir(claude_dir.join("skills")) {
        for entry in entries.flatten() {
            let skill_dir = entry.path();
            if !skill_dir.is_dir() {
                continue;
            }
            let body = skill_dir.join("SKILL.md");
            if body.is_file() {
                files.push(body);
            }
            if let Ok(refs) = fs::read_dir(skill_dir.join("references")) {
                for r in refs.flatten() {
                    let p = r.path();
                    if p.is_file() && md(&p) {
                        files.push(p);
                    }
                }
            }
        }
    }

    let catalogue = claude_dir.join("skills").join("review-lenses");
    let flat_dirs = ["lenses", "facets", "methods", "checks"]
        .map(|d| catalogue.join(d))
        .into_iter()
        .chain(["commands", "agents"].map(|d| claude_dir.join(d)));
    for dir in flat_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && md(&p) {
                    files.push(p);
                }
            }
        }
    }

    files.sort();
    files
}

/// Stand-in substituted for a documented `<placeholder>` before the argv
/// reaches clap. `1` parses as an integer, a float, a string and a path, so a
/// placeholder occupying a typed flag's value slot cannot abort the parse
/// before the flags written after it.
const PLACEHOLDER_STAND_IN: &str = "1";

/// A shell token's role in a documented invocation.
enum TokenRole {
    /// Plumbing the shell consumes before exec: argv ends at this token.
    ShellOp,
    /// A `<name>` placeholder, rendered with the stand-in substituted.
    Placeholder(String),
    Argv,
}

/// Peel the optionality brackets and repetition ellipsis a usage synopsis
/// wraps a flag in (`[--branch <branch>]`, `[--scope <glob>]...`) so the flag
/// inside is still parsed — a misspelt `[--brnch]` must stay a lint failure.
/// A JSON array passed as a flag value loses its outer brackets here too,
/// which is inert: clap only checks that the value is present.
fn strip_synopsis_notation(token: &str) -> &str {
    let token = token.strip_prefix('[').unwrap_or(token);
    let token = token.strip_suffix("...").unwrap_or(token);
    token.strip_suffix(']').unwrap_or(token)
}

/// `<` opens either a redirection or a documentation placeholder, and only
/// the closing bracket separates them: `<slug>` and `<slug>/context.toml` are
/// argv, while a bare `<`, `<>` and `<file` are redirections.
fn classify_token(token: &str) -> TokenRole {
    if token.starts_with("<<")
        || token.starts_with("2>")
        || token.starts_with("1>")
        || token.starts_with('>')
        || token == "<"
    {
        return TokenRole::ShellOp;
    }
    let Some(rest) = token.strip_prefix('<') else {
        return TokenRole::Argv;
    };
    match rest.find('>') {
        Some(0) | None => TokenRole::ShellOp,
        Some(close) => {
            TokenRole::Placeholder(format!("{PLACEHOLDER_STAND_IN}{}", &rest[close + 1..]))
        }
    }
}

/// A placeholder the shell split at a space (`<ids, comma-separated>`), read
/// from its opening token: the count of further tokens it spans and its
/// rendering with the stand-in substituted. `<file 2>err` and `<file >out`
/// stay redirections, since their closing `>` opens a redirection of its own.
fn spaced_placeholder(tokens: &[String]) -> Option<(usize, String)> {
    let first = tokens.first()?;
    let rest = first.strip_prefix('[').unwrap_or(first).strip_prefix('<')?;
    if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) || rest.contains(['<', '>']) {
        return None;
    }
    for (n, token) in tokens[1..].iter().enumerate() {
        let token = strip_synopsis_notation(token);
        if token.contains('<') || token.starts_with('-') {
            return None;
        }
        if let Some(close) = token.find('>') {
            let head = &token[..close];
            if head.is_empty() || head.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            return Some((
                n + 1,
                format!("{PLACEHOLDER_STAND_IN}{}", &token[close + 1..]),
            ));
        }
    }
    None
}

/// Lint outcome over one file set.
#[derive(Default)]
struct CommandLintReport {
    /// (file, logical line, first line of the clap error rendering).
    failures: Vec<(String, String, String)>,
    /// Lines skipped because the quote tokeniser choked — surfaced so an
    /// unparseable snippet doesn't silently vanish.
    unbalanced: Vec<(String, String)>,
}

/// Workflow scripts whose prompt strings embed `tomlctl …` invocations.
fn command_lint_workflow_scripts(claude_dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(claude_dir.join("workflows"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("js"))
        .collect();
    files.sort();
    files
}

/// Runs the `node:test` suites over the saved Workflow scripts' logic and over
/// the pi host that runs the same scripts. A machine without `node` on PATH
/// fails here rather than skipping, so the scripts' scheduling and routing are
/// never left unchecked.
#[test]
fn workflow_scripts_logic_passes_under_node() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root");
    let suites = ["claude/workflows/tests/", "pi/tests/"];
    let command = format!("node --test {}", suites.join(" "));
    let needs = "it needs a node on PATH that runs .ts files directly, which pi/tests/ imports";
    if !repo_root.join("claude").exists() {
        eprintln!("workflow_scripts_logic: claude/ dir not found, skipping");
        return;
    }
    let output = std::process::Command::new("node")
        .arg("--test")
        .args(suites)
        .current_dir(repo_root)
        .output()
        .unwrap_or_else(|e| panic!("`{command}` could not start ({e}); {needs}"));
    assert!(
        output.status.success(),
        "`{command}` exited {}; {needs}:\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

/// First stand-in for a JS `${…}` interpolation. Integers parse as any value;
/// each interpolation gets its own number so a clap rejection names which one
/// it could not place.
const JS_STAND_IN_BASE: usize = 9000;

/// Every backtick span in a JS source that opens with `tomlctl `, escaped
/// (`` \` ``, nested in an outer template) or not, with each `${…}` replaced
/// by a numbered stand-in. Returns (command line, stand-ins it carries); a
/// span that reaches a newline before its closing backtick is not a command.
fn js_tomlctl_spans(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(found) = text[from..].find("`tomlctl ") {
        let start = from + found + 1;
        from = start;
        let mut span = String::new();
        let mut stand_ins: Vec<String> = Vec::new();
        let mut chars = text[start..].chars().peekable();
        let mut closed = false;
        while let Some(c) = chars.next() {
            match c {
                '`' => {
                    closed = true;
                    break;
                }
                '\\' if chars.peek() == Some(&'`') => {
                    closed = true;
                    break;
                }
                '\n' => break,
                '$' if chars.peek() == Some(&'{') => {
                    chars.next();
                    let mut depth = 1usize;
                    for c in chars.by_ref() {
                        match c {
                            '{' => depth += 1,
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    let stand_in = (JS_STAND_IN_BASE + stand_ins.len()).to_string();
                    span.push_str(&stand_in);
                    stand_ins.push(stand_in);
                }
                _ => span.push(c),
            }
        }
        if closed {
            out.push((span, stand_ins));
        }
    }
    out
}

/// Feed one logical shell line to the real parser when it invokes `tomlctl`.
///
/// A token in `opaque` stands for a value unknown until run time, which may
/// expand to a whole flag group (`${storeFlag}`); when clap cannot place it,
/// it is dropped and the line reparsed, so the flags around it are still
/// checked.
fn lint_logical(rel: &str, logical: &str, opaque: &[String], report: &mut CommandLintReport) {
    use clap::Parser as _;
    use clap::error::{ContextKind, ContextValue, ErrorKind};

    let trimmed = logical.trim_start();
    // A pipe into tomlctl (`… | tomlctl items add …`) — take the substring
    // from that `tomlctl` so the heredoc/cat prefix and its body don't
    // masquerade as argv.
    let candidate = if let Some(idx) = trimmed.find("| tomlctl ") {
        &trimmed[idx + 2..]
    } else {
        trimmed
    };
    if !candidate.starts_with("tomlctl") {
        return;
    }
    let raw_tokens = match shell_words::split(candidate) {
        Ok(t) => t,
        Err(_) => {
            report
                .unbalanced
                .push((rel.to_string(), candidate.to_string()));
            return;
        }
    };
    // Everything from the first redirection or heredoc opener onward is
    // shell syntax consumed before exec, so it must not reach clap. A bare
    // `-` (the stdin sentinel for `--ndjson -` / `--ops -`) is a real argv
    // token and is preserved.
    let mut tokens: Vec<String> = Vec::new();
    let mut idx = 0;
    while idx < raw_tokens.len() {
        let raw = &raw_tokens[idx];
        idx += 1;
        if let Some((skip, stand_in)) = spaced_placeholder(&raw_tokens[idx - 1..]) {
            idx += skip;
            tokens.push(stand_in);
            continue;
        }
        let token = strip_synopsis_notation(raw);
        // A token that was pure notation (`...`) is not argv; an argument
        // written as an empty string is.
        if token.is_empty() && !raw.is_empty() {
            continue;
        }
        match classify_token(token) {
            TokenRole::ShellOp => break,
            TokenRole::Placeholder(stand_in) => tokens.push(stand_in),
            TokenRole::Argv => tokens.push(token.to_string()),
        }
    }
    if tokens.is_empty() {
        return;
    }
    // shell_words yields "tomlctl" as the first token, which is exactly the
    // program name clap's `try_parse_from` expects.
    while let Err(e) = Cli::try_parse_from(&tokens) {
        match e.kind() {
            ErrorKind::UnknownArgument | ErrorKind::InvalidSubcommand => {
                let rejected = [ContextKind::InvalidArg, ContextKind::InvalidSubcommand]
                    .into_iter()
                    .find_map(|k| match e.get(k) {
                        Some(ContextValue::String(s)) => Some(s.clone()),
                        _ => None,
                    });
                if let Some(rejected) = rejected
                    && opaque.contains(&rejected)
                    && let Some(pos) = tokens.iter().position(|t| *t == rejected)
                {
                    tokens.remove(pos);
                    continue;
                }
                report.failures.push((
                    rel.to_string(),
                    candidate.to_string(),
                    e.to_string().lines().next().unwrap_or("").to_string(),
                ));
                return;
            }
            // Missing-required / value-validation / help / version are all
            // acceptable: placeholders mean required values are legitimately
            // absent or type-mismatched in docs.
            _ => return,
        }
    }
}

/// One logical shell line of a bash fence, numbered by the physical line it
/// starts on.
struct FenceLine {
    line: usize,
    text: String,
}

struct BashFence {
    /// The info-string after the `bash` tag, e.g. ` ignore-command-lint`.
    info: String,
    lines: Vec<FenceLine>,
}

/// Every ```bash fence in a document. A fence opens at a trimmed line
/// starting with "```bash" and closes only at a bare "```" line (trailing
/// whitespace allowed), so a malformed close carrying prose keeps the block
/// open rather than hiding it; a line ending in `\` is stitched onto the
/// next, and a continuation still pending at the close is dropped.
fn bash_fences(text: &str) -> Vec<BashFence> {
    let mut fences = Vec::new();
    let mut open: Option<BashFence> = None;
    let mut cont: Option<(usize, String)> = None;

    for (idx, line) in text.lines().enumerate() {
        let number = idx + 1;
        let trimmed = line.trim_start();
        let Some(fence) = open.as_mut() else {
            if let Some(info) = trimmed.strip_prefix("```bash") {
                open = Some(BashFence {
                    info: info.to_string(),
                    lines: Vec::new(),
                });
                cont = None;
            }
            continue;
        };
        if trimmed.trim_end() == "```" {
            fences.extend(open.take());
            cont = None;
            continue;
        }
        if let Some(stripped) = line.strip_suffix('\\') {
            let (_, buf) = cont.get_or_insert_with(|| (number, String::new()));
            buf.push_str(stripped);
            buf.push(' ');
            continue;
        }
        let (start, text) = match cont.take() {
            Some((start, mut buf)) => {
                buf.push_str(line);
                (start, buf)
            }
            None => (number, line.to_string()),
        };
        fence.lines.push(FenceLine { line: start, text });
    }

    fences.extend(open);
    fences
}

/// Repo-relative, forward-slashed display path for a lint report.
fn lint_rel_path(file: &Path, repo_root: &Path) -> String {
    file.strip_prefix(repo_root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Walk each file's ```bash fences and lint every `tomlctl …` line in them.
fn command_lint_report(files: &[PathBuf], repo_root: &Path) -> CommandLintReport {
    crate::test_support::on_cli_stack(|| command_lint_report_inner(files, repo_root))
}

fn command_lint_report_inner(files: &[PathBuf], repo_root: &Path) -> CommandLintReport {
    let mut report = CommandLintReport::default();

    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rel = lint_rel_path(file, repo_root);
        if file.extension().and_then(|e| e.to_str()) == Some("js") {
            for (line, stand_ins) in js_tomlctl_spans(&text) {
                lint_logical(&rel, &line, &stand_ins, &mut report);
            }
            continue;
        }
        for fence in bash_fences(&text) {
            if fence.info.contains("ignore-command-lint") {
                continue;
            }
            for logical in &fence.lines {
                lint_logical(&rel, &logical.text, &[], &mut report);
            }
        }
    }

    report
}

/// Carrier↔CLI flag-drift guard. Every `tomlctl …` invocation written
/// in the project's command/skill markdown, or in a backtick span of a
/// `claude/workflows/*.js` prompt string, is fed to the REAL clap `Cli`
/// parser; an `UnknownArgument` / `InvalidSubcommand` error is a lint
/// failure. This catches `--flow` vs `--flow-override`-shaped drift that no
/// review lens sees, because lenses read prose and don't execute the parser.
///
/// What is NOT a failure: missing-required-argument / value-validation
/// errors. Doc snippets use placeholders (`<ledger>`, `<slug>`) for required
/// positionals, so a parse that fails only because a required value is
/// absent or bogus is expected and ignored.
///
/// Opt-out: a ```bash fence whose info-string carries the token
/// `ignore-command-lint` skips the whole block (for deliberately partial /
/// illustrative snippets). Same repo-root resolution + graceful-skip pattern
/// as `blocks_verify_reproduces_shell_hashes`.
#[test]
fn command_lint() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let claude_dir = repo_root.join("claude");
    if !claude_dir.exists() {
        eprintln!("command_lint: claude/ dir not found, skipping");
        return;
    }

    let mut files = command_lint_scan_set(&claude_dir);
    files.extend(command_lint_workflow_scripts(&claude_dir));
    let report = command_lint_report(&files, &repo_root);

    if !report.unbalanced.is_empty() {
        eprintln!(
            "command_lint: {} line(s) skipped (unbalanced quotes in snippet):",
            report.unbalanced.len()
        );
        for (f, l) in &report.unbalanced {
            eprintln!("  {f}: {l}");
        }
    }

    if !report.failures.is_empty() {
        let mut msg = String::new();
        msg.push_str(&format!(
            "command_lint: {} carrier↔CLI flag/subcommand drift(s) found.\n",
            report.failures.len()
        ));
        msg.push_str(
            "Each line below is a `tomlctl …` invocation in the project \
             markdown that the real clap parser rejected as an unknown \
             argument or subcommand:\n",
        );
        for (f, l, e) in &report.failures {
            msg.push_str(&format!("  {f}\n    line:  {l}\n    error: {e}\n"));
        }
        panic!("{msg}");
    }
}

/// The scan set must reach a skill whose name carries no `flow-contract-`
/// prefix, and must reach one level into `references/` without descending
/// into `templates/`, and must reach each lens catalogue entry directory.
/// Asserted over a temp tree so the live repo's contents cannot make it pass
/// by accident.
#[test]
fn command_lint_scan_set_includes_skill_and_reference_files() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path();
    let skill = claude_dir.join("skills").join("x");
    fs::create_dir_all(skill.join("references")).unwrap();
    fs::create_dir_all(skill.join("templates")).unwrap();
    fs::create_dir_all(claude_dir.join("commands")).unwrap();
    fs::create_dir_all(claude_dir.join("agents")).unwrap();
    let catalogue = claude_dir.join("skills").join("review-lenses");
    let catalogue_entries: Vec<PathBuf> = ["lenses", "facets", "methods", "checks"]
        .iter()
        .map(|d| {
            fs::create_dir_all(catalogue.join(d)).unwrap();
            catalogue.join(d).join("e.md")
        })
        .collect();

    let body = skill.join("SKILL.md");
    let reference = skill.join("references").join("y.md");
    let template = skill.join("templates").join("z.md");
    let command = claude_dir.join("commands").join("c.md");
    let agent = claude_dir.join("agents").join("a.md");
    let not_markdown = skill.join("references").join("y.txt");
    for p in [
        &body,
        &reference,
        &template,
        &command,
        &agent,
        &not_markdown,
    ]
    .into_iter()
    .chain(&catalogue_entries)
    {
        fs::write(p, "# fixture\n").unwrap();
    }

    let set = command_lint_scan_set(claude_dir);
    for p in [&body, &reference, &command, &agent]
        .into_iter()
        .chain(&catalogue_entries)
    {
        assert!(
            set.contains(p),
            "scan set must include {}: {set:?}",
            p.display()
        );
    }
    for p in [&template, &not_markdown] {
        assert!(
            !set.contains(p),
            "scan set must exclude {}: {set:?}",
            p.display()
        );
    }
    let mut sorted = set.clone();
    sorted.sort();
    assert_eq!(set, sorted, "scan set must be returned sorted");
}

/// `--no-create` appears on a WRITE subcommand (`set`) and is
/// ABSENT from a READ-only subcommand (`get`). Driven through the real clap
/// parser — a write arm accepts `--no-create`; a read arm rejects it with
/// `UnknownArgument`. `Cli` is not `Debug`, so we inspect the `Result`
/// without `expect`/`unwrap` (which would require `Debug` on the Ok arm).
#[test]
fn no_create_flag_on_write_subcommands_only() {
    crate::test_support::on_cli_stack(|| {
        use clap::Parser as _;
        use clap::error::ErrorKind as ClapErrorKind;

        // WRITE path (`set`) must accept `--no-create`.
        let ok =
            Cli::try_parse_from(["tomlctl", "set", "/tmp/x.toml", "key", "val", "--no-create"]);
        assert!(
            ok.is_ok(),
            "`--no-create` must be accepted on the write subcommand `set`, got: {:?}",
            ok.err().map(|e| e.kind())
        );

        // READ path (`get`) must reject `--no-create` as an unknown argument.
        // Map to the clap error kind first so we never need `Debug` on `Cli`.
        let read_err_kind =
            Cli::try_parse_from(["tomlctl", "get", "/tmp/x.toml", "key", "--no-create"])
                .map_err(|e| e.kind())
                .err();
        assert_eq!(
            read_err_kind,
            Some(ClapErrorKind::UnknownArgument),
            "`--no-create` must NOT exist on the read subcommand `get` \
             (expected UnknownArgument), got: {read_err_kind:?}"
        );
    });
}

/// A flag written after a `<placeholder>` still reaches the parser: the
/// placeholder is argv, not a redirection that ends the command line. Asserted
/// over a temp tree so the live corpus cannot make it pass by accident.
#[test]
fn command_lint_checks_flags_written_after_a_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let commands = root.join("claude").join("commands");
    fs::create_dir_all(&commands).unwrap();

    let drifted = commands.join("drifted.md");
    fs::write(
        &drifted,
        "```bash\ntomlctl flow active add --slug <slug> --bogus-flag\n```\n",
    )
    .unwrap();
    let report = command_lint_report(std::slice::from_ref(&drifted), root);
    assert_eq!(
        report.failures.len(),
        1,
        "a bogus flag written after a placeholder must be reported: {:?}",
        report.failures
    );
    // clap names the offending flag but not the invocation it came from, so
    // the report carries the source line alongside the rejection.
    assert_eq!(
        report.failures[0].1, "tomlctl flow active add --slug <slug> --bogus-flag",
        "the failure must quote the offending line: {:?}",
        report.failures[0]
    );
    assert!(
        report.failures[0]
            .2
            .contains("unexpected argument '--bogus-flag' found"),
        "the failure must name the drifted flag, not just the rejection: {:?}",
        report.failures[0]
    );
}

/// A placeholder holding a space is one argv slot, so the flags after it are
/// still parsed, while a redirection whose target is followed by `2>` or `>`
/// still ends the argv.
#[test]
fn command_lint_checks_flags_written_after_a_spaced_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let commands = root.join("claude").join("commands");
    fs::create_dir_all(&commands).unwrap();

    let drifted = commands.join("drifted.md");
    fs::write(
        &drifted,
        "```bash\n\
         tomlctl tasks show <ids, comma-separated> --slug <slug> --bogus-flag\n\
         tomlctl tasks show [<ids, comma-separated>] --slug <slug> --with body\n\
         tomlctl flow active <in 2>err --bogus-flag\n\
         tomlctl flow active <in >out --bogus-flag\n\
         ```\n",
    )
    .unwrap();
    let report = command_lint_report(std::slice::from_ref(&drifted), root);
    assert_eq!(
        report.failures.len(),
        1,
        "only the bogus flag after the spaced placeholder must be reported: {:?}",
        report.failures
    );
    assert!(
        report.failures[0]
            .2
            .contains("unexpected argument '--bogus-flag' found"),
        "the failure must name the drifted flag: {:?}",
        report.failures[0]
    );
    assert!(
        report.failures[0].1.starts_with("tomlctl tasks show <ids,"),
        "the failure must come from the spaced-placeholder line: {:?}",
        report.failures[0]
    );
}

/// The placeholder substitution must not swallow shell plumbing: a
/// redirection, a heredoc opener and a bare `<` still end the argv, and a
/// well-formed invocation carrying placeholders is not drift.
#[test]
fn command_lint_still_truncates_at_shell_plumbing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let commands = root.join("claude").join("commands");
    fs::create_dir_all(&commands).unwrap();

    let clean = commands.join("clean.md");
    fs::write(
        &clean,
        "```bash\n\
         tomlctl flow active add --slug <slug> --branch <branch>\n\
         tomlctl backlog add-many --ndjson - <<'EOF'\n\
         tomlctl flow active > /dev/null --bogus-flag\n\
         tomlctl flow active 2>/dev/null --bogus-flag\n\
         tomlctl flow active < --bogus-flag\n\
         ```\n",
    )
    .unwrap();

    let report = command_lint_report(std::slice::from_ref(&clean), root);
    assert!(
        report.failures.is_empty(),
        "shell plumbing must still end the argv: {:?}",
        report.failures
    );
    assert!(
        report.unbalanced.is_empty(),
        "fixture must tokenise cleanly: {:?}",
        report.unbalanced
    );
}

/// A workflow script's prompt spans are linted with every `${…}` stood in: an
/// interpolation in a value slot, in a positional slot or standing for a whole
/// flag group is not drift, while a drifted flag beside one still is.
#[test]
fn command_lint_checks_workflow_script_spans() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let workflows = root.join("claude").join("workflows");
    fs::create_dir_all(&workflows).unwrap();

    let script = workflows.join("w.js");
    fs::write(
        &script,
        "const p = (c) => `Fetch with \\`tomlctl review show ${c.id} --for finder ${storeFlag}\\`,\n\
         then \\`tomlctl review add --run ${a.run} --cell ${c.id} ${storeFlag}\\`,\n\
         then \\`tomlctl review cover ${c.id} --bogus-flag ${storeFlag}\\`.`\n\
         const q = `tomlctl review verdict`\n",
    )
    .unwrap();

    assert_eq!(
        command_lint_workflow_scripts(&root.join("claude")),
        vec![script.clone()]
    );
    let report = command_lint_report(std::slice::from_ref(&script), root);
    assert_eq!(
        report.failures.len(),
        1,
        "exactly the drifted flag must be reported: {:?}",
        report.failures
    );
    assert!(
        report.failures[0].2.contains("--bogus-flag"),
        "the failure must name the drifted flag: {:?}",
        report.failures[0]
    );
}

const JS_META_OPEN: &str = "export const meta = {";

fn is_js_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// A quoted JS string at the start of `text`: its raw contents and what follows
/// it. `None` when it never closes.
fn js_string(text: &str) -> Option<(&str, &str)> {
    let quote = text.chars().next()?;
    let body = &text[quote.len_utf8()..];
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == quote {
            return Some((&body[..at], &body[at + quote.len_utf8()..]));
        }
    }
    None
}

/// `text` past a comment it opens with, so an apostrophe in prose cannot read
/// as a string opener.
fn js_skip_comment(text: &str) -> Option<&str> {
    if text.starts_with("//") {
        Some(text.find('\n').map_or("", |end| &text[end..]))
    } else if text.starts_with("/*") {
        Some(text.find("*/").map_or("", |end| &text[end + 2..]))
    } else {
        None
    }
}

#[derive(Default)]
struct JsMeta {
    name: Option<String>,
    spread: bool,
    interpolated: bool,
    closed: bool,
}

/// Walks a `meta` literal from just inside its opening brace. Only a top-level
/// `name:` names the script, and a `...` inside a string is not a spread.
fn js_meta_scan(after_open: &str) -> JsMeta {
    let mut meta = JsMeta::default();
    let mut depth = 1usize;
    let mut after_ident = false;
    let mut rest = after_open;
    while let Some(c) = rest.chars().next() {
        if let Some(past) = js_skip_comment(rest) {
            rest = past;
            after_ident = false;
            continue;
        }
        if rest.starts_with("...") {
            meta.spread = true;
            rest = &rest[3..];
            after_ident = false;
            continue;
        }
        if matches!(c, '\'' | '"' | '`') {
            let Some((body, past)) = js_string(rest) else {
                return meta;
            };
            meta.interpolated |= body.contains("${");
            rest = past;
            after_ident = false;
            continue;
        }
        if depth == 1
            && !after_ident
            && meta.name.is_none()
            && let Some(key_rest) = rest.strip_prefix("name")
            && let Some(value) = key_rest.trim_start().strip_prefix(':')
        {
            let value = value.trim_start();
            if value.starts_with(['\'', '"', '`'])
                && let Some((body, _)) = js_string(value)
            {
                meta.name = Some(body.to_string());
            }
        }
        match c {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => {
                depth -= 1;
                if depth == 0 {
                    meta.closed = true;
                    return meta;
                }
            }
            _ => {}
        }
        after_ident = is_js_ident(c);
        rest = &rest[c.len_utf8()..];
    }
    meta
}

/// Agent names a script spawns, from `agentType:` values and `<NAME>_AGENTS`
/// tables, then the `agentType:` values that are neither a lone string literal
/// nor a path ending `.agentType`. A shorthand `{ agentType }` has no value to read.
fn js_agent_names(source: &str) -> (Vec<String>, Vec<String>) {
    const KEY: &str = "agentType";
    let mut names = Vec::new();
    let mut opaque = Vec::new();

    for (at, _) in source.match_indices(KEY) {
        let before = &source[..at];
        let before = before.strip_suffix(['\'', '"']).unwrap_or(before);
        // `x.agentType : 'y'` and `x ? agentType : 'y'` are ternaries, not keys.
        if before.ends_with(|c| is_js_ident(c) || c == '.') || before.trim_end().ends_with('?') {
            continue;
        }
        let after = &source[at + KEY.len()..];
        let after = after.strip_prefix(['\'', '"']).unwrap_or(after);
        if after.starts_with(is_js_ident) {
            continue;
        }
        let Some(value) = after.trim_start().strip_prefix(':') else {
            continue;
        };
        let value = value.trim_start();
        let literal = if value.starts_with(['\'', '"']) {
            js_string(value)
        } else {
            None
        };
        let rest = match literal {
            Some((_, past)) => past,
            None => value.trim_start_matches(|c| is_js_ident(c) || c == '.' || c == '?'),
        };
        let path = &value[..value.len() - rest.len()];
        let ends_value = matches!(rest.trim_start().chars().next(), None | Some(',' | '}'));
        match literal {
            Some((name, _)) if ends_value => names.push(name.to_string()),
            None if ends_value && path.ends_with(".agentType") => {}
            _ => opaque.push(value.lines().next().unwrap_or_default().to_string()),
        }
    }

    for (at, _) in source.match_indices("const ") {
        let decl = &source[at + "const ".len()..];
        let ident_len = decl.find(|c| !is_js_ident(c)).unwrap_or(decl.len());
        if !decl[..ident_len].ends_with("_AGENTS") {
            continue;
        }
        let Some(mut rest) = decl[ident_len..]
            .trim_start()
            .strip_prefix('=')
            .and_then(|r| r.trim_start().strip_prefix('['))
        else {
            continue;
        };
        while let Some(c) = rest.chars().next() {
            if c == ']' {
                break;
            }
            if let Some(past) = js_skip_comment(rest) {
                rest = past;
            } else if matches!(c, '\'' | '"' | '`') {
                let Some((name, past)) = js_string(rest) else {
                    break;
                };
                names.push(name.to_string());
                rest = past;
            } else {
                rest = &rest[c.len_utf8()..];
            }
        }
    }

    names.sort();
    names.dedup();
    (names, opaque)
}

/// The object keys written inside each `agent(` call, each with its bracket depth:
/// 1 is the call's parentheses, so the options object's own keys sit at 2. Strings
/// and comments are skipped, except a quoted key; a shorthand `{ key }` is a key.
fn js_agent_calls(source: &str) -> Vec<Vec<(String, usize)>> {
    let mut calls = Vec::new();

    for (at, _) in source.match_indices("agent(") {
        if source[..at].ends_with(|c| is_js_ident(c) || c == '.') {
            continue;
        }
        let mut keys = Vec::new();
        let mut rest = &source[at + "agent(".len()..];
        let mut open = vec!['('];
        let mut prev_ident = false;
        let mut prev_significant = '(';
        while let Some(c) = rest.chars().next() {
            if let Some(past) = js_skip_comment(rest) {
                rest = past;
                continue;
            }
            let in_object = open.last() == Some(&'{') && matches!(prev_significant, '{' | ',');
            if matches!(c, '\'' | '"' | '`') {
                let Some((body, past)) = js_string(rest) else {
                    break;
                };
                if in_object && past.trim_start().starts_with(':') {
                    keys.push((body.to_string(), open.len()));
                }
                rest = past;
                prev_ident = false;
                prev_significant = c;
                continue;
            }
            if is_js_ident(c) && !prev_ident {
                let len = rest.find(|ch| !is_js_ident(ch)).unwrap_or(rest.len());
                let next = rest[len..].trim_start().chars().next();
                if in_object && matches!(next, Some(':' | ',' | '}')) {
                    keys.push((rest[..len].to_string(), open.len()));
                }
                rest = &rest[len..];
                prev_ident = false;
                prev_significant = 'a';
                continue;
            }
            match c {
                '{' | '[' | '(' => open.push(c),
                '}' | ']' | ')' => {
                    open.pop();
                    if open.is_empty() {
                        break;
                    }
                }
                _ => {}
            }
            if !c.is_whitespace() {
                prev_significant = c;
            }
            prev_ident = is_js_ident(c);
            rest = &rest[c.len_utf8()..];
        }
        calls.push(keys);
    }
    calls
}

/// `model` and `effort` keys set inside `agent(` calls. A flow agent's model and
/// effort live in its frontmatter, so a call site must not override them.
fn js_agent_override_keys(source: &str) -> Vec<&'static str> {
    const KEYS: [&str; 2] = ["model", "effort"];
    js_agent_calls(source)
        .into_iter()
        .flatten()
        .filter_map(|(key, _)| KEYS.into_iter().find(|k| *k == key))
        .collect()
}

/// `agent(` calls whose options object carries no `agentType` key of its own; the
/// runtime would spawn its default agent for them.
fn js_agent_calls_without_type(source: &str) -> usize {
    js_agent_calls(source)
        .iter()
        .filter(|keys| {
            !keys
                .iter()
                .any(|(key, depth)| key == "agentType" && *depth == 2)
        })
        .count()
}

/// The frontmatter `name:` of a markdown file, read from its leading `---` block.
fn frontmatter_name(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|line| line.trim_end() != "---")
        .find_map(|line| line.strip_prefix("name:"))
        .map(|value| value.trim().trim_matches(['"', '\'']).to_string())
}

/// The registry resolves an `agentType` by each agent file's frontmatter `name:`,
/// not by its file stem.
fn agent_frontmatter_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .filter_map(|p| frontmatter_name(&fs::read_to_string(p).ok()?))
        .collect()
}

fn md_stems(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .filter_map(|p| p.file_stem()?.to_str().map(str::to_string))
        .collect()
}

/// What the Workflow runtime and the agent registry require of one script: a
/// literal `meta` it can read, a name no command holds (a saved Workflow becomes
/// a command of that name), and agents that exist. It validates no JS syntax,
/// because a script's top-level `return` fails `node --check`.
fn workflow_script_problems(source: &str, claude_dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();

    if let Some(after_open) = source.strip_prefix(JS_META_OPEN) {
        let meta = js_meta_scan(after_open);
        if !meta.closed {
            problems.push("the meta block never closes".to_string());
        }
        if meta.spread {
            problems.push("meta holds a `...` spread, so the runtime skips the file".to_string());
        }
        if meta.interpolated {
            problems.push("meta holds a `${`, so the runtime skips the file".to_string());
        }
        match meta.name {
            None => problems.push("meta has no top-level `name:` string".to_string()),
            Some(name) if md_stems(&claude_dir.join("commands")).contains(&name) => {
                problems.push(format!("meta name `{name}` is already a command"));
            }
            Some(_) => {}
        }
    } else {
        problems.push(format!("the script must open with `{JS_META_OPEN}`"));
    }

    let agents = agent_frontmatter_names(&claude_dir.join("agents"));
    let (names, opaque) = js_agent_names(source);
    for name in names {
        if !agents.contains(&name) {
            problems.push(format!(
                "agent `{name}` is no agents/ file's frontmatter `name:`"
            ));
        }
    }
    for _ in 0..js_agent_calls_without_type(source) {
        problems.push(
            "an agent() call has no `agentType` key in its options object, so it runs the default agent"
                .to_string(),
        );
    }
    for value in opaque {
        problems.push(format!(
            "agentType value `{value}` is neither a string literal nor a path ending `.agentType`"
        ));
    }
    for key in js_agent_override_keys(source) {
        problems.push(format!(
            "an agent() call sets `{key}`, which belongs in the agent's frontmatter"
        ));
    }
    problems
}

#[test]
fn workflow_scripts_name_real_agents() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let claude_dir = crate_dir.parent().expect("repo root").join("claude");
    if !claude_dir.exists() {
        eprintln!("workflow_scripts: claude/ dir not found, skipping");
        return;
    }
    let scripts = command_lint_workflow_scripts(&claude_dir);
    assert!(!scripts.is_empty(), "the walk must find the saved scripts");
    let problems: Vec<String> = scripts
        .iter()
        .flat_map(|script| {
            let source = fs::read_to_string(script).unwrap();
            workflow_script_problems(&source, &claude_dir)
                .into_iter()
                .map(move |p| format!("{}: {p}", script.display()))
        })
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The scripts cannot call `check_milestone_id`, so each holds its own copy of
/// the rule; `an_id_the_workflows_cannot_run_is_refused` pins the Rust side.
#[test]
fn workflow_scripts_hold_the_milestone_id_rule() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let claude_dir = crate_dir.parent().expect("repo root").join("claude");
    if !claude_dir.exists() {
        eprintln!("workflow_scripts: claude/ dir not found, skipping");
        return;
    }
    let mut held = 0usize;
    for script in command_lint_workflow_scripts(&claude_dir) {
        let source = fs::read_to_string(&script).unwrap();
        for line in source
            .lines()
            .filter(|l| l.starts_with("const MILESTONE_ID = "))
        {
            held += 1;
            assert_eq!(
                line,
                "const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/",
                "{}",
                script.display()
            );
        }
    }
    assert!(held > 0, "no script holds a `MILESTONE_ID` pattern");
}

fn workflow_scripts_fixture_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let agents = dir.path().join("agents");
    let commands = dir.path().join("commands");
    fs::create_dir_all(&agents).unwrap();
    fs::create_dir_all(&commands).unwrap();
    for agent in ["real-agent", "other-agent", "table-agent"] {
        fs::write(
            agents.join(format!("{agent}.md")),
            format!("---\nname: {agent}\n---\nx"),
        )
        .unwrap();
    }
    fs::write(
        agents.join("drifted-stem.md"),
        "---\r\nname: \"drifted-name\"\r\n---\r\nx",
    )
    .unwrap();
    fs::write(commands.join("taken.md"), "x").unwrap();
    dir
}

/// Each accepted shape is one that a naive substring match would reject.
#[test]
fn workflow_scripts_accept_every_real_shape() {
    let dir = workflow_scripts_fixture_dir();
    let source = "export const meta = {\n\
         \x20 // it's a comment holding ... and ${x} and name: 'taken'\n\
         \x20 name: 'free-name',\n\
         \x20 description: 'a } brace, an ellipsis... and more',\n\
         \x20 phases: [{ title: 'A', name: 'taken' }],\n\
         }\n\
         const CELL_AGENTS = ['table-agent', // it's real\n\
         ]\n\
         const NOTES = ['not-an-agent']\n\
         await agent(p, { agentType: 'real-agent', label: 'x' })\n\
         await agent(p, { agentType:\"other-agent\" })\n\
         await agent(p, { agentType: cell.agentType, schema })\n\
         await agent(p, { agentType: cell?.agentType })\n\
         await agent(p, { agentType: 'drifted-name' })\n\
         await agent(p, { ...base, 'agentType': 'real-agent' })\n\
         await agent(f({ label }), { schema: s(a, b), agentType: 'real-agent' })\n\
         const row = { id, agentType }\n\
         log(`agentType ${cell.agentType ? cell.agentType : '(none)'}`)\n\
         const t = c ? agentType : 'also-not-an-agent'\n\
         return r.agentType === 'real-agent'\n";
    assert_eq!(
        workflow_script_problems(source, dir.path()),
        Vec::<String>::new()
    );
}

/// Each case must raise exactly its own problem, so no check hides behind another.
#[test]
fn workflow_scripts_reject_each_violation() {
    let dir = workflow_scripts_fixture_dir();
    let meta = "export const meta = { name: 'free-name' }\n";
    let cases: Vec<(String, &str)> = vec![
        (format!("// lead\n{meta}"), "must open with"),
        (
            "export const meta = { description: 'd' }\n".to_string(),
            "no top-level",
        ),
        (
            "export const meta = { phases: [{ name: 'nested' }] }\n".to_string(),
            "no top-level",
        ),
        (
            "export const meta = { rename: 'r' }\n".to_string(),
            "no top-level",
        ),
        (
            "export const meta = { name: NAME }\n".to_string(),
            "no top-level",
        ),
        (
            "export const meta = { name: 'taken' }\n".to_string(),
            "already a command",
        ),
        (
            "export const meta = { name: 'n', description: `a ${b}` }\n".to_string(),
            "`${`",
        ),
        (
            "export const meta = { name: 'n', ...base }\n".to_string(),
            "spread",
        ),
        (
            "export const meta = { name: 'n',\n".to_string(),
            "never closes",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'no-such-agent' }})\n"),
            "`no-such-agent`",
        ),
        (
            format!("{meta}agent(p, {{ agentType:\"no-such-agent\" }})\n"),
            "`no-such-agent`",
        ),
        (
            format!("{meta}agent(p, {{ 'agentType': 'no-such-agent' }})\n"),
            "`no-such-agent`",
        ),
        (
            format!("{meta}const CELL_AGENTS = ['real-agent', 'no-such-agent']\n"),
            "`no-such-agent`",
        ),
        (
            format!("{meta}const CELL_AGENTS=[\n  \"no-such-agent\",\n]\n"),
            "`no-such-agent`",
        ),
        (format!("{meta}agent(p, {{ agentType: kind }})\n"), "`kind"),
        (
            format!("{meta}agent(p, {{ agentType: cell.kind }})\n"),
            "`cell.kind",
        ),
        (
            format!("{meta}agent(p, {{ agentType: `real-agent` }})\n"),
            "neither",
        ),
        (
            format!("{meta}agent(p, {{ agentType: cell.agentType || 'x' }})\n"),
            "neither",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'real-agent' + s }})\n"),
            "neither",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'drifted-stem' }})\n"),
            "`drifted-stem`",
        ),
        (
            format!("{meta}agent(p, {{ label: 'x' }})\n"),
            "no `agentType` key",
        ),
        (format!("{meta}agent(p, opts)\n"), "no `agentType` key"),
        (
            format!("{meta}agent(p, {{ schema: {{ agentType: 'real-agent' }} }})\n"),
            "no `agentType` key",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'real-agent', model: 'opus' }})\n"),
            "sets `model`",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'real-agent', model }})\n"),
            "sets `model`",
        ),
        (
            format!("{meta}agent(p, {{ agentType: 'real-agent', 'effort': 'high' }})\n"),
            "sets `effort`",
        ),
    ];
    for (source, needle) in &cases {
        let problems = workflow_script_problems(source, dir.path());
        assert_eq!(problems.len(), 1, "{source}: {problems:#?}");
        assert!(problems[0].contains(needle), "{source}: {problems:#?}");
    }
}

/// The saved Workflow names a markdown file launches: each `Workflow({name: "<x>"`
/// call, and each literal `--workflow <x>` in a ```bash fence. A shorthand
/// `{name, …}` and a `<placeholder>` or `$var` value name nothing.
fn md_workflow_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (at, _) in text.match_indices("Workflow({") {
        let Some(value) = text[at + "Workflow({".len()..]
            .trim_start()
            .strip_prefix("name")
            .and_then(|r| r.trim_start().strip_prefix(':'))
            .map(str::trim_start)
        else {
            continue;
        };
        if value.starts_with(['"', '\''])
            && let Some((name, _)) = js_string(value)
        {
            names.push(name.to_string());
        }
    }
    for fence in bash_fences(text) {
        for line in &fence.lines {
            let mut tokens = line.text.split_whitespace();
            while let Some(token) = tokens.next() {
                if token != "--workflow" {
                    continue;
                }
                if let Some(name) = tokens.next().filter(|n| {
                    n.chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                }) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

/// The `meta.name` of each saved Workflow script.
fn workflow_meta_names(claude_dir: &Path) -> Vec<String> {
    command_lint_workflow_scripts(claude_dir)
        .iter()
        .filter_map(|script| {
            let source = fs::read_to_string(script).ok()?;
            js_meta_scan(source.strip_prefix(JS_META_OPEN)?).name
        })
        .collect()
}

/// Every Workflow name the markdown launches is a saved script's `meta.name`: the
/// runtime resolves a launch by that name, and `plan run start --workflow` takes
/// any string, so a rename otherwise surfaces only as a launch error.
#[test]
fn md_workflow_launches_name_saved_scripts() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root");
    let claude_dir = repo_root.join("claude");
    if !claude_dir.exists() {
        eprintln!("md_workflow_launches: claude/ dir not found, skipping");
        return;
    }
    let saved = workflow_meta_names(&claude_dir);
    assert!(!saved.is_empty(), "the walk must find the saved scripts");
    let mut launched = 0usize;
    let mut problems = Vec::new();
    for file in command_lint_scan_set(&claude_dir) {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        for name in md_workflow_names(&text) {
            launched += 1;
            if !saved.contains(&name) {
                problems.push(format!(
                    "{}: Workflow `{name}` is no claude/workflows/*.js script's meta name",
                    lint_rel_path(&file, repo_root)
                ));
            }
        }
    }
    assert!(launched > 0, "the scan must find the Workflow launches");
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn md_workflow_names_reads_only_literal_names() {
    let text = "Workflow({name: \"quoted\", args})\n\
         Workflow({\n  name: 'spread-over-lines',\n})\n\
         Workflow({name, args, resumeFromRunId})\n\
         Workflow({args, name: \"not-first\"})\n\
         prose --workflow outside-a-fence\n\
         ```bash\n\
         tomlctl plan run start --workflow fenced --run-id <id>\n\
         tomlctl plan run start --workflow <workflow>\n\
         tomlctl plan run start --workflow \"$wf\"\n\
         ```\n";
    assert_eq!(
        md_workflow_names(text),
        ["quoted", "spread-over-lines", "fenced"]
    );
}

/// Only a bare fence line closes a bash fence: a close carrying trailing
/// prose leaves the block open, so the lines after it are still scanned.
#[test]
fn bash_fences_close_only_at_a_bare_fence() {
    let fences = bash_fences(
        "```bash\n\
         tomlctl flow active\n\
         ```  \n\
         ```bash\n\
         tomlctl flow active\n\
         ``` trailing prose\n\
         tomlctl flow doctor\n\
         ```\n",
    );
    assert_eq!(fences.len(), 2);
    assert_eq!(fences[0].lines.len(), 1);
    let texts: Vec<&str> = fences[1].lines.iter().map(|l| l.text.trim()).collect();
    assert_eq!(
        texts,
        [
            "tomlctl flow active",
            "``` trailing prose",
            "tomlctl flow doctor"
        ]
    );
}

/// How a simple command joins the one before it on a logical line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Joint {
    Start,
    /// `|`: the previous command's stdout feeds this one.
    Pipe,
    /// `|&`: stdout and stderr both feed this one.
    PipeStderr,
    /// `;`, `&&` or `||`: no data flows between the two.
    List,
}

struct SimpleCommand {
    joint: Joint,
    text: String,
    /// Delimiter of a `<<` heredoc this command opens, if any.
    heredoc: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShellCtx {
    Code,
    Double,
}

/// Split one logical shell line into its simple commands. Single-quoted text
/// is opaque, double-quoted text is opaque except for a `$( … )` inside it,
/// and a command substitution's own separators split it like top-level ones,
/// so `X=$(tomlctl … | jq …)` still yields a tomlctl command piped into `jq`.
/// A `#` starting a word ends the line.
fn simple_commands(line: &str) -> Vec<SimpleCommand> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let fresh = |joint| SimpleCommand {
        joint,
        text: String::new(),
        heredoc: None,
    };
    let mut cur = fresh(Joint::Start);
    let mut stack = vec![ShellCtx::Code];
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if stack.last() == Some(&ShellCtx::Double) {
            match c {
                '\\' => {
                    cur.text.push(c);
                    cur.text.extend(next);
                    i += 2;
                    continue;
                }
                '"' => {
                    stack.pop();
                }
                '$' if next == Some('(') => {
                    stack.push(ShellCtx::Code);
                    cur.text.push_str("$(");
                    i += 2;
                    continue;
                }
                _ => {}
            }
            cur.text.push(c);
            i += 1;
            continue;
        }
        match c {
            '\\' => {
                cur.text.push(c);
                cur.text.extend(next);
                i += 2;
                continue;
            }
            '\'' => {
                let close = chars[i + 1..]
                    .iter()
                    .position(|&q| q == '\'')
                    .map_or(chars.len(), |p| i + 1 + p + 1);
                cur.text.extend(&chars[i..close]);
                i = close;
                continue;
            }
            '"' => stack.push(ShellCtx::Double),
            '$' if next == Some('(') => {
                stack.push(ShellCtx::Code);
                cur.text.push_str("$(");
                i += 2;
                continue;
            }
            '(' => stack.push(ShellCtx::Code),
            ')' if stack.len() > 1 => {
                stack.pop();
            }
            '#' if cur.text.is_empty() || cur.text.ends_with(char::is_whitespace) => break,
            '|' | ';' | '&' => {
                let (joint, width) = match (c, next) {
                    ('|', Some('|')) | ('&', Some('&')) => (Joint::List, 2),
                    ('|', Some('&')) => (Joint::PipeStderr, 2),
                    ('|', _) => (Joint::Pipe, 1),
                    (';', _) => (Joint::List, 1),
                    // A lone `&` is a redirection's (`2>&1`, `&>`) or a
                    // background marker; neither splits a pipeline.
                    _ => {
                        cur.text.push(c);
                        i += 1;
                        continue;
                    }
                };
                out.push(std::mem::replace(&mut cur, fresh(joint)));
                i += width;
                continue;
            }
            '<' if next == Some('<') => {
                if chars.get(i + 2) == Some(&'<') {
                    cur.text.push_str("<<<");
                    i += 3;
                    continue;
                }
                cur.text.push_str("<<");
                i += 2;
                let mut j = i;
                if chars.get(j) == Some(&'-') {
                    j += 1;
                }
                while chars.get(j).is_some_and(|c| c.is_whitespace()) {
                    j += 1;
                }
                let delim: String = chars[j..]
                    .iter()
                    .skip_while(|&&c| c == '\'' || c == '"')
                    .take_while(|&&c| c.is_ascii_alphanumeric() || c == '_')
                    .collect();
                if cur.heredoc.is_none() {
                    cur.heredoc = Some(delim);
                }
                continue;
            }
            _ => {}
        }
        cur.text.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

/// The program a simple command runs, by basename: shell keywords, `env`-style
/// assignments and the openers of a subshell or command substitution are
/// stepped over, so `X=$(tomlctl …` and `if tomlctl …` both name `tomlctl`.
fn command_word(text: &str) -> Option<String> {
    const PREFIX_WORDS: &[&str] = &[
        "if", "then", "else", "elif", "while", "until", "do", "!", "time", "command", "exec",
    ];
    for raw in text.split_whitespace() {
        let mut tok = raw;
        loop {
            if let Some(rest) = tok.strip_prefix("$(") {
                tok = rest;
            } else if let Some(rest) = tok.strip_prefix(['(', '{', '"', '`']) {
                tok = rest;
            } else {
                break;
            }
        }
        if tok.is_empty() || PREFIX_WORDS.contains(&tok) {
            continue;
        }
        if let Some((name, value)) = tok.split_once('=')
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            match value.trim_start_matches('"').strip_prefix("$(") {
                Some(inner) if !inner.is_empty() => tok = inner,
                _ => continue,
            }
        }
        let base = tok.rsplit(['/', '\\']).next().unwrap_or(tok);
        let base = base.strip_suffix(".exe").unwrap_or(base);
        return Some(base.trim_end_matches([')', '"', '`']).to_string());
    }
    None
}

/// Text tools whose job a tomlctl global output option already does.
fn is_text_tool(word: &str) -> bool {
    const TOOLS: &[&str] = &[
        "python", "node", "jq", "head", "tail", "tr", "cut", "sed", "awk", "grep",
    ];
    TOOLS.contains(&word) || word.starts_with("python")
}

/// The file operand of a `tomlctl set` command, as written. Global options
/// may precede the subcommand; a `--flag value` pair is stepped over.
fn set_target(text: &str) -> Option<String> {
    let tokens = shell_words::split(text)
        .unwrap_or_else(|_| text.split_whitespace().map(str::to_string).collect());
    let start = tokens.iter().position(|t| t.ends_with("tomlctl"))?;
    let mut prev_takes_value = false;
    let mut rest = tokens[start + 1..].iter();
    while let Some(tok) = rest.next() {
        if tok.starts_with('-') {
            prev_takes_value = tok.starts_with("--") && !tok.contains('=');
            continue;
        }
        if tok == "set" {
            return rest.next().cloned();
        }
        if !std::mem::take(&mut prev_takes_value) {
            return None;
        }
    }
    None
}

/// One guidance-canon breach: (file, line, rule name, logical line).
type GuidanceViolation = (String, usize, &'static str, String);

fn guidance_lint_fence(rel: &str, fence: &BashFence, out: &mut Vec<GuidanceViolation>) {
    let mut set_files: Vec<String> = Vec::new();
    let mut heredoc_end: Option<String> = None;

    for logical in &fence.lines {
        // A heredoc body is payload, not shell: it is neither linted nor
        // allowed to masquerade as commands.
        if let Some(delim) = &heredoc_end {
            if logical.text.trim() == delim {
                heredoc_end = None;
            }
            continue;
        }
        let mut flag = |rule: &'static str| {
            out.push((
                rel.to_string(),
                logical.line,
                rule,
                logical.text.trim().to_string(),
            ));
        };

        if logical.text.contains("items next-id") {
            flag("items-next-id");
        }

        let commands = simple_commands(&logical.text);
        let is_tomlctl =
            |cmd: &SimpleCommand| command_word(&cmd.text).as_deref() == Some("tomlctl");
        let piped = |cmd: &SimpleCommand| matches!(cmd.joint, Joint::Pipe | Joint::PipeStderr);

        for (i, cmd) in commands.iter().enumerate() {
            let downstream = commands.get(i + 1).filter(|n| piped(n));
            if is_tomlctl(cmd) {
                let stderr_redirect = ["2>&1", "2>/dev/null", "2> /dev/null"]
                    .iter()
                    .any(|r| cmd.text.contains(r))
                    || downstream.is_some_and(|n| n.joint == Joint::PipeStderr);
                if stderr_redirect {
                    flag("stderr-redirect");
                }
                if downstream
                    .and_then(|n| command_word(&n.text))
                    .is_some_and(|w| is_text_tool(&w))
                {
                    flag("pipe-to-text-tool");
                }
                if let Some(file) = set_target(&cmd.text) {
                    if set_files.contains(&file) {
                        flag("repeated-set");
                    } else {
                        set_files.push(file);
                    }
                }
            }
            if cmd.heredoc.is_some() {
                let feeds_tomlctl = commands[i..]
                    .iter()
                    .enumerate()
                    .take_while(|(k, c)| *k == 0 || piped(c))
                    .any(|(_, c)| is_tomlctl(c));
                if feeds_tomlctl {
                    flag("heredoc-into-tomlctl");
                }
            }
        }

        heredoc_end = commands
            .iter()
            .find_map(|c| c.heredoc.clone())
            .filter(|d| !d.is_empty());
    }
}

/// Every guidance-canon breach in the bash fences of a file set, skipping a
/// fence whose info-string carries `ignore-guidance-lint`.
fn guidance_lint_report(files: &[PathBuf], repo_root: &Path) -> Vec<GuidanceViolation> {
    let mut out = Vec::new();
    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rel = lint_rel_path(file, repo_root);
        for fence in bash_fences(&text) {
            if !fence.info.contains("ignore-guidance-lint") {
                guidance_lint_fence(&rel, &fence, &mut out);
            }
        }
    }
    out
}

/// Holds the harness markdown to the tomlctl guidance canon the tomlctl skill
/// states: no tomlctl stdout piped into a text tool, no heredoc feeding
/// tomlctl, no `2>&1` / `2>/dev/null` on tomlctl, no second `tomlctl set` on
/// one file in a fence, no `items next-id`. Scans the bash fences
/// `command_lint` scans; a fence documenting an anti-pattern opts out with
/// the info-string token `ignore-guidance-lint`.
#[test]
fn guidance_lint() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let claude_dir = repo_root.join("claude");
    if !claude_dir.exists() {
        eprintln!("guidance_lint: claude/ dir not found, skipping");
        return;
    }

    let files = command_lint_scan_set(&claude_dir);
    let violations = guidance_lint_report(&files, &repo_root);
    if !violations.is_empty() {
        let mut msg = format!(
            "guidance_lint: {} guidance-canon breach(es) in bash fences:\n",
            violations.len()
        );
        for (f, line, rule, text) in &violations {
            msg.push_str(&format!("  {f}:{line} [{rule}]\n    {text}\n"));
        }
        panic!("{msg}");
    }
}

/// Each anti-pattern is reported with its file, line and rule — every one,
/// not only the first — including a heredoc that reaches tomlctl through a
/// `\` continuation. Asserted over a temp tree so the live corpus cannot make
/// it pass by accident.
#[test]
fn guidance_lint_reports_every_anti_pattern() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let commands = root.join("claude").join("commands");
    fs::create_dir_all(&commands).unwrap();

    let doc = commands.join("bad.md");
    fs::write(
        &doc,
        "```bash\n\
         tomlctl tasks show 1 --slug x | python -c 'print(1)'\n\
         N=$(tomlctl items list <ledger> --count | tr -d ' ')\n\
         tomlctl items add-many <ledger> --ndjson - <<'EOF'\n\
         {\"id\":\"R1\"}\n\
         EOF\n\
         cat <<'EOF' \\\n\
           | tomlctl flow record --slug x --ndjson -\n\
         {}\n\
         EOF\n\
         tomlctl flow resolve 2>/dev/null\n\
         tomlctl --error-format json flow resolve 2>&1\n\
         tomlctl set <ctx> tasks.total 3\n\
         tomlctl set <ctx> updated 2026-01-01\n\
         tomlctl items next-id <ledger> --prefix R\n\
         ```\n",
    )
    .unwrap();

    let violations = guidance_lint_report(std::slice::from_ref(&doc), root);
    let found: Vec<(usize, &str)> = violations.iter().map(|v| (v.1, v.2)).collect();
    assert_eq!(
        found,
        vec![
            (2, "pipe-to-text-tool"),
            (3, "pipe-to-text-tool"),
            (4, "heredoc-into-tomlctl"),
            (7, "heredoc-into-tomlctl"),
            (11, "stderr-redirect"),
            (12, "stderr-redirect"),
            (14, "repeated-set"),
            (15, "items-next-id"),
        ],
        "{violations:?}"
    );
    assert!(violations.iter().all(|v| v.0 == "claude/commands/bad.md"));
}

/// The canon's legal forms pass: tomlctl piped into tomlctl, a `printf` row
/// pipe into tomlctl, text tools on non-tomlctl output, a heredoc feeding
/// something else (whose body is not linted), one `set` per file, and any
/// anti-pattern inside a fence tagged `ignore-guidance-lint`.
#[test]
fn guidance_lint_accepts_the_canon_forms() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let commands = root.join("claude").join("commands");
    fs::create_dir_all(&commands).unwrap();

    let doc = commands.join("good.md");
    fs::write(
        &doc,
        "```bash\n\
         tomlctl tasks train --slug x --ndjson | tomlctl flow record --slug x --ndjson -\n\
         printf '%s\\n' '{\"a\":1}' | tomlctl backlog check --ndjson -\n\
         git diff --cached --stat | tail -1\n\
         tomlctl items list <ledger> --where 'summary~a|b' --template '{id} | {file}'\n\
         git commit -F - <<'EOF'\n\
         tomlctl items list x | jq .\n\
         EOF\n\
         tomlctl set <ctx> tasks.total 3 updated 2026-01-01\n\
         tomlctl set <other> status done\n\
         # tomlctl output is never piped into grep\n\
         ```\n\
         \n\
         ```bash ignore-guidance-lint\n\
         tomlctl --error-format json flow resolve 2>&1\n\
         tomlctl items next-id <ledger>\n\
         ```\n",
    )
    .unwrap();

    let violations = guidance_lint_report(std::slice::from_ref(&doc), root);
    assert!(violations.is_empty(), "{violations:?}");
}

/// One flag cell of a `| Flag | … |` table, carrying the subcommand path the
/// nearest enclosing backticked heading attributes it to.
struct DocumentedFlag {
    file: String,
    /// Heading path with any leading `tomlctl` dropped, e.g.
    /// `["tasks", "import-plan"]`.
    path: Vec<String>,
    /// Long name without its leading dashes, as `Arg::get_long` spells it.
    long: String,
}

/// A heading that is one backticked span and nothing else — the reference
/// docs' spelling of "this section documents this verb". A heading carrying
/// prose around the backticks (`## The `check` verdict ladder`) names no verb
/// and must not lend its context to a table below it.
fn subcommand_heading_path(line: &str) -> Option<Vec<String>> {
    let rest = line.trim_start_matches('#');
    let inner = rest.trim().strip_prefix('`')?.strip_suffix('`')?;
    if inner.contains('`') {
        return None;
    }
    let mut tokens: Vec<String> = inner.split_whitespace().map(str::to_string).collect();
    if tokens.first().is_some_and(|t| t == "tomlctl") {
        tokens.remove(0);
    }
    (!tokens.is_empty()).then_some(tokens)
}

/// The first cell of a table row. `\|` inside a cell is an escaped literal
/// (`` `S` \| `M` ``), not a column break.
fn first_table_cell(row: &str) -> &str {
    let body = row.strip_prefix('|').unwrap_or(row);
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        match c {
            '\\' => escaped = !escaped,
            '|' if !escaped => return &body[..i],
            _ => escaped = false,
        }
    }
    body
}

/// Long names of the backticked spans in a cell. A cell naming two spellings
/// of one option (`` `--action` / `--action-file` ``) documents both.
fn cell_long_names(cell: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = cell;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else { break };
        if let Some(name) = after[..close].strip_prefix("--")
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            out.push(name.to_string());
        }
        rest = &after[close + 1..];
    }
    out
}

/// Collect every flag-table cell in one document. Fenced blocks are skipped
/// so a `# comment` in a bash example cannot displace the heading a table
/// below the fence still belongs to.
fn documented_flags(text: &str, rel: &str) -> Vec<DocumentedFlag> {
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut heading: Option<Vec<String>> = None;
    // The open flag table's subcommand path; `None` also covers a flag table
    // under a heading that names no verb, whose cells are unattributable.
    let mut table: Option<Vec<String>> = None;

    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            table = None;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.starts_with("# ")
            || trimmed.starts_with("## ")
            || trimmed.starts_with("### ")
            || trimmed.starts_with("#### ")
        {
            heading = subcommand_heading_path(trimmed);
            table = None;
            continue;
        }
        if !trimmed.starts_with('|') {
            table = None;
            continue;
        }
        let cell = first_table_cell(trimmed).trim();
        if cell == "Flag" {
            table = heading.clone();
            continue;
        }
        let Some(path) = table.as_ref() else {
            continue;
        };
        // The `|---|---|` rule between header and body.
        if !cell.is_empty() && cell.chars().all(|c| c == '-' || c == ':') {
            continue;
        }
        for long in cell_long_names(cell) {
            out.push(DocumentedFlag {
                file: rel.to_string(),
                path: path.clone(),
                long,
            });
        }
    }

    out
}

/// Long names clap accepts for a subcommand path, or `None` when the path
/// names no subcommand. Args are unioned along the path so a `global` flag
/// declared at the root counts as accepted at every depth.
fn accepted_long_names(root: &clap::Command, path: &[String]) -> Option<Vec<String>> {
    let longs = |cmd: &clap::Command| -> Vec<String> {
        cmd.get_arguments()
            .filter_map(|a| a.get_long())
            .map(str::to_string)
            .collect()
    };
    let mut cmd = root;
    let mut out = longs(cmd);
    for token in path {
        cmd = cmd.find_subcommand(token.as_str())?;
        out.extend(longs(cmd));
    }
    Some(out)
}

/// Lint outcome over the flag tables of one file set.
struct FlagTableReport {
    /// Cells resolved and checked — zero over the live corpus would mean the
    /// table parser stopped matching, not that the docs are clean.
    checked: usize,
    /// (file, subcommand path, message).
    failures: Vec<(String, String, String)>,
}

fn flag_table_report(files: &[PathBuf], repo_root: &Path) -> FlagTableReport {
    crate::test_support::on_cli_stack(|| flag_table_report_inner(files, repo_root))
}

fn flag_table_report_inner(files: &[PathBuf], repo_root: &Path) -> FlagTableReport {
    use clap::CommandFactory as _;

    let mut root = Cli::command();
    root.build();

    let mut checked = 0usize;
    let mut failures = Vec::new();

    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rel = lint_rel_path(file, repo_root);

        for documented in documented_flags(&text, &rel) {
            checked += 1;
            let printed = documented.path.join(" ");
            match accepted_long_names(&root, &documented.path) {
                None => failures.push((
                    documented.file,
                    printed.clone(),
                    format!("no `tomlctl {printed}` subcommand exists"),
                )),
                Some(accepted) => {
                    if !accepted.contains(&documented.long) {
                        failures.push((
                            documented.file,
                            printed.clone(),
                            format!(
                                "`--{}` is not an argument of `tomlctl {printed}`",
                                documented.long
                            ),
                        ));
                    }
                }
            }
        }
    }

    FlagTableReport { checked, failures }
}

/// Doc↔CLI flag-drift guard over the markdown flag TABLES, which carry the
/// bulk of the documented flag surface while the fenced examples
/// `command_lint` parses carry one or two invocations per verb. Every
/// `| Flag | … |` row's flag cell is resolved against the real clap argument
/// set of the subcommand its backticked heading names.
///
/// One direction only: a documented flag that does not exist. The reverse —
/// an existing flag no table lists — is not assertable here, because the
/// shared read/write bundles are deliberately documented once in prose
/// rather than repeated in each verb's table.
#[test]
fn flag_table_lint() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let claude_dir = repo_root.join("claude");
    if !claude_dir.exists() {
        eprintln!("flag_table_lint: claude/ dir not found, skipping");
        return;
    }

    let files = command_lint_scan_set(&claude_dir);
    let report = flag_table_report(&files, &repo_root);

    assert!(
        report.checked > 0,
        "flag_table_lint parsed no flag-table rows at all — the table parser \
         has stopped matching the reference docs' shape"
    );

    if !report.failures.is_empty() {
        let mut msg = String::new();
        msg.push_str(&format!(
            "flag_table_lint: {} doc↔CLI flag drift(s) found.\n",
            report.failures.len()
        ));
        msg.push_str(
            "Each line below is a markdown flag-table row whose flag the real \
             clap parser does not define on the subcommand its heading \
             names:\n",
        );
        for (f, path, e) in &report.failures {
            msg.push_str(&format!(
                "  {f}\n    verb:  tomlctl {path}\n    error: {e}\n"
            ));
        }
        panic!("{msg}");
    }
}

/// A table row naming a flag the verb does not define is drift, and a fenced
/// `#` comment between the heading and the table does not break the
/// attribution. Asserted over a temp tree so the live corpus cannot make it
/// pass by accident.
#[test]
fn flag_table_lint_reports_a_row_naming_an_absent_flag() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let references = root.join("claude").join("skills").join("x");
    fs::create_dir_all(&references).unwrap();

    let doc = references.join("drifted.md");
    fs::write(
        &doc,
        "## `tasks add`\n\
         \n\
         ```bash\n\
         # not a heading\n\
         tomlctl tasks add --slug <slug>\n\
         ```\n\
         \n\
         | Flag | Value | Meaning | Default |\n\
         |---|---|---|---|\n\
         | `--title` | text | Row title. | — |\n\
         | `--effort` | `S` \\| `M` \\| `L` | Sizing. | — |\n\
         | `--action` / `--action-file` | text / path | Action body. | empty |\n\
         | `--bogus-flag` | text | Drift. | — |\n",
    )
    .unwrap();

    let report = flag_table_report(std::slice::from_ref(&doc), root);
    assert_eq!(
        report.checked, 5,
        "every flag cell below the fence must still be attributed to the \
         heading above it: {:?}",
        report.failures
    );
    assert_eq!(
        report.failures.len(),
        1,
        "exactly the absent flag must be reported: {:?}",
        report.failures
    );
    assert_eq!(report.failures[0].1, "tasks add");
    assert!(
        report.failures[0].2.contains("--bogus-flag"),
        "the failure must name the drifted flag: {:?}",
        report.failures[0]
    );
}

/// A flag table under a heading that names no verb is skipped rather than
/// misattributed; a heading that LOOKS like a verb and is not is drift.
#[test]
fn flag_table_lint_attributes_only_backticked_verb_headings() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let references = root.join("claude").join("skills").join("x");
    fs::create_dir_all(&references).unwrap();

    let shared = references.join("shared.md");
    fs::write(
        &shared,
        "## Store target\n\
         \n\
         | Flag | Value | Meaning |\n\
         |---|---|---|\n\
         | `--slug` / `--file` | text | Store to resolve. |\n",
    )
    .unwrap();
    let report = flag_table_report(std::slice::from_ref(&shared), root);
    assert_eq!(
        report.checked, 0,
        "a table under a prose heading is unattributable and must be skipped"
    );
    assert!(report.failures.is_empty(), "{:?}", report.failures);

    let renamed = references.join("renamed.md");
    fs::write(
        &renamed,
        "## `tasks bogus-verb`\n\
         \n\
         | Flag | Value | Meaning |\n\
         |---|---|---|\n\
         | `--title` | text | Row title. |\n",
    )
    .unwrap();
    let report = flag_table_report(std::slice::from_ref(&renamed), root);
    assert_eq!(
        report.failures.len(),
        1,
        "a heading naming no subcommand must be reported, not silently \
         disable the table below it: {:?}",
        report.failures
    );
    assert!(
        report.failures[0].2.contains("tasks bogus-verb"),
        "{:?}",
        report.failures[0]
    );
}
