//! Format, lint and type-check tools: commands that run no test, known by
//! their words, of tier cheap and with no runner.

use super::{Command, Recognised, flag_value, normal_dir};
use crate::gates_config::Tier;

/// Tools named by one word.
const TOOLS: &[&str] = &[
    "rustfmt",
    "oxfmt",
    "oxlint",
    "eslint",
    "prettier",
    "biome",
    "tsc",
    "svelte-check",
    "ruff",
    "black",
    "mypy",
];

/// cargo subcommands that are cheap tools, with whether each takes cargo's
/// build lock.
const CARGO_TOOLS: &[(&str, bool)] = &[("fmt", false), ("clippy", true), ("check", true)];

/// Launchers that run the tool named by their next word, with how many words
/// each takes.
const LAUNCHERS: &[&[&str]] = &[
    &["npx"],
    &["bunx"],
    &["pnpx"],
    &["uvx"],
    &["pnpm", "exec"],
    &["pnpm", "dlx"],
    &["yarn", "exec"],
    &["yarn", "dlx"],
    &["bun", "x"],
    &["uv", "run"],
    &["poetry", "run"],
    &["pipx", "run"],
    &["python", "-m"],
    &["python3", "-m"],
    &["pnpm"],
    &["yarn"],
];

/// Flags taking a value whose value is not a path the tool reads.
const VALUED: &[&str] = &[
    "--manifest-path",
    "-p",
    "--package",
    "--cwd",
    "--config",
    "-c",
];

fn tool_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    base.strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".cmd"))
        .unwrap_or(base)
}

/// The tool's own words, less a launcher and any of the launcher's flags.
fn tool_words(words: &[String]) -> &[String] {
    for launcher in LAUNCHERS {
        if words.len() > launcher.len() && words.iter().zip(launcher.iter()).all(|(w, l)| w == l) {
            let rest = &words[launcher.len()..];
            let skip = rest.iter().take_while(|w| w.starts_with('-')).count();
            let rest = &rest[skip..];
            if is_tool(rest) {
                return rest;
            }
        }
    }
    words
}

fn is_tool(words: &[String]) -> bool {
    let Some(first) = words.first() else {
        return false;
    };
    let name = tool_name(first);
    TOOLS.contains(&name) || cargo_tool(words).is_some() || dotnet_format(words)
}

/// The cargo subcommand a command runs when it is a cheap tool, and whether
/// it takes the build lock.
fn cargo_tool(words: &[String]) -> Option<bool> {
    if tool_name(words.first()?) != "cargo" {
        return None;
    }
    let sub = words.iter().skip(1).find(|w| !w.starts_with('+'))?.as_str();
    CARGO_TOOLS
        .iter()
        .find(|(name, _)| *name == sub)
        .map(|(_, locks)| *locks)
}

fn dotnet_format(words: &[String]) -> bool {
    matches!(words, [dotnet, format, ..] if tool_name(dotnet) == "dotnet" && format == "format")
}

pub(super) fn recognise(command: &Command) -> Option<Recognised> {
    let words = tool_words(&command.words);
    if !is_tool(words) {
        return None;
    }
    let mut recognised = Recognised::new(None, Tier::Cheap, command);
    recognised.parallel_safe = !cargo_tool(words).unwrap_or(false);
    let scope = &mut recognised.scope;
    scope.manifest_path = flag_value(words, "--manifest-path").map(normal_dir);
    scope.cwd = flag_value(words, "--cwd").map(normal_dir);
    let mut packages: Vec<String> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    let mut iter = words.iter().skip(1);
    while let Some(word) = iter.next() {
        if VALUED.contains(&word.as_str()) {
            let value = iter.next();
            if matches!(word.as_str(), "-p" | "--package") {
                packages.extend(value.cloned());
            }
        } else if let Some(value) = word.strip_prefix("--package=") {
            packages.push(value.to_string());
        } else if !word.starts_with('-') && (word.contains('/') || word.contains('.')) {
            paths.push(word.clone());
        }
    }
    packages.sort();
    packages.dedup();
    scope.packages = packages;
    scope.paths = paths;
    Some(recognised)
}

#[cfg(test)]
mod tests {
    use crate::gate::runner::recognise;
    use crate::gates_config::{GatesConfig, Tier};

    fn cheap(command: &str) -> Option<(bool, Vec<String>)> {
        let recognised = recognise(command, &GatesConfig::default())?;
        assert_eq!(recognised.tier, Tier::Cheap, "{command}");
        assert_eq!(recognised.runner, None, "{command}");
        assert!(recognised.selection.is_none(), "{command}");
        assert!(!recognised.stops_early, "{command}");
        Some((recognised.parallel_safe, recognised.scope.paths))
    }

    #[test]
    fn every_listed_tool_is_cheap() {
        for command in [
            "cargo fmt --manifest-path tomlctl/Cargo.toml -- --check",
            "rustfmt --edition 2024 --check src/a.rs",
            "cargo clippy --workspace --locked",
            "cargo check",
            "bunx oxfmt --check .",
            "npx --yes oxlint src",
            "eslint .",
            "pnpm exec prettier --check web",
            "biome check",
            "./node_modules/.bin/tsc --noEmit",
            "bun x svelte-check",
            "ruff check src",
            "uv run black --check .",
            "python -m mypy pkg",
            "dotnet format --verify-no-changes",
        ] {
            assert!(cheap(command).is_some(), "{command}");
        }
    }

    #[test]
    fn cargo_clippy_and_check_take_the_build_lock() {
        assert_eq!(cheap("cargo clippy").map(|c| c.0), Some(false));
        assert_eq!(cheap("cargo +nightly check").map(|c| c.0), Some(false));
        assert_eq!(cheap("cargo fmt -- --check").map(|c| c.0), Some(true));
        assert_eq!(cheap("eslint src").map(|c| c.0), Some(true));
    }

    #[test]
    fn a_cheap_tool_keeps_its_scope() {
        let recognised = recognise(
            "cd web && bunx oxfmt --check src/a.ts lib",
            &GatesConfig::default(),
        )
        .unwrap();
        assert_eq!(recognised.scope.cd.as_deref(), Some("web"));
        assert_eq!(recognised.scope.paths, ["src/a.ts"]);
        let clippy = recognise(
            "cargo clippy --manifest-path ./tomlctl/Cargo.toml -p tomlctl",
            &GatesConfig::default(),
        )
        .unwrap();
        assert_eq!(
            clippy.scope.manifest_path.as_deref(),
            Some("tomlctl/Cargo.toml")
        );
        assert_eq!(clippy.scope.packages, ["tomlctl"]);
    }

    #[test]
    fn other_commands_are_not_cheap_tools() {
        for command in [
            "cargo build",
            "bun run lint",
            "npm run test",
            "dotnet build",
        ] {
            assert!(cheap(command).is_none(), "{command}");
        }
    }
}
