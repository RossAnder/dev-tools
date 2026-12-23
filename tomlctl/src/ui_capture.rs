// The project's UI capture config. `plan check` and the review survey both read
// its `paths` here, so the two agree on which paths are UI paths.

use std::fs;
use std::path::Path;

use globset::{Glob, GlobBuilder, GlobMatcher, GlobSet, GlobSetBuilder};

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
