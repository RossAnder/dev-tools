//! Where an `agents.toml` row's transcript lives on this machine.
//!
//! A row stores its transcript relative to the harness's own transcript
//! directory, with `/` separators, so the store holds no machine-local path:
//!
//! - a Claude Code row stores `<session_id>/subagents/[workflows/<run>/]agent-<id>.jsonl`,
//!   relative to the session's `~/.claude/projects/<project>/` directory;
//! - a Codex row stores its rollout relative to `$CODEX_HOME` (default
//!   `~/.codex`), as `sessions/YYYY/MM/DD/rollout-….jsonl`.
//!
//! A Claude session is stored relative only when it sits under the default
//! `~/.claude/projects`, which `CLAUDE_CONFIG_DIR` does not move, so a reader
//! whose config dir differs from the writer's still finds it. A session under
//! any other config dir is stored absolute, as a Codex rollout outside the
//! recording process's Codex home is. An absolute stored value, from either
//! rule or from a row written before the relative form, is used as is.
//! [`TranscriptResolver`] is the one place a stored value becomes a path; the
//! reap, the idle event and glimpse all read through it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The Claude config directory from its inputs: `CLAUDE_CONFIG_DIR` when set
/// and non-empty, else `USERPROFILE`, then `HOME`, joined with `.claude`.
/// Pure over its inputs because `std::env::set_var` is `unsafe` in edition
/// 2024. A set-but-empty `USERPROFILE` still wins over `HOME`, as glimpse and
/// the status line resolve it.
pub fn claude_dir_from(
    config: Option<&str>,
    user_profile: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    if let Some(dir) = config.filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    Some(PathBuf::from(user_profile.or(home)?).join(".claude"))
}

/// The Codex home from its inputs, in Codex's own order: `CODEX_HOME`, then
/// `.codex` under `USERPROFILE`, then under `HOME`. Unlike
/// [`claude_dir_from`], an empty value of any of them counts as unset.
pub fn codex_home_from(
    codex_home: Option<&str>,
    user_profile: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    let set = |v: Option<&str>| v.filter(|v| !v.is_empty()).map(PathBuf::from);
    set(codex_home).or_else(|| Some(set(user_profile).or_else(|| set(home))?.join(".codex")))
}

/// The Codex home this process sees.
fn codex_home() -> Option<PathBuf> {
    let var =
        |name: &str| crate::invocation::env_var_os(name).and_then(|value| value.into_string().ok());
    codex_home_from(
        var("CODEX_HOME").as_deref(),
        var("USERPROFILE").as_deref(),
        var("HOME").as_deref(),
    )
}

/// The name Claude Code gives a launch directory under `projects/`: every
/// UTF-16 unit outside `[A-Za-z0-9]` becomes `-`. Claude Code also cuts a
/// name past 200 units and appends a hash, which this does not reproduce, so
/// the name is only a first guess and the session-id scan is the authority.
pub fn encode_project_dir(root: &Path) -> String {
    root.to_string_lossy()
        .encode_utf16()
        .map(|unit| match char::from_u32(u32::from(unit)) {
            Some(c) if c.is_ascii_alphanumeric() => c,
            _ => '-',
        })
        .collect()
}

/// `path` relative to `base` with `/` separators, for the store. Both are
/// canonicalised first; a path outside `base`, or one that cannot be
/// canonicalised, gives `None`.
pub(crate) fn relative_to(base: &Path, path: &Path) -> Option<String> {
    let base = std::fs::canonicalize(base).ok()?;
    let path = std::fs::canonicalize(path).ok()?;
    let rest = path.strip_prefix(&base).ok()?;
    let parts: Vec<String> = rest
        .components()
        .map(|part| part.as_os_str().to_str().map(str::to_string))
        .collect::<Option<_>>()?;
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// The stored form of a transcript at `path` under `base`: relative when it
/// sits under `base`, else its absolute path as before.
pub(crate) fn stored_form(base: Option<&Path>, path: &Path) -> String {
    base.and_then(|base| relative_to(base, path))
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// The stored form of a Claude transcript at `path` whose session directory
/// sits in `session_root`: relative to `session_root` only when that is a
/// project directory directly under `<default_claude_dir>/projects`, else
/// absolute.
pub(crate) fn claude_stored_form(
    default_claude_dir: Option<&Path>,
    session_root: &Path,
    path: &Path,
) -> String {
    let under_default = default_claude_dir
        .and_then(|dir| relative_to(&dir.join("projects"), session_root))
        .is_some_and(|rest| !rest.contains('/'));
    stored_form(under_default.then_some(session_root), path)
}

/// Whether a stored value is an absolute path from before the relative form:
/// absolute on this platform, rooted at `/` or `\`, or carrying a drive letter.
fn is_absolute(stored: &str) -> bool {
    let bytes = stored.as_bytes();
    Path::new(stored).is_absolute()
        || stored.starts_with('/')
        || stored.starts_with('\\')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

/// The `/`-separated parts of a relative stored value, or `None` when any part
/// is empty, `.`, `..` or carries a separator or drive colon, so a stored
/// value can never climb out of the directory it is joined to.
fn parts(stored: &str) -> Option<Vec<&str>> {
    let parts: Vec<&str> = stored.split('/').collect();
    parts
        .iter()
        .all(|part| {
            !part.is_empty() && *part != "." && *part != ".." && !part.contains(['\\', ':'])
        })
        .then_some(parts)
}

fn join(base: &Path, parts: &[&str]) -> PathBuf {
    parts
        .iter()
        .fold(base.to_path_buf(), |path, part| path.join(part))
}

/// The directories a stored transcript path is relative to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TranscriptHomes {
    /// The Claude config directory, holding `projects/`.
    pub claude_dir: Option<PathBuf>,
    /// The default Claude config directory, `.claude` under the home
    /// directory with `CLAUDE_CONFIG_DIR` ignored: the one a relative Claude
    /// row is written against, and the first one it is looked up under.
    pub default_claude_dir: Option<PathBuf>,
    /// The Codex home, holding `sessions/`.
    pub codex_home: Option<PathBuf>,
}

impl TranscriptHomes {
    /// The homes this process sees: the Claude config directory tomlctl
    /// resolves everywhere else, the default one, and the Codex home.
    pub fn from_env() -> Self {
        let var = |name: &str| {
            crate::invocation::env_var_os(name).and_then(|value| value.into_string().ok())
        };
        Self {
            claude_dir: crate::review::catalogue::claude_dir(),
            default_claude_dir: claude_dir_from(
                None,
                var("USERPROFILE").as_deref(),
                var("HOME").as_deref(),
            ),
            codex_home: codex_home(),
        }
    }
}

/// Turns a stored `transcript_path` into a path on this machine. Holds a
/// per-session cache of the project directory a scan found, so one resolver
/// reused across rows scans `projects/` at most once per session.
#[derive(Debug, Default)]
pub struct TranscriptResolver {
    homes: TranscriptHomes,
    repo_root: Option<PathBuf>,
    sessions: Mutex<HashMap<String, PathBuf>>,
}

impl TranscriptResolver {
    /// A resolver over `homes`, guessing the project directory from
    /// `repo_root` before it scans.
    pub fn new(homes: TranscriptHomes, repo_root: Option<PathBuf>) -> Self {
        Self {
            homes,
            repo_root,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    /// A resolver over [`TranscriptHomes::from_env`].
    pub fn from_env(repo_root: Option<&Path>) -> Self {
        Self::new(
            TranscriptHomes::from_env(),
            repo_root.map(Path::to_path_buf),
        )
    }

    /// The path `stored` names for a row of `harness` (the store's vocabulary:
    /// `codex` resolves against the Codex home, anything else against the
    /// Claude config directory). An absolute value is returned as is, without
    /// touching the disk. A relative one resolves only to a file that exists;
    /// an empty, malformed or missing one gives `None`.
    pub fn resolve(&self, harness: &str, stored: &str) -> Option<PathBuf> {
        if stored.is_empty() {
            return None;
        }
        if is_absolute(stored) {
            return Some(PathBuf::from(stored));
        }
        let parts = parts(stored)?;
        if harness == "codex" {
            let path = join(self.homes.codex_home.as_deref()?, &parts);
            return path.is_file().then_some(path);
        }
        self.resolve_claude(&parts)
    }

    /// A Claude Code path, whose first part is its session id: under the
    /// project directory the repo root encodes to, then under the one a
    /// previous lookup found for the session, then under any project
    /// directory holding the session's directory. Each step tries the default
    /// config directory's `projects/` first, then this process's, which holds
    /// a row stored relative before only the default dir's were.
    fn resolve_claude(&self, parts: &[&str]) -> Option<PathBuf> {
        let mut bases: Vec<PathBuf> = Vec::new();
        for dir in [&self.homes.default_claude_dir, &self.homes.claude_dir]
            .into_iter()
            .flatten()
        {
            let projects = dir.join("projects");
            if !bases.contains(&projects) {
                bases.push(projects);
            }
        }
        let session = parts.first()?;
        if let Some(root) = &self.repo_root {
            let encoded = encode_project_dir(root);
            for projects in &bases {
                let path = join(&projects.join(&encoded), parts);
                if path.is_file() {
                    return Some(path);
                }
            }
        }
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(project) = sessions.get(*session) {
            let path = join(project, parts);
            if path.is_file() {
                return Some(path);
            }
        }
        let (project, path) = bases
            .iter()
            .filter_map(|projects| std::fs::read_dir(projects).ok())
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|project| project.join(session).is_dir())
            .map(|project| {
                let path = join(&project, parts);
                (project, path)
            })
            .find(|(_, path)| path.is_file())?;
        sessions.insert((*session).to_string(), project);
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_dir_prefers_claude_config_dir() {
        assert_eq!(
            claude_dir_from(Some("/cfg"), Some("/up"), Some("/h")),
            Some(PathBuf::from("/cfg"))
        );
        assert_eq!(
            claude_dir_from(Some(""), Some("/up"), Some("/h")),
            Some(PathBuf::from("/up").join(".claude"))
        );
        assert_eq!(
            claude_dir_from(None, Some(""), Some("/h")),
            Some(PathBuf::from("").join(".claude"))
        );
        assert_eq!(
            claude_dir_from(None, None, Some("/h")),
            Some(PathBuf::from("/h").join(".claude"))
        );
        assert_eq!(claude_dir_from(None, None, None), None);
    }

    #[test]
    fn codex_home_prefers_codex_home_and_treats_empty_as_unset() {
        assert_eq!(
            codex_home_from(Some("/cx"), Some("/up"), Some("/h")),
            Some(PathBuf::from("/cx"))
        );
        assert_eq!(
            codex_home_from(Some(""), Some(""), Some("/h")),
            Some(PathBuf::from("/h").join(".codex"))
        );
        assert_eq!(
            codex_home_from(None, Some("/up"), Some("/h")),
            Some(PathBuf::from("/up").join(".codex"))
        );
        assert_eq!(codex_home_from(None, Some(""), None), None);
    }

    #[test]
    fn a_project_dir_name_replaces_every_non_alphanumeric_with_a_dash() {
        assert_eq!(
            encode_project_dir(Path::new("/home/u/Dev/dev_tools.x")),
            "-home-u-Dev-dev-tools-x"
        );
        // One dash per UTF-16 unit: a character outside the BMP takes two.
        assert_eq!(encode_project_dir(Path::new("/a/é🙂")), "-a----");
    }

    /// A Claude config dir holding `projects/<project>/<session>/subagents/<file>`.
    fn claude_tree(project: &str, session: &str, file: &str) -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp
            .path()
            .join("projects")
            .join(project)
            .join(session)
            .join("subagents")
            .join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(&path, "").expect("transcript");
        (tmp, path)
    }

    fn claude_homes(dir: &Path) -> TranscriptHomes {
        TranscriptHomes {
            claude_dir: Some(dir.to_path_buf()),
            default_claude_dir: None,
            codex_home: None,
        }
    }

    #[test]
    fn a_session_under_the_default_config_dir_is_stored_relative() {
        let (default_dir, path) = claude_tree("-work-repo", "s1", "agent-a1.jsonl");
        let session_root = default_dir.path().join("projects").join("-work-repo");
        let stored = claude_stored_form(Some(default_dir.path()), &session_root, &path);
        assert_eq!(stored, "s1/subagents/agent-a1.jsonl");
        // A reader whose CLAUDE_CONFIG_DIR names another account still finds it.
        let other = tempfile::tempdir().expect("other config dir");
        let homes = TranscriptHomes {
            claude_dir: Some(other.path().to_path_buf()),
            default_claude_dir: Some(default_dir.path().to_path_buf()),
            codex_home: None,
        };
        let resolver = TranscriptResolver::new(homes, Some(PathBuf::from("/elsewhere")));
        assert_eq!(resolver.resolve("claude-code", &stored), Some(path));
    }

    #[test]
    fn a_session_under_another_config_dir_is_stored_absolute() {
        let (config_dir, path) = claude_tree("-work-repo", "s1", "agent-a1.jsonl");
        let session_root = config_dir.path().join("projects").join("-work-repo");
        let default_dir = tempfile::tempdir().expect("default config dir");
        let stored = claude_stored_form(Some(default_dir.path()), &session_root, &path);
        assert_eq!(stored, path.to_string_lossy());
        assert_eq!(
            claude_stored_form(None, &session_root, &path),
            path.to_string_lossy()
        );
        // A reader without the writer's CLAUDE_CONFIG_DIR resolves it as is.
        let resolver = TranscriptResolver::new(claude_homes(default_dir.path()), None);
        assert_eq!(resolver.resolve("claude-code", &stored), Some(path));
    }

    #[test]
    fn a_session_root_nested_below_a_project_dir_is_stored_absolute() {
        let (default_dir, path) = claude_tree("p", "s1", "agent-a1.jsonl");
        let nested = default_dir.path().join("projects").join("p").join("s1");
        assert_eq!(
            claude_stored_form(Some(default_dir.path()), &nested, &path),
            path.to_string_lossy()
        );
    }

    #[test]
    fn a_relative_row_from_before_the_default_rule_resolves_under_the_config_dir() {
        let (config_dir, path) = claude_tree("-p", "s1", "agent-a1.jsonl");
        let default_dir = tempfile::tempdir().expect("default config dir");
        let homes = TranscriptHomes {
            claude_dir: Some(config_dir.path().to_path_buf()),
            default_claude_dir: Some(default_dir.path().to_path_buf()),
            codex_home: None,
        };
        let resolver = TranscriptResolver::new(homes, None);
        assert_eq!(
            resolver.resolve("claude-code", "s1/subagents/agent-a1.jsonl"),
            Some(path)
        );
    }

    #[test]
    fn a_relative_path_resolves_under_the_encoded_project_dir() {
        let root = Path::new("/work/my repo");
        let (tmp, path) = claude_tree(&encode_project_dir(root), "s1", "agent-a1.jsonl");
        let resolver = TranscriptResolver::new(claude_homes(tmp.path()), Some(root.into()));
        assert_eq!(
            resolver.resolve("claude-code", "s1/subagents/agent-a1.jsonl"),
            Some(path)
        );
        assert_eq!(
            resolver.resolve("claude-code", "s1/subagents/agent-a2.jsonl"),
            None
        );
    }

    #[test]
    fn a_relative_path_resolves_by_scanning_for_its_session() {
        // The project dir was named for another spelling of the repo path.
        let (tmp, path) = claude_tree("-home-u-dev-dev-tools", "s1", "agent-a1.jsonl");
        std::fs::create_dir_all(tmp.path().join("projects").join("-other").join("s2"))
            .expect("other project");
        let resolver = TranscriptResolver::new(
            claude_homes(tmp.path()),
            Some(PathBuf::from("/home/u/Dev/dev-tools")),
        );
        assert_eq!(
            resolver.resolve("claude-code", "s1/subagents/agent-a1.jsonl"),
            Some(path.clone())
        );
        // The hit is cached: a second agent of the session needs no scan.
        let second = path.with_file_name("agent-a2.jsonl");
        std::fs::write(&second, "").expect("second transcript");
        assert_eq!(
            resolver.resolve("manual", "s1/subagents/agent-a2.jsonl"),
            Some(second)
        );
        assert_eq!(
            resolver.resolve("claude-code", "s9/subagents/agent-a1.jsonl"),
            None
        );
    }

    #[test]
    fn an_absolute_path_passes_through_untouched() {
        let resolver = TranscriptResolver::new(TranscriptHomes::default(), None);
        for stored in [
            "/home/u/.claude/projects/p/s1/subagents/agent-a1.jsonl",
            "C:/Users/u/.claude/projects/p/s1/subagents/agent-a1.jsonl",
            "\\\\server\\share\\agent-a1.jsonl",
        ] {
            assert_eq!(
                resolver.resolve("claude-code", stored),
                Some(PathBuf::from(stored))
            );
            assert_eq!(
                resolver.resolve("codex", stored),
                Some(PathBuf::from(stored))
            );
        }
    }

    #[test]
    fn an_empty_or_climbing_relative_path_resolves_to_nothing() {
        let (tmp, _) = claude_tree("p", "s1", "agent-a1.jsonl");
        std::fs::write(
            tmp.path().join("projects").join("p").join("escape.jsonl"),
            "",
        )
        .expect("escape target");
        let resolver = TranscriptResolver::new(claude_homes(tmp.path()), None);
        for stored in [
            "",
            "s1/../escape.jsonl",
            "s1//subagents/agent-a1.jsonl",
            "./s1/subagents/agent-a1.jsonl",
            "s1\\..\\escape.jsonl",
        ] {
            assert_eq!(resolver.resolve("claude-code", stored), None, "{stored}");
        }
        let unset = TranscriptResolver::new(TranscriptHomes::default(), None);
        assert_eq!(
            unset.resolve("claude-code", "s1/subagents/agent-a1.jsonl"),
            None
        );
    }

    #[test]
    fn a_codex_path_resolves_against_the_codex_home() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let day = tmp
            .path()
            .join("sessions")
            .join("2026")
            .join("09")
            .join("29");
        std::fs::create_dir_all(&day).expect("day dir");
        let rollout = day.join("rollout-2026-09-29T10-00-00-t1.jsonl");
        std::fs::write(&rollout, "").expect("rollout");
        let homes = TranscriptHomes {
            claude_dir: None,
            default_claude_dir: None,
            codex_home: Some(tmp.path().to_path_buf()),
        };
        let stored = "sessions/2026/09/29/rollout-2026-09-29T10-00-00-t1.jsonl";
        assert_eq!(relative_to(tmp.path(), &rollout).as_deref(), Some(stored));
        let resolver = TranscriptResolver::new(homes, None);
        assert_eq!(
            resolver
                .resolve("codex", stored)
                .map(|p| std::fs::canonicalize(p).unwrap()),
            Some(std::fs::canonicalize(&rollout).unwrap())
        );
        assert_eq!(resolver.resolve("claude-code", stored), None);
    }

    #[test]
    fn a_path_outside_its_base_is_stored_absolute() {
        let base = tempfile::tempdir().expect("base");
        let elsewhere = tempfile::tempdir().expect("elsewhere");
        let file = elsewhere.path().join("agent-a1.jsonl");
        std::fs::write(&file, "").expect("file");
        assert_eq!(relative_to(base.path(), &file), None);
        assert_eq!(
            stored_form(Some(base.path()), &file),
            file.to_string_lossy()
        );
        assert_eq!(stored_form(None, &file), file.to_string_lossy());
    }
}
