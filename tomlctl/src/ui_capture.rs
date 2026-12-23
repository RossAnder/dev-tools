// The project's UI capture config. `plan check` and the review survey both read
// its `paths` here, so the two agree on which paths are UI paths.

use std::fs;
use std::path::Path;

use globset::{Glob, GlobBuilder, GlobMatcher, GlobSet, GlobSetBuilder};

use crate::errors::{ErrorKind, tagged_err};
use crate::io::parse_toml_reason;

pub(crate) const CONFIG: &str = ".claude/ui-capture.toml";

/// The config's `paths` globs under `root`, with a leading `./` trimmed and `*`
/// stopping at `/`. Empty with no config or no `paths`; `Err` names the problem
/// when the config cannot be read or its `paths` is not an array of globs.
pub(crate) fn load_paths(root: &Path) -> Result<GlobSet, String> {
    let table = load_table(root)?;
    let Some(raw) = table.get("paths") else {
        return Ok(GlobSet::empty());
    };
    let entries = raw
        .as_array()
        .ok_or_else(|| "`paths` must be an array of strings".to_string())?;
    let mut builder = GlobSetBuilder::new();
    for entry in entries {
        let text = entry
            .as_str()
            .ok_or_else(|| "`paths` must be an array of strings".to_string())?;
        let glob = path_glob(text).map_err(|e| format!("`paths` glob {text:?}: {e}"))?;
        builder.add(glob);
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
        .map(|entry| {
            let text = |key: &str| entry.get(key).and_then(|v| v.as_str()).ok_or_else(wrong);
            let (fixture, real) = (text("fixture")?, text("real")?);
            let glob =
                path_glob(fixture).map_err(|e| format!("`shapes` fixture {fixture:?}: {e}"))?;
            Ok(Shape {
                fixture: glob.compile_matcher(),
                real: real.to_string(),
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
    let wrong = || "`themes` must be an array of strings".to_string();
    let themes = match table.get("themes") {
        None => Vec::new(),
        Some(raw) => raw
            .as_array()
            .ok_or_else(wrong)?
            .iter()
            .map(|theme| theme.as_str().map(str::to_string).ok_or_else(wrong))
            .collect::<Result<_, _>>()?,
    };
    Ok(CaptureCommand {
        command: command
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string),
        themes,
    })
}

/// [`load_command`] for a verb that cannot go on without it: a config it cannot
/// read is refused by name.
pub(crate) fn command_or_refusal(root: &Path) -> anyhow::Result<CaptureCommand> {
    load_command(root).map_err(|reason| {
        let message = format!("{CONFIG}: {reason}");
        tagged_err(ErrorKind::Validation, None, message)
    })
}

/// The whole config, empty when there is none.
fn load_table(root: &Path) -> Result<toml::Table, String> {
    match fs::read_to_string(root.join(CONFIG)) {
        Ok(text) => parse_toml_reason(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn path_glob(text: &str) -> Result<Glob, globset::Error> {
    GlobBuilder::new(text.trim_start_matches("./"))
        .literal_separator(true)
        .build()
}
