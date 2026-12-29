//! Reading a text or a list of texts from a table of a TOML file written by
//! hand, and refusing a key it may not hold. Each value is trimmed, a blank one
//! is refused, and every error names its key after `who`, the entry the table
//! is; an empty `who` stands for the file itself and is left out.

use toml::{Table, Value};

/// `what`, said of `who`.
pub(crate) fn said_of(who: &str, what: &str) -> String {
    if who.is_empty() {
        what.to_string()
    } else {
        format!("{who}: {what}")
    }
}

/// Refuses the first key of `table` that `known` does not list.
pub(crate) fn known_keys(table: &Table, known: &[&str], who: &str) -> Result<(), String> {
    match table.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(said_of(who, &format!("unknown key `{key}`"))),
        None => Ok(()),
    }
}

/// The text of a required key.
pub(crate) fn text(table: &Table, key: &str, who: &str) -> Result<String, String> {
    optional_text(table, key, who)?.ok_or_else(|| said_of(who, &format!("`{key}` is missing")))
}

/// The text of `key`, `None` when it is absent.
pub(crate) fn optional_text(table: &Table, key: &str, who: &str) -> Result<Option<String>, String> {
    let Some(value) = table.get(key) else {
        return Ok(None);
    };
    match non_blank(value) {
        Some(text) => Ok(Some(text)),
        None => Err(said_of(who, &format!("`{key}` must be a non-blank string"))),
    }
}

/// The texts of an array, empty when `key` is absent.
pub(crate) fn strings(table: &Table, key: &str, who: &str) -> Result<Vec<String>, String> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|items| items.iter().map(non_blank).collect())
        .ok_or_else(|| {
            said_of(
                who,
                &format!("`{key}` must be an array of non-blank strings"),
            )
        })
}

fn non_blank(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    #[test]
    fn values_are_trimmed_and_errors_name_the_key_and_the_entry() {
        let table: Table = toml::from_str(
            "a = \" x \"\nblank = \" \"\nlist = [\" x \", \"y\"]\nmixed = [\"x\", 1]",
        )
        .unwrap();
        assert_eq!(text(&table, "a", "row").unwrap(), "x");
        assert_eq!(strings(&table, "list", "row").unwrap(), ["x", "y"]);
        assert!(strings(&table, "none", "row").unwrap().is_empty());
        assert_eq!(optional_text(&table, "none", "row").unwrap(), None);
        assert_eq!(
            text(&table, "none", "row").unwrap_err(),
            "row: `none` is missing"
        );
        assert_eq!(
            text(&table, "blank", "").unwrap_err(),
            "`blank` must be a non-blank string"
        );
        for key in ["a", "mixed"] {
            assert_eq!(
                strings(&table, key, "row").unwrap_err(),
                format!("row: `{key}` must be an array of non-blank strings")
            );
        }
    }

    #[test]
    fn an_unknown_key_is_named_after_its_entry() {
        let table: Table = toml::from_str("a = 1\nstray = 2").unwrap();
        assert_eq!(known_keys(&table, &["a", "stray"], "row"), Ok(()));
        for (who, message) in [
            ("row", "row: unknown key `stray`"),
            ("", "unknown key `stray`"),
        ] {
            assert_eq!(known_keys(&table, &["a"], who).unwrap_err(), message);
        }
    }

    #[test]
    fn a_blank_entry_is_refused_by_every_config() {
        type Load = fn(&Path) -> Option<String>;
        let generated: Load = |root| crate::generated::load(root).err();
        let gates: Load = |root| crate::gates_config::load(root).err();
        let owners: Load = |root| crate::concern_owners::load(root).err();
        let ui_paths: Load = |root| crate::ui_capture::load_paths(root).err();
        let ui_command: Load = |root| crate::ui_capture::load_command(root).err();
        let design: Load = |root| crate::design::load(root).err().map(|e| format!("{e:#}"));

        let generator = "[[generators]]\nid = \"g\"\ninputs = [\"a\"]\noutputs = [\"b\"]\n\
                         regenerate = \"r\"\ncheck = \"c\"\n";
        let gate =
            "[[gate]]\nmatch = \"x\"\nneeds = [\"a\"]\npaths = [\"a\"]\ntransient = [\"a\"]\n";
        let owner = "schema_version = 1\n[[owners]]\nid = \"O1\"\nconcern = \"c\"\n\
                     owner = \"a.rs\"\npaths = [\"a\"]\nsource = \"s\"\nadded = 2026-01-31\n";
        let home = "document = \"d.md\"\ngrade = \"forming\"\ngraded_on = 2026-01-31\n\
                    reason = \"r\"\ntokens = [\"a\"]\ncore = [\"a\"]\nalso = [\"a\"]\n";
        let cases: [(&str, Load, &str, &[&str]); 6] = [
            (
                crate::generated::CONFIG,
                generated,
                generator,
                &["inputs", "outputs"],
            ),
            (
                crate::gates_config::CONFIG,
                gates,
                gate,
                &["needs", "paths", "transient"],
            ),
            (crate::concern_owners::STORE, owners, owner, &["paths"]),
            (
                crate::ui_capture::CONFIG,
                ui_paths,
                "paths = [\"a\"]\n",
                &["paths"],
            ),
            (
                crate::ui_capture::CONFIG,
                ui_command,
                "themes = [\"a\"]\n",
                &["themes"],
            ),
            (
                crate::design::CONFIG,
                design,
                home,
                &["tokens", "core", "also"],
            ),
        ];
        for (config, load, good, keys) in cases {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            fs::create_dir_all(root.join(".claude")).unwrap();
            fs::write(root.join(crate::layout::LAYOUT_STAMP), "version = 1\n").unwrap();
            fs::write(root.join(config), good).unwrap();
            assert_eq!(load(root), None, "{config}");
            for key in keys {
                let held = good
                    .lines()
                    .find(|line| line.starts_with(&format!("{key} = [")))
                    .unwrap();
                let blank = good.replace(held, &format!("{key} = [\"a\", \" \"]"));
                fs::write(root.join(config), blank).unwrap();
                let err = load(root).expect("a blank entry is refused");
                assert!(err.contains(key), "{config}: {err}");
            }
        }
    }
}
