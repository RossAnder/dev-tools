// The project's UI capture config. `plan check` and the review survey both read
// its `paths` here, so the two agree on which paths are UI paths.

use std::path::Path;

use globset::{GlobMatcher, GlobSet, GlobSetBuilder};

use crate::config_fields::{strings, text};
use crate::errors::refusal;
use crate::generated::path_glob;
use crate::io::read_optional_table;

pub(crate) const CONFIG: &str = ".claude/ui-capture.toml";

/// The config's `paths` globs under `root`, as [`path_glob`] reads them. Empty
/// with no config or no `paths`; `Err` names the problem when the config cannot
/// be read or its `paths` is not an array of globs.
pub(crate) fn load_paths(root: &Path) -> Result<GlobSet, String> {
    let mut builder = GlobSetBuilder::new();
    for glob in strings(&load_table(root)?, "paths", "")? {
        builder.add(path_glob(&glob).map_err(|e| format!("`paths` glob {glob:?}: {e}"))?);
    }
    builder.build().map_err(|e| format!("`paths`: {e}"))
}

/// One `[[shapes]]` entry: the fixtures standing in for one kind of real data.
pub(crate) struct Shape {
    /// Matches repo-relative paths.
    pub(crate) fixture: GlobMatcher,
    /// The repo-relative path of one sample of the real data.
    pub(crate) real: String,
}

/// The config's `[[shapes]]` under `root`, empty with no config or no `shapes`.
/// `Err` names the problem when the config cannot be read or an entry does not
/// hold a `fixture` glob and a `real` path.
pub(crate) fn load_shapes(root: &Path) -> Result<Vec<Shape>, String> {
    let table = load_table(root)?;
    let Some(raw) = table.get("shapes") else {
        return Ok(Vec::new());
    };
    let wrong =
        || "`shapes` must be an array of tables with a `fixture` and a `real` string".to_string();
    raw.as_array()
        .ok_or_else(wrong)?
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let entry = entry.as_table().ok_or_else(wrong)?;
            let who = format!("shapes[{index}]");
            let fixture = text(entry, "fixture", &who)?;
            let glob =
                path_glob(&fixture).map_err(|e| format!("{who}: `fixture` {fixture:?}: {e}"))?;
            Ok(Shape {
                fixture: glob.compile_matcher(),
                real: text(entry, "real", &who)?,
            })
        })
        .collect()
}

/// How the project captures its states.
#[derive(Default)]
pub(crate) struct CaptureCommand {
    /// Run through the shell from the repo root; `None` with no config or no
    /// `command`.
    pub(crate) command: Option<String>,
    /// The themes the command knows, the first being what it captures in when
    /// told no theme.
    themes: Vec<String>,
}

impl CaptureCommand {
    /// What a capture of state `name` in `theme` is called: the theme is part of
    /// the name only when it is one the command has to be told.
    pub(crate) fn captured_name(&self, name: &str, theme: &str) -> String {
        match self.themes.first() {
            Some(first) if !theme.is_empty() && first != theme => format!("{name}+{theme}"),
            _ => name.to_string(),
        }
    }
}

/// The config's `command` and `themes` under `root`. `Err` names the problem
/// when the config cannot be read or a key is not of its type.
pub(crate) fn load_command(root: &Path) -> Result<CaptureCommand, String> {
    let table = load_table(root)?;
    let command = match table.get("command") {
        None => None,
        Some(raw) => Some(
            raw.as_str()
                .ok_or_else(|| "`command` must be a string".to_string())?,
        ),
    };
    Ok(CaptureCommand {
        command: command
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string),
        themes: strings(&table, "themes", "")?,
    })
}

/// [`load_command`] for a verb that cannot go on without it: a config it cannot
/// read is refused by name.
pub(crate) fn command_or_refusal(root: &Path) -> anyhow::Result<CaptureCommand> {
    load_command(root).map_err(|reason| refusal(format!("{CONFIG}: {reason}")))
}

/// The whole config, empty when there is none.
fn load_table(root: &Path) -> Result<toml::Table, String> {
    read_optional_table(&root.join(CONFIG))
        .map(Option::unwrap_or_default)
        .map_err(|(_, reason)| reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ui_path_matches_in_any_case() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(
            root.join(CONFIG),
            "paths = [\"web/**\"]\n[[shapes]]\nfixture = \"web/*.json\"\nreal = \"real.json\"\n",
        )
        .unwrap();
        let paths = load_paths(root).unwrap();
        assert!(paths.is_match("web/App.vue") && paths.is_match("Web/App.vue"));
        assert!(!paths.is_match("api/App.vue"));
        assert!(load_shapes(root).unwrap()[0].fixture.is_match("Web/a.json"));
    }
}
