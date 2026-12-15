//! `tomlctl agents audit` — the Bash commands a launch's agents ran that match
//! a pattern, read from the `agent-*.jsonl` transcripts in one directory.
//! Read-only: nothing is written and no subdirectory is entered.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::{Value as JsonValue, json};

use crate::errors::{ErrorKind, tagged_err};
use crate::gate::runner::{self, Recognised};
use crate::gates_config::{self, GatesConfig, Tier};
use crate::io::repo_or_cwd_root;

/// The patterns used when none is given: the build and whole-suite test runs
/// of the common toolchains, which a milestone gate owns, and process kills by
/// image name, which reach processes the agent did not start, and git commands
/// that change the index, which only the orchestrator stages. Compile checks
/// such as `cargo clippy`, and kills by PID, pass.
pub(crate) const DEFAULT_PATTERNS: &[&str] = &[
    r"\bcargo\s+(?:\+\S+\s+)?(?:build|test|nextest)\b",
    r"\b(?:bun|npm|pnpm|yarn)\s+(?:run\s+)?(?:test|build)\b",
    r"\b(?:npx|bunx|pnpm\s+exec)\s+(?:vitest|jest|playwright\s+test)\b",
    r"\bdocker\s+(?:compose\s+|buildx\s+)?build\b",
    r"\bgo\s+(?:build|test)\b",
    r"\bdotnet\s+(?:build|test)\b",
    r"\bpytest\b",
    r"\b(?:bun|node)\s+(?:-e|--eval)\b.*\bscripts/\S",
    // `//IM` is the Git Bash spelling of `/IM`.
    r"(?i)\btaskkill(?:\.exe)?\b[^|;&\n]*\s/{1,2}im\b",
    r"\b(?:pkill|killall)\b",
    r"(?i)\bStop-Process\b[^;&\n]*\s-(?:Name|ProcessName)\b",
    r"(?i)\bGet-Process\b[^|\n]*\|\s*Stop-Process\b",
    r"\bgit(?:\s+-[A-Za-z-]+(?:[= ]\S+)?)*\s+(?:rm|add|mv|stage|commit|stash)\b",
    r"\bgit(?:\s+-[A-Za-z-]+(?:[= ]\S+)?)*\s+restore\b[^|;&\n]*\s(?:--staged|-S)\b",
];

/// The longest command a row carries, in characters, besides the `...`
/// marking each end a longer command was cut at.
pub(crate) const COMMAND_CAP: usize = 200;

/// The words that start the per-task check a worker runs, which is never a
/// breach.
const TASK_CHECK: &[&str] = &["tomlctl", "plan", "task-check"];

/// Valued flags whose value picks a target, a shard or the tests to leave
/// out, so the value names no test the run is narrowed to.
const NOT_NAMING_VALUED: &[&str] = &[
    "--test",
    "--bin",
    "--example",
    "--bench",
    "--run-ignored",
    "--partition",
    "--skip",
    "--shard",
    "--exclude",
    "--testPathIgnorePatterns",
    "--changedSince",
    "--selectProjects",
    "-m",
    "--deselect",
    "--ignore",
    "--ignore-glob",
];

/// nextest's filterset flags: the value names a test only through `test(`.
const FILTERSETS: &[&str] = &["-E", "--filterset", "--filter-expr"];

/// One `{agent, command}` row per matching Bash command, ordered by
/// transcript file name and then by position in the transcript. A command
/// also matches when it contains one of `gates`, whitespace runs collapsed.
/// With the default patterns, a heredoc body that is file content is not
/// matched (see [`without_heredoc_bodies`]), nor is a match reported that
/// starts a worker's own run (see [`worker_run`]); the gates config is read
/// from the repository root for that.
pub(crate) fn rows(dir: &Path, patterns: &[String], gates: &[String]) -> Result<JsonValue> {
    let config = if patterns.is_empty() {
        Some(load_config(&repo_or_cwd_root()?)?)
    } else {
        None
    };
    let out = matching(dir, patterns, gates, config.as_ref())?
        .into_iter()
        .map(|row| json!({"agent": row.agent, "command": row.shown}))
        .collect();
    Ok(JsonValue::Array(out))
}

/// The gates config under `root`: empty when the file is absent, an error
/// naming the entry when it is malformed.
pub(crate) fn load_config(root: &Path) -> Result<GatesConfig> {
    gates_config::load(root).map_err(|message| {
        tagged_err(
            ErrorKind::Validation,
            Some(root.join(gates_config::CONFIG)),
            message,
        )
    })
}

/// Whether `command`, read from its first word once [`without_wrappers`] has
/// dropped its prefixes, is a worker's own run: the per-task check call, a
/// `dotnet build` of one project, a cheap-tier run that matches no default
/// pattern, or a test run the runner module recognises as narrowed to named
/// tests.
pub(crate) fn worker_run(command: &str, config: &GatesConfig) -> bool {
    let command = without_wrappers(command);
    is_task_check(&command)
        || single_project_build(&command)
        || cheap_run(&command, config)
        || narrowed_test(&command, config)
}

/// Valued `dotnet build` options, whose value is no project to build.
const DOTNET_BUILD_VALUED: &[&str] = &[
    "-c",
    "--configuration",
    "-f",
    "--framework",
    "-o",
    "--output",
    "-r",
    "--runtime",
    "-a",
    "--arch",
    "--os",
    "-v",
    "--verbosity",
    "-s",
    "--source",
    "-p",
    "--property",
    "--version-suffix",
];

/// `command` less its leading `time`, `timeout [options] <duration>`,
/// `nice [options]`, `env [options]` and `VAR=value` words, which run the
/// words after them unchanged. A leading `cd <dir> &&` is kept; a quoted
/// assignment ends the stripping, since its value may hold spaces.
pub(crate) fn without_wrappers(command: &str) -> String {
    let text = command.trim_start();
    let (cd, mut rest) = match split_word(text) {
        Some(("cd", after)) => match split_word(after) {
            Some((_, after)) => match split_word(after) {
                Some(("&&", after)) => (&text[..text.len() - after.len()], after),
                _ => ("", text),
            },
            None => ("", text),
        },
        _ => ("", text),
    };
    while let Some((word, after)) = split_word(rest) {
        let name = word.rsplit('/').next().unwrap_or(word);
        rest = match name {
            "time" => skip_options(after, &[]),
            "timeout" => match split_word(skip_options(
                after,
                &["-k", "-s", "--kill-after", "--signal"],
            )) {
                Some((_, after)) => after,
                None => break,
            },
            "nice" => skip_options(after, &["-n", "--adjustment"]),
            "env" => skip_options(after, &["-u", "--unset", "-C", "--chdir"]),
            _ if is_assignment(word) => after,
            _ => break,
        };
    }
    if cd.is_empty() {
        rest.trim_start().to_string()
    } else {
        format!("{cd} {}", rest.trim_start())
    }
}

/// The first whitespace-separated word of `text` and the text after it.
fn split_word(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if text.is_empty() {
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    Some((&text[..end], &text[end..]))
}

/// `text` less its leading options, each of `valued` taking the next word
/// unless written `--name=value`.
fn skip_options<'a>(mut text: &'a str, valued: &[&str]) -> &'a str {
    while let Some((word, after)) = split_word(text) {
        if !word.starts_with('-') || word == "-" || word == "--" {
            return if word == "--" { after } else { text };
        }
        text = if valued.contains(&word) {
            split_word(after).map_or(after, |(_, rest)| rest)
        } else {
            after
        };
    }
    text
}

/// A `VAR=value` word with no quote in it.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, value)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && !value.contains(['\'', '"'])
    })
}

/// A `dotnet build` whose one target is a `.csproj` or `.fsproj`: a compile
/// check of that project. A solution, a directory or no target builds more.
fn single_project_build(command: &str) -> bool {
    let words = runner::parse_command(command).words;
    let mut iter = words.iter();
    let tool = iter.next().map(|word| {
        let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
        name.strip_suffix(".exe").unwrap_or(name).to_string()
    });
    if tool.as_deref() != Some("dotnet") || iter.next().map(String::as_str) != Some("build") {
        return false;
    }
    let mut targets = Vec::new();
    while let Some(word) = iter.next() {
        if word.starts_with('-') {
            if DOTNET_BUILD_VALUED.contains(&word.as_str()) {
                iter.next();
            }
        } else {
            targets.push(word.to_ascii_lowercase());
        }
    }
    matches!(targets.as_slice(), [target] if target.ends_with(".csproj") || target.ends_with(".fsproj"))
}

/// A run the runner module tiers cheap, such as a `[[gate]]` entry of tier
/// cheap, whose words up to the first shell operator match no default
/// pattern, so an entry naming a whole build still leaves the build reported.
fn cheap_run(command: &str, config: &GatesConfig) -> bool {
    let run = runner::parse_command(command).words.join(" ");
    runner::recognise(command, config).is_some_and(|found| found.tier == Tier::Cheap)
        && !DEFAULT_REGEXES.iter().any(|re| re.is_match(&run))
}

static DEFAULT_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    DEFAULT_PATTERNS
        .iter()
        .map(|p| Regex::new(p).expect("default audit pattern compiles"))
        .collect()
});

fn is_task_check(command: &str) -> bool {
    let words = runner::parse_command(command).words;
    let mut words = words.iter();
    let first = words.next().map(|word| {
        let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
        name.strip_suffix(".exe").unwrap_or(name).to_string()
    });
    first.as_deref() == Some(TASK_CHECK[0]) && words.take(2).eq(TASK_CHECK[1..].iter())
}

/// A recognised test run whose selection names tests. A libtest run must
/// also hold `--lib`, so a filter never builds every test target; a pytest
/// run may name a test file as a path instead. A run of a wrapped command a
/// `[[gate]]` entry declares is judged by the words after the entry's match,
/// read as its runner's own arguments.
fn narrowed_test(command: &str, config: &GatesConfig) -> bool {
    let Some(found) = runner::recognise(command, config) else {
        return false;
    };
    if found.configured {
        return unwrapped(command, config).is_some_and(|inner| selects_tests(&inner, true));
    }
    selects_tests(&found, false)
}

fn selects_tests(found: &Recognised, wrapped: bool) -> bool {
    if found.tier != Tier::Suite {
        return false;
    }
    let words: &[String] = found.selection.as_ref().map_or(&[], |s| &s.words);
    match found.runner.as_deref() {
        None => false,
        Some("libtest") if !wrapped => words.iter().any(|w| w == "--lib") && names_tests(words),
        Some("pytest") => {
            names_tests(words) || found.scope.paths.iter().any(|path| path.ends_with(".py"))
        }
        Some(_) => names_tests(words),
    }
}

/// The run a `[[gate]]` entry's runner makes of the words after the entry's
/// match in `command`, recognised with no config.
fn unwrapped(command: &str, config: &GatesConfig) -> Option<Recognised> {
    let entry = config.lookup(command)?;
    let end = Regex::new(&entry.pattern).ok()?.find(command)?.end();
    let head = match entry.runner.as_deref()? {
        "nextest" => "cargo nextest run",
        "libtest" => "cargo test",
        "vitest" => "vitest run",
        "jest" => "jest",
        "bun" => "bun test",
        "pytest" => "pytest",
        "vstest" => "DOTNET_TEST_RUNNER=VSTest dotnet test",
        "mtp" => "DOTNET_TEST_RUNNER=Microsoft.Testing.Platform dotnet test",
        _ => return None,
    };
    let rest = command[end..].trim_start();
    let rest = match rest.strip_prefix("--") {
        Some(after) if after.is_empty() || after.starts_with(char::is_whitespace) => {
            after.trim_start()
        }
        _ => rest,
    };
    runner::recognise(&format!("{head} {rest}"), &GatesConfig::default())
}

/// Whether a selection's words name a test: a word that is no flag and no
/// value of a flag in [`NOT_NAMING_VALUED`] or of a `--filter-not-` flag, or a
/// filterset holding `test(`.
fn names_tests(words: &[String]) -> bool {
    let mut iter = words.iter();
    let mut excluding = false;
    while let Some(word) = iter.next() {
        if word == "--" {
            excluding = false;
            continue;
        }
        if !word.starts_with('-') || word == "-" {
            if !excluding {
                return true;
            }
            continue;
        }
        let (name, inline) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => match word.strip_prefix("-E").filter(|v| !v.is_empty()) {
                Some(value) if !word.starts_with("--") => ("-E", Some(value.to_string())),
                _ => (word.as_str(), None),
            },
        };
        excluding = name.starts_with("--filter-not-");
        if FILTERSETS.contains(&name) {
            let value = inline.or_else(|| iter.next().cloned());
            if value.is_some_and(|value| value.contains("test(")) {
                return true;
            }
        } else if NOT_NAMING_VALUED.contains(&name) && inline.is_none() {
            iter.next();
        }
    }
    false
}

/// The command with each heredoc body removed, unless the heredoc may feed a
/// shell, whose body is commands rather than file content. A command that
/// loses no body is returned as it was written. Not to be applied to its own
/// output, where an opening line left without its body could take a later
/// heredoc's end for its own.
pub(crate) fn without_heredoc_bodies(command: &str) -> String {
    let mut removed = false;
    let mut out = Vec::new();
    let mut pending = VecDeque::new();
    let mut dropped = Vec::new();
    for line in command.lines() {
        if let Some((delimiter, dash, keep)) = pending.front() {
            let end = if *dash {
                line.trim_start_matches('\t')
            } else {
                line
            };
            if end.trim_end_matches('\r') == delimiter {
                pending.pop_front();
                if pending.is_empty() {
                    removed |= !dropped.is_empty();
                    dropped.clear();
                }
            } else if *keep {
                out.push(line);
            } else {
                dropped.push(line);
            }
            continue;
        }
        out.push(line);
        let keep = names_shell(line);
        pending.extend(
            heredoc_delimiters(line)
                .into_iter()
                .map(|(delimiter, dash)| (delimiter, dash, keep)),
        );
    }
    if !removed {
        return command.to_string();
    }
    if !pending.is_empty() {
        out.extend(dropped);
    }
    out.join("\n")
}

/// Each `<<WORD`, `<<-WORD`, `<<'WORD'` or `<<"WORD"` on the line, in order,
/// with whether it is the tab-stripping `<<-` form. A `<<<` here-string is none.
fn heredoc_delimiters(line: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("<<") {
        let after = &rest[at + 2..];
        if let Some(string) = after.strip_prefix('<') {
            rest = string;
            continue;
        }
        let (dash, after) = match after.strip_prefix('-') {
            Some(after) => (true, after),
            None => (false, after),
        };
        let after = after.trim_start();
        let end = after
            .find(|c: char| c.is_whitespace() || ";&|<>()".contains(c))
            .unwrap_or(after.len());
        let delimiter: String = after[..end]
            .chars()
            .filter(|c| !matches!(c, '\'' | '"' | '\\'))
            .collect();
        if !delimiter.is_empty() {
            out.push((delimiter, dash));
        }
        rest = &after[end..];
    }
    out
}

/// The interpreters whose heredoc body is commands rather than file content.
const SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "pwsh", "powershell"];

/// A redirection with the file or heredoc delimiter it names. A process
/// substitution, `<(` or `>(`, is none, since what it holds is run.
static REDIRECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"[<>]-?\s*['"]?[^\s'"<>()|;&]+"#).expect("redirection pattern compiles")
});

/// Whether any word of `line` but a redirection's target names a shell. The
/// word's position is not checked, since any command before it, such as
/// `sudo -u x` or `docker exec -i c`, may be what starts the shell; a mention
/// that starts none keeps the body, which costs a false lead and hides nothing.
fn names_shell(line: &str) -> bool {
    REDIRECTION
        .replace_all(line, " ")
        .split(|c: char| c.is_whitespace() || "|;&(){}<>`'\"$!".contains(c))
        .map(|word| word.rsplit(['/', '\\']).next().unwrap_or(word))
        .map(|word| word.strip_suffix(".exe").unwrap_or(word))
        .any(|word| SHELLS.contains(&word))
}

/// One matching Bash command from a transcript: the agent, the command whole,
/// the form of it that was matched, and that form within [`COMMAND_CAP`].
pub(crate) struct Matched {
    pub(crate) agent: String,
    pub(crate) command: String,
    pub(crate) read: String,
    pub(crate) shown: String,
}

/// One row per matching command, in the order `rows` prints. With no
/// `patterns` the default ones are matched, and each command is read by
/// [`without_heredoc_bodies`] first; given patterns match it whole. With
/// `exempt`, a match that starts a [`worker_run`] under that config is skipped.
pub(crate) fn matching(
    dir: &Path,
    patterns: &[String],
    gates: &[String],
    exempt: Option<&GatesConfig>,
) -> Result<Vec<Matched>> {
    let regexes = compile(patterns)?;
    let gates: Vec<String> = gates
        .iter()
        .map(|g| collapse(g))
        .filter(|g| !g.is_empty())
        .collect();
    let mut files: Vec<(String, std::path::PathBuf)> = fs::read_dir(dir)
        .with_context(|| format!("agents audit: reading {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stem = name.strip_suffix(".jsonl")?;
            stem.starts_with("agent-")
                .then(|| (stem.to_owned(), entry.path()))
        })
        .collect();
    files.sort();

    let mut out = Vec::new();
    for (agent, path) in files {
        let text =
            fs::read(&path).with_context(|| format!("agents audit: reading {}", path.display()))?;
        let text = String::from_utf8_lossy(&text);
        for command in bash_commands(&text) {
            let read = if patterns.is_empty() {
                without_heredoc_bodies(&command)
            } else {
                command.clone()
            };
            if let Some(shown) = matched(&read, &regexes, &gates, exempt) {
                out.push(Matched {
                    agent: agent.clone(),
                    command,
                    read,
                    shown,
                });
            }
        }
    }
    Ok(out)
}

fn compile(patterns: &[String]) -> Result<Vec<Regex>> {
    if patterns.is_empty() {
        return Ok(DEFAULT_REGEXES.clone());
    }
    patterns
        .iter()
        .map(|p| Regex::new(p).with_context(|| format!("agents audit: invalid --pattern `{p}`")))
        .collect()
}

/// Every Bash `tool_use` command in a transcript, once per call. A line that
/// is not JSON, or has no `message.content` array, is skipped. A transcript
/// copies a call into later lines, such as an `api-request-blob` line holding
/// the request that replays it, so a call whose `id` and command were already
/// read is skipped.
fn bash_commands(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<JsonValue>(line) else {
            continue;
        };
        let Some(content) = value
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(JsonValue::as_array)
        else {
            continue;
        };
        for entry in content {
            if entry.get("type").and_then(JsonValue::as_str) != Some("tool_use")
                || entry.get("name").and_then(JsonValue::as_str) != Some("Bash")
            {
                continue;
            }
            let Some(command) = entry
                .get("input")
                .and_then(|i| i.get("command"))
                .and_then(JsonValue::as_str)
            else {
                continue;
            };
            let first = match entry.get("id").and_then(JsonValue::as_str) {
                Some(id) => seen.insert((id.to_owned(), command.to_owned())),
                None => true,
            };
            if first {
                out.push(command.to_owned());
            }
        }
    }
    out
}

/// The row text for a command that matches a pattern or contains a gate, or
/// `None` when it does neither. A gate is found in the whitespace-collapsed
/// command, so a long gate-matched command is windowed over that form. With
/// `exempt`, a match whose text from its start is a [`worker_run`] is skipped.
fn matched(
    command: &str,
    regexes: &[Regex],
    gates: &[String],
    exempt: Option<&GatesConfig>,
) -> Option<String> {
    let kept = |text: &str, start: usize| exempt.is_none_or(|c| !worker_run(&text[start..], c));
    if let Some(m) = regexes
        .iter()
        .flat_map(|re| re.find_iter(command))
        .filter(|m| kept(command, m.start()))
        .min_by_key(|m| m.start())
    {
        return Some(window(command, m.start(), m.end()));
    }
    let collapsed = collapse(command);
    let (start, end) = gates
        .iter()
        .flat_map(|g| {
            collapsed
                .match_indices(g.as_str())
                .map(|(s, _)| (s, s + g.len()))
        })
        .filter(|&(s, _)| kept(&collapsed, s))
        .min_by_key(|&(s, _)| s)?;
    if command.chars().count() <= COMMAND_CAP {
        return Some(command.to_owned());
    }
    Some(window(&collapsed, start, end))
}

/// `text` whole when it fits `COMMAND_CAP` characters; otherwise a window of
/// that many characters around the match at byte offsets `start..end`, each
/// cut end marked `...`, so a match at the tail of a long command survives.
pub(crate) fn window(text: &str, start: usize, end: usize) -> String {
    let total = text.chars().count();
    if total <= COMMAND_CAP {
        return text.to_owned();
    }
    let match_start = text[..start].chars().count();
    let match_len = text[start..end].chars().count();
    let before = COMMAND_CAP.saturating_sub(match_len) / 2;
    let from = match_start.saturating_sub(before).min(total - COMMAND_CAP);
    let mut out = String::new();
    if from > 0 {
        out.push_str("...");
    }
    out.extend(text.chars().skip(from).take(COMMAND_CAP));
    if from + COMMAND_CAP < total {
        out.push_str("...");
    }
    out
}

fn collapse(command: &str) -> String {
    command.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The ref an override names a row by: `<agent>:` and the first 8 hex of the
/// SHA-256 of the command with its whitespace runs collapsed, so a command
/// copied with different spacing keeps its ref.
pub(crate) fn short_ref(agent: &str, command: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = crate::integrity::hex_lower(&Sha256::digest(collapse(command).as_bytes()));
    format!("{agent}:{}", &digest[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flagged(command: &str) -> bool {
        compile(&[]).unwrap().iter().any(|re| re.is_match(command))
    }

    #[test]
    fn default_patterns_flag_gate_owned_runs() {
        for command in [
            "cargo test --manifest-path tomlctl/Cargo.toml",
            "CARGO_INCREMENTAL=0 cargo build",
            "cargo nextest run -E 'test(x)'",
            "cargo +nightly test",
            "bun test",
            "cd web && bun run build",
            "npm test -- --watch=false",
            "pnpm exec vitest run",
            "docker build -t app .",
            "docker compose build",
            "go test ./...",
            "dotnet build",
            "python -m pytest",
            "bun -e \"await import('./scripts/preview-deploy.ts')\"",
            "node --eval \"require('./scripts/x.js')\"",
            "taskkill //F //IM workerd.exe",
            "taskkill.exe /f /im node.exe /t",
            "pkill -f vite",
            "killall node",
            "Stop-Process -Name workerd -Force",
            "Get-Process node | Stop-Process",
        ] {
            assert!(flagged(command), "{command}");
        }
    }

    #[test]
    fn default_patterns_pass_narrow_checks_and_reading() {
        for command in [
            "cargo clippy --manifest-path tomlctl/Cargo.toml",
            "bun run type-check",
            "rg -n foo src",
            "grep -rn foo node_modules/pkg",
            "grep --include=*.rs foo file",
            "rustfmt --edition 2024 --check src/a.rs",
            "bun run scripts/x.ts",
            "bun -e \"console.log(1)\"",
            "rg -n foo scripts/",
            "taskkill /T /PID 123",
            "taskkill //F //PID 4567",
            "kill 4567",
            "Stop-Process -Id 4567",
        ] {
            assert!(!flagged(command), "{command}");
        }
    }

    fn shown(command: &str, gates: &[&str]) -> Option<String> {
        let gates: Vec<String> = gates.iter().map(|g| collapse(g)).collect();
        matched(command, &compile(&[]).unwrap(), &gates, None)
    }

    #[test]
    fn a_narrowed_run_names_tests_and_a_whole_or_excluding_one_does_not() {
        let config = GatesConfig::default();
        for command in [
            "cargo nextest run -E 'test(/^a::/)'",
            "cargo nextest run '-Etest(x)'",
            "cargo test --lib -- plan::target",
            "npx vitest run src/a.test.ts",
            "bun test -t adds",
            "pytest tests/a.py",
            "python -m pytest -k 'a or b'",
            "dotnet test --filter FullyQualifiedName~A",
            "tomlctl plan task-check --slug s --task 3",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "cargo nextest run -E 'package(tomlctl)'",
            "cargo test --lib -- --skip x",
            "cargo test --test it",
            "npx vitest run --shard 1/2",
            "pytest tests -m unit",
            "dotnet test --filter-not-class A",
            "tomlctl plan check --slug s",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn time_prefix_and_other_wrappers_are_dropped_before_judging() {
        let config = GatesConfig::default();
        for command in [
            "time bunx vitest --run src/a.test.ts",
            "time -p bunx vitest --run src/a.test.ts",
            "timeout 300 bunx vitest --run src/a.test.ts",
            "timeout -k 5 300 cargo nextest run -E 'test(x)'",
            "nice -n 10 pytest tests/a.py",
            "env -i CI=1 bun test -t adds",
            "CI=1 time timeout 60 npx vitest run src/a.test.ts",
            "cd web && time npx vitest run src/a.test.ts",
            "/usr/bin/time tomlctl plan task-check --slug s --task 3",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "time bunx vitest --run",
            "timeout 300 cargo nextest run",
            "nice cargo build",
            "env CI=1 dotnet test",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
        assert_eq!(
            without_wrappers("cd web &&  time timeout -s KILL 5 X='a b' npm test"),
            "cd web && X='a b' npm test"
        );
    }

    #[test]
    fn single_project_build_is_a_compile_check_and_a_solution_build_is_not() {
        let config = GatesConfig::default();
        for command in [
            "dotnet build src/App/App.csproj",
            "dotnet build -c Release src/Lib/Lib.FSPROJ --no-restore",
            "time dotnet build App.csproj 2>&1 | tail -5",
        ] {
            assert!(flagged(command), "{command}");
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "dotnet build",
            "dotnet build App.sln",
            "dotnet build App.slnx",
            "dotnet build src/App",
            "dotnet build -c Release",
            "dotnet test src/App/App.csproj",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn a_cheap_tier_run_is_a_worker_check_unless_a_default_pattern_matches_it() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".claude")).unwrap();
        fs::write(
            dir.path().join(gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run check'\ntier = \"cheap\"\n\n\
             [[gate]]\nmatch = '^dotnet build'\ntier = \"cheap\"\n",
        )
        .unwrap();
        let config = load_config(dir.path()).unwrap();
        for command in [
            "bun run check",
            "time bun run check 2>&1 | tail",
            "cargo clippy --manifest-path a/Cargo.toml",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in ["dotnet build App.sln", "bun run lint"] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn git_index_breach_patterns_flag_index_changes_only() {
        for command in [
            "git rm src/old.rs",
            "git rm --cached a.txt",
            "git add -A",
            "git -C sub add .",
            "git mv a.rs b.rs",
            "git stage a.rs",
            "git restore --staged a.rs",
            "git restore -S a.rs",
            "git commit -am x",
            "git --no-pager add .",
            "git stash",
        ] {
            assert!(flagged(command), "{command}");
        }
        for command in [
            "git status --porcelain",
            "git diff -- a.rs",
            "git log --oneline",
            "git restore a.rs",
            "git show HEAD:a.rs",
            "git rev-parse --show-toplevel",
        ] {
            assert!(!flagged(command), "{command}");
        }
    }

    #[test]
    fn a_shell_is_named_by_any_word_but_a_redirection_target() {
        for line in [
            "bash <<EOF",
            "bash<<EOF",
            "(bash <<EOF",
            "{ bash <<EOF",
            "if x; then bash <<EOF",
            "while ! sh <<EOF",
            "exec -a x bash <<EOF",
            "sudo -u build --login /bin/bash -s <<EOF",
            "out=$(bash <<EOF",
            "out=`sh <<EOF",
            "X=1 env -i nohup zsh <<EOF",
            "docker exec -i c sh <<EOF",
            "ssh host 'bash -s' <<EOF",
            "cat <<EOF | sudo sh",
            "cat <<EOF > >(bash)",
            "C:\\tools\\pwsh.exe <<EOF",
        ] {
            assert!(names_shell(line), "{line}");
        }
        for line in [
            "cat > run.sh <<EOF",
            "cat > hooks/bash <<'EOF'",
            "cat <<'bash' >> n.md",
            "cat <<-sh 2>&1",
            "tee bash.md <<EOF",
            "git commit -F - <<EOF",
        ] {
            assert!(!names_shell(line), "{line}");
        }
    }

    #[test]
    fn window_counts_characters() {
        let long = format!(
            "{} cargo test {}",
            "é".repeat(COMMAND_CAP),
            "é".repeat(COMMAND_CAP)
        );
        let row = shown(&long, &[]).unwrap();
        let inner = row
            .strip_prefix("...")
            .unwrap()
            .strip_suffix("...")
            .unwrap();
        assert_eq!(inner.chars().count(), COMMAND_CAP);
        assert!(inner.contains("cargo test"), "{row}");
    }

    #[test]
    fn short_command_is_whole() {
        let command = "cd a  &&  cargo test";
        assert_eq!(shown(command, &[]).unwrap(), command);
        assert_eq!(shown(command, &["cd a && cargo"]).unwrap(), command);
        assert_eq!(shown("rg foo", &[]), None);
    }

    #[test]
    fn long_command_keeps_a_match_at_its_tail() {
        let command = format!(
            "{} && cargo nextest run -E 'test(x)'",
            "x".repeat(COMMAND_CAP * 2)
        );
        let row = shown(&command, &[]).unwrap();
        assert!(row.starts_with("..."), "{row}");
        assert!(!row.ends_with("..."), "{row}");
        assert!(row.ends_with("cargo nextest run -E 'test(x)'"), "{row}");
        assert_eq!(row.chars().count(), COMMAND_CAP + 3);
    }

    #[test]
    fn long_command_keeps_a_match_at_its_head() {
        let command = format!("cargo build && {}", "x".repeat(COMMAND_CAP * 2));
        let row = shown(&command, &[]).unwrap();
        assert!(row.starts_with("cargo build"), "{row}");
        assert!(row.ends_with("..."), "{row}");
    }

    #[test]
    fn long_command_windows_a_gate_match() {
        let command = format!("{}  &&  bash  scripts/gate.sh", "x".repeat(COMMAND_CAP * 2));
        let row = shown(&command, &["bash scripts/gate.sh"]).unwrap();
        assert!(row.starts_with("..."), "{row}");
        assert!(row.ends_with("&& bash scripts/gate.sh"), "{row}");
    }

    #[test]
    fn audit_ref_is_the_agent_and_8_hex_of_the_collapsed_command() {
        let id = short_ref("agent-a1", "cargo  build\n-p a");
        assert_eq!(id, short_ref("agent-a1", "cargo build -p a"));
        let (agent, hex) = id.split_once(':').expect("a colon");
        assert_eq!(agent, "agent-a1");
        assert_eq!(hex.len(), 8);
        assert!(
            hex.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
        assert_ne!(id, short_ref("agent-b2", "cargo build -p a"));
        assert_ne!(id, short_ref("agent-a1", "cargo build -p b"));
    }
}
