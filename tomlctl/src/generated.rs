// The project's generated-file map, read by plan check, gate-list, the worker
// view and plan request add so they agree on which outputs an input edit implies.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobBuilder, GlobMatcher};
use toml::Table;

use crate::config_fields::{known_keys, strings, text};
use crate::io::read_optional_table;
use crate::plan::claims::owns_folded;
use crate::tasks::schema::normal_path;

pub(crate) const CONFIG: &str = ".claude/generated.toml";

const KEYS: [&str; 5] = ["id", "inputs", "outputs", "regenerate", "check"];

pub(crate) struct Generator {
    pub(crate) id: String,
    inputs: PathGlobs,
    pub(crate) outputs: Vec<String>,
    pub(crate) regenerate: String,
    pub(crate) check: String,
}

/// A config's path entry, as every config reads one: a glob over repo-relative
/// paths, matched as `path_glob` says. It also matches the path it spells out,
/// since a bracket may be part of a name, as in `[slug]`.
#[derive(Clone, Debug)]
pub(crate) struct PathGlob {
    /// As written in the file.
    pub(crate) text: String,
    /// The `path_key` of `text`.
    literal: String,
    matcher: GlobMatcher,
}

impl PathGlob {
    pub(crate) fn new(text: &str) -> Result<Self, globset::Error> {
        Ok(PathGlob {
            text: text.to_string(),
            literal: path_key(text),
            matcher: path_glob(text)?.compile_matcher(),
        })
    }

    /// Whether the entry matches `path`, written as `canonical_path` writes it.
    pub(crate) fn matches(&self, path: &str) -> bool {
        self.matcher.is_match(path) || path_key(path) == self.literal
    }

    /// The glob as matched, not as written.
    fn glob(&self) -> &str {
        self.matcher.glob().glob()
    }

    /// Characters in the glob as matched, not as written.
    pub(crate) fn length(&self) -> usize {
        self.glob().chars().count()
    }
}

/// The path entries of one config key, each matched as `PathGlob` does.
#[derive(Clone, Debug)]
pub(crate) struct PathGlobs {
    entries: Vec<PathGlob>,
    /// The globs as `path_glob` holds them, brace groups holding a `/`
    /// expanded, so `touches` can walk each segment by segment for a folder
    /// entry.
    globs: Vec<String>,
    /// Where `touches` looks an entry up to tell a file from a folder.
    root: PathBuf,
}

impl PathGlobs {
    /// Globs over paths relative to `root`. `Err` names the glob that does not
    /// parse.
    pub(crate) fn new(root: &Path, globs: &[String]) -> Result<Self, String> {
        let entries = globs
            .iter()
            .map(|text| PathGlob::new(text).map_err(|e| format!("glob {text:?}: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(PathGlobs {
            globs: entries
                .iter()
                .flat_map(|entry| expand_braces(entry.glob()))
                .collect(),
            entries,
            root: root.to_path_buf(),
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether a glob matches `path`, a file's path as `canonical_path` writes
    /// it. An entry that may be a folder or uncanonical is asked of `touches`.
    pub(crate) fn is_match(&self, path: &str) -> bool {
        self.entries.iter().any(|entry| entry.matches(path))
    }

    /// Whether a glob matches `entry` or, when `entry` is a folder, could
    /// match a path it owns.
    pub(crate) fn touches(&self, entry: &str) -> bool {
        self.touches_when(entry, |kind| kind != PathKind::File)
    }

    /// `touches`, with a guessed folder read as a file: a leading `**` could
    /// match inside any folder, so a new `Makefile` would touch `**/*.vue`.
    pub(crate) fn touches_unguessed(&self, entry: &str) -> bool {
        self.touches_when(entry, |kind| kind == PathKind::Folder)
    }

    fn touches_when(&self, entry: &str, opens: impl Fn(PathKind) -> bool) -> bool {
        let path = canonical_path(entry);
        // The canonical form drops the trailing slash that marks a folder.
        self.is_match(&path)
            || (opens(path_kind(&self.root, &normal_path(entry)))
                && (self.globs.iter().any(|glob| folder_holds(&path, glob))
                    || self.entries.iter().any(|e| owns_folded(&path, &e.literal))))
    }
}

/// The glob half of a `PathGlob`: a leading `./` and a trailing `/` are ignored,
/// `*` stops at `/` and letter case is folded. It matches paths as
/// `canonical_path` writes them, which never end in the slash.
fn path_glob(text: &str) -> Result<Glob, globset::Error> {
    GlobBuilder::new(text.trim_start_matches("./").trim_end_matches('/'))
        .literal_separator(true)
        .case_insensitive(true)
        .build()
}

/// What a path names, and for a folder whether that is only a guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathKind {
    File,
    Folder,
    GuessedFolder,
}

/// The kind of `entry`, a path under `root` as `normal_path` writes it. A
/// trailing slash or the disk decides; a path not on disk is a file when its
/// last segment has an extension, else a guessed folder.
pub(crate) fn path_kind(root: &Path, entry: &str) -> PathKind {
    if entry.ends_with('/') {
        return PathKind::Folder;
    }
    match fs::metadata(root.join(entry)) {
        Ok(found) if found.is_dir() => PathKind::Folder,
        Ok(_) => PathKind::File,
        Err(_) if Path::new(entry).extension().is_none() => PathKind::GuessedFolder,
        Err(_) => PathKind::File,
    }
}

/// Whether `path_kind` reads `entry` as a folder, guessed or not.
pub(crate) fn is_folder(root: &Path, entry: &str) -> bool {
    path_kind(root, entry) != PathKind::File
}

/// The generators declared under `root`. Empty with no config; `Err` names the
/// generator id and key on a malformed table.
pub(crate) fn load(root: &Path) -> Result<Vec<Generator>, String> {
    match read_optional_table(&root.join(CONFIG)).map_err(|(_, reason)| reason)? {
        Some(table) => parse(root, &table),
        None => Ok(Vec::new()),
    }
}

fn parse(root: &Path, table: &Table) -> Result<Vec<Generator>, String> {
    let Some(raw) = table.get("generators") else {
        return Ok(Vec::new());
    };
    let entries = raw
        .as_array()
        .ok_or_else(|| "`generators` must be an array of tables".to_string())?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let table = entry
            .as_table()
            .ok_or_else(|| format!("generators[{index}] must be a table"))?;
        let id = text(table, "id", &format!("generators[{index}]"))?;
        let who = format!("generator {id:?}");
        if !seen.insert(id.clone()) {
            return Err(format!("{who}: duplicate id"));
        }
        known_keys(table, &KEYS, &who)?;
        let listed = |key: &str| {
            let list = strings(table, key, &who)?;
            if list.is_empty() {
                return Err(format!("{who}: `{key}` is missing or empty"));
            }
            Ok(list)
        };
        let input_globs = listed("inputs")?;
        let outputs = listed("outputs")?;
        if let Some(bad) = outputs.iter().find(|o| o.contains(['*', '?', '[', '{'])) {
            return Err(format!(
                "{who}: `outputs` entry {bad:?} must be a literal path, not a glob"
            ));
        }
        let regenerate = text(table, "regenerate", &who)?;
        let check = text(table, "check", &who)?;
        let inputs =
            PathGlobs::new(root, &input_globs).map_err(|e| format!("{who}: `inputs` {e}"))?;
        out.push(Generator {
            id,
            inputs,
            outputs: outputs.iter().map(|o| canonical_path(o)).collect(),
            regenerate,
            check,
        });
    }
    Ok(out)
}

/// The generators with an input glob matching any of `files`, or with one that
/// could match a path a folder entry of `files` owns.
pub(crate) fn touched<'a>(generators: &'a [Generator], files: &[String]) -> Vec<&'a Generator> {
    generators
        .iter()
        .filter(|g| files.iter().any(|f| g.inputs.touches(f)))
        .collect()
}

/// The entries of `files`, as `normal_path` writes them, that touch
/// `generator` by the rule `touched` applies: an input match, or a folder
/// entry that could hold one.
pub(crate) fn touching_entries(generator: &Generator, files: &[String]) -> Vec<String> {
    files
        .iter()
        .map(|f| normal_path(f))
        .filter(|f| generator.inputs.touches(f))
        .collect()
}

/// `glob` with every brace group that holds a `/` replaced by its
/// alternatives, one glob each. Classes and backslash escapes are left alone,
/// as are groups that stay within one segment.
fn expand_braces(glob: &str) -> Vec<String> {
    let bytes = glob.as_bytes();
    // Each open group: its `{`, its own commas, and whether it holds a `/`.
    let mut open: Vec<(usize, Vec<usize>, bool)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'[' => {
                i += 1;
                if matches!(bytes.get(i), Some(b'!' | b'^')) {
                    i += 1;
                }
                // A `]` in first place is a member, not the close.
                i += 1;
                while i < bytes.len() && bytes[i] != b']' {
                    i += 1;
                }
            }
            b'{' => open.push((i, Vec::new(), false)),
            b',' => {
                if let Some(group) = open.last_mut() {
                    group.1.push(i);
                }
            }
            b'/' => {
                if let Some(group) = open.last_mut() {
                    group.2 = true;
                }
            }
            b'}' => {
                if let Some((start, commas, slash)) = open.pop() {
                    if let Some(outer) = open.last_mut() {
                        outer.2 |= slash;
                    } else if slash {
                        let mut from = start + 1;
                        let mut out = Vec::new();
                        for to in commas.into_iter().chain([i]) {
                            out.extend(expand_braces(&format!(
                                "{}{}{}",
                                &glob[..start],
                                &glob[from..to],
                                &glob[i + 1..]
                            )));
                            from = to + 1;
                        }
                        return out;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    vec![glob.to_string()]
}

/// Whether `entry`, a canonical path read as a folder by the claims ownership
/// rule, owns a path `glob` could match: `owns_folded` over the glob's literal
/// head, then each deeper entry segment against the glob's segment at its
/// depth, `**` taking anything. An entry equal to a whole literal glob is that
/// file, not a folder.
fn folder_holds(entry: &str, glob: &str) -> bool {
    if entry.is_empty() {
        return false;
    }
    let segments: Vec<&str> = glob.split('/').filter(|s| !s.is_empty()).collect();
    let literal = segments
        .iter()
        .take_while(|s| !s.contains(['*', '?', '[', '{']))
        .count();
    let head = segments[..literal].join("/");
    // The entry sits at or above the literal head: it owns the head, and so
    // every match, unless it is a whole literal glob's own path.
    if !head.is_empty() && owns_folded(entry, &head) {
        return literal < segments.len() || path_key(entry) != path_key(&head);
    }
    // Otherwise the head must own the entry, and the entry's segments below
    // it must fit the glob's segments at the same depth.
    if !head.is_empty() && !owns_folded(&head, entry) {
        return false;
    }
    let below: Vec<&str> = entry.split('/').skip(literal).collect();
    for (depth, part) in below.iter().enumerate() {
        let Some(pattern) = segments.get(literal + depth) else {
            return false;
        };
        if *pattern == "**" {
            return true;
        }
        let fits = path_glob(pattern).is_ok_and(|g| g.compile_matcher().is_match(part));
        if !fits {
            return false;
        }
    }
    segments.len() > literal + below.len()
}

/// The outputs of every generator `files` touches.
pub(crate) fn outputs_of(generators: &[Generator], files: &[String]) -> BTreeSet<String> {
    touched(generators, files)
        .into_iter()
        .flat_map(|g| g.outputs.iter().cloned())
        .collect()
}

/// The outputs of `generator` that no entry of `files` owns, with letter case
/// folded, so a case variant of an output or a folder above it counts as held.
pub(crate) fn missing_outputs<'a>(generator: &'a Generator, files: &[String]) -> Vec<&'a str> {
    generator
        .outputs
        .iter()
        .filter(|output| !files.iter().any(|f| owns_folded(f, output)))
        .map(String::as_str)
        .collect()
}

/// `path` with slashes normalised and every empty and `.` segment dropped, so
/// `./a//./b` and `a/b` name one file. A leading `/` is kept, so an absolute
/// path still reads as absolute; `..` segments are kept as written.
pub(crate) fn canonical_path(path: &str) -> String {
    let normal = normal_path(path);
    let joined = normal
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/");
    if normal.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

/// The one key two paths are compared by: `canonical_path` with letter case
/// folded, which also catches a variant a case-insensitive file system would
/// resolve to the same file.
pub(crate) fn path_key(path: &str) -> String {
    canonical_path(path).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
[[generators]]
id = "tokens"
inputs = ["src/tokens.css"]
outputs = ["src/tokens.gen.ts"]
regenerate = "bun run tokens"
check = "bun run tokens --check"
"#;

    fn files(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// Under a root that does not exist, so no entry is found on disk.
    fn parse(text: &str) -> Result<Vec<Generator>, String> {
        super::parse(Path::new("no-such-root"), &toml::from_str(text).unwrap())
    }

    #[test]
    fn a_glob_matches_an_uncanonical_entry() {
        let globs = files(&["a/b", "src/*.rs", "lib/**", "src/gen/"]);
        let globs = PathGlobs::new(Path::new("no-such-root"), &globs).unwrap();
        for entry in [
            "src/gen/",
            "src/gen",
            "a//b",
            "a/./b",
            "src//x.rs",
            "./src/./x.rs",
            "lib//deep/",
            "lib/.",
        ] {
            assert!(globs.touches(entry), "{entry}");
        }
        for entry in ["a//c", "src/./x.ts", "src//deep/x.rs"] {
            assert!(!globs.touches(entry), "{entry}");
        }
    }

    #[test]
    fn an_entry_with_brackets_matches_the_path_it_spells_out_and_its_glob() {
        let globs = files(&["./web/[slug]//a.css", "app/[[]id]/b.css"]);
        let globs = PathGlobs::new(Path::new("no-such-root"), &globs).unwrap();
        for path in ["web/[slug]/a.css", "Web/[Slug]/A.css", "app/[id]/b.css"] {
            assert!(globs.is_match(path) && globs.touches(path), "{path}");
        }
        for path in ["web/[slug]/b.css", "web/slug/a.css", "app/i/b.css"] {
            assert!(!globs.is_match(path) && !globs.touches(path), "{path}");
        }
        for folder in ["web", "web/[slug]", "Web/[Slug]/", "app/[id]/"] {
            assert!(globs.touches(folder), "{folder}");
        }
        assert!(globs.touches_unguessed("web/[slug]/"));
        assert!(!globs.touches_unguessed("web/[slug]"));
        assert!(!globs.touches("web/[other]/"));

        let class = PathGlob::new("web/[ab]/a.css").unwrap();
        for path in ["web/a/a.css", "web/B/a.css", "web/[ab]/a.css"] {
            assert!(class.matches(path), "{path}");
        }
    }

    #[test]
    fn an_uncanonical_output_is_held_in_its_canonical_form() {
        let gens = parse(&GOOD.replace("src/tokens.gen.ts", "src//./tokens.gen.ts")).unwrap();
        assert_eq!(gens[0].outputs, ["src/tokens.gen.ts"]);
    }

    #[test]
    fn matching_input_returns_outputs() {
        let gens = parse(GOOD).unwrap();
        let outputs = outputs_of(&gens, &files(&["./src/tokens.css"]));
        assert_eq!(
            outputs.into_iter().collect::<Vec<_>>(),
            ["src/tokens.gen.ts"]
        );
        assert!(outputs_of(&gens, &files(&["src/other.css"])).is_empty());
    }

    #[test]
    fn case_variant_input_still_matches() {
        let gens = parse(GOOD).unwrap();
        assert_eq!(touched(&gens, &files(&["src/Tokens.CSS"])).len(), 1);
    }

    #[test]
    fn a_case_variant_of_an_output_counts_as_held() {
        let gens = parse(GOOD).unwrap();
        assert!(
            missing_outputs(&gens[0], &files(&["src/tokens.css", "src/Tokens.gen.ts"])).is_empty()
        );
        assert_eq!(
            missing_outputs(&gens[0], &files(&["src/tokens.css"])),
            ["src/tokens.gen.ts"]
        );
    }

    #[test]
    fn a_folder_entry_holds_the_outputs_beneath_it() {
        let gens = parse(GOOD).unwrap();
        for folder in ["src", "src/", "./Src"] {
            assert!(
                missing_outputs(&gens[0], &files(&["src/tokens.css", folder])).is_empty(),
                "{folder}"
            );
        }
        assert_eq!(
            missing_outputs(&gens[0], &files(&["src/tokens.css", "sr"])),
            ["src/tokens.gen.ts"]
        );
    }

    const GLOBBED: &str = r#"
[[generators]]
id = "schema"
inputs = ["schema/**/*.json", "api/*.yaml"]
outputs = ["gen/schema.ts"]
regenerate = "bun run schema"
check = "bun run schema --check"
"#;

    #[test]
    fn folder_entry_above_an_input_touches_its_generator() {
        let gens = parse(GOOD).unwrap();
        for folder in ["src", "src/", "./Src"] {
            let touched = touched(&gens, &files(&[folder]));
            assert_eq!(touched.len(), 1, "{folder}");
            assert_eq!(
                outputs_of(&gens, &files(&[folder]))
                    .into_iter()
                    .collect::<Vec<_>>(),
                ["src/tokens.gen.ts"],
                "{folder}"
            );
        }
        let globbed = parse(GLOBBED).unwrap();
        for folder in ["schema", "schema/v1", "schema/v1/deep", "api", "Schema/"] {
            assert_eq!(touched(&globbed, &files(&[folder])).len(), 1, "{folder}");
        }
    }

    #[test]
    fn folder_entry_above_a_braced_input_touches_its_generator() {
        let braced = GLOBBED.replace("schema/**/*.json", "{schema/a,schema/b}/**");
        let gens = parse(&braced).unwrap();
        for folder in ["schema", "schema/a", "schema/a/deep"] {
            assert_eq!(touched(&gens, &files(&[folder])).len(), 1, "{folder}");
        }
        assert!(touched(&gens, &files(&["schema/c"])).is_empty());

        let nested = GLOBBED.replace("schema/**/*.json", "{schema,{lib/b,doc}}/**");
        let gens = parse(&nested).unwrap();
        for folder in ["lib", "lib/b", "doc"] {
            assert_eq!(touched(&gens, &files(&[folder])).len(), 1, "{folder}");
        }
        assert!(touched(&gens, &files(&["lib/c"])).is_empty());

        let class = GLOBBED.replace("schema/**/*.json", "{lib/[,}],doc}/**");
        let gens = parse(&class).unwrap();
        assert_eq!(touched(&gens, &files(&["doc"])).len(), 1);
    }

    #[test]
    fn folder_entry_beside_an_input_does_not_touch_its_generator() {
        let gens = parse(GOOD).unwrap();
        for entry in ["lib", "sr", "src2", "src/tokens", "src/tokens.css/inner"] {
            assert!(touched(&gens, &files(&[entry])).is_empty(), "{entry}");
        }
        let globbed = parse(GLOBBED).unwrap();
        for entry in ["schemas", "api/v1", "gen", "api/spec.yaml/x"] {
            assert!(touched(&globbed, &files(&[entry])).is_empty(), "{entry}");
        }
    }

    #[test]
    fn folder_entry_rule_leaves_a_file_entry_as_before() {
        let gens = parse(GOOD).unwrap();
        assert_eq!(touched(&gens, &files(&["src/tokens.css"])).len(), 1);
        assert_eq!(touched(&gens, &files(&["src/Tokens.CSS"])).len(), 1);
        assert!(touched(&gens, &files(&["src/other.css"])).is_empty());
        let globbed = parse(GLOBBED).unwrap();
        assert_eq!(touched(&globbed, &files(&["schema/a/b.json"])).len(), 1);
        assert_eq!(touched(&globbed, &files(&["api/spec.yaml"])).len(), 1);
        assert!(touched(&globbed, &files(&["api/spec.json"])).is_empty());
    }

    #[test]
    fn glob_entry_not_on_disk_is_a_file_when_it_has_an_extension() {
        let gens = parse(GLOBBED).unwrap();
        for entry in ["schema/x.json", "schema", "schema/v1", "schema/v1.2/"] {
            assert_eq!(touched(&gens, &files(&[entry])).len(), 1, "{entry}");
        }
        for entry in ["schema/x.ts", "schema/a/x.ts", "schema/v1.2"] {
            assert!(touched(&gens, &files(&[entry])).is_empty(), "{entry}");
        }
    }

    #[test]
    fn glob_entry_on_disk_is_what_the_disk_says() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("schema/v1.2")).unwrap();
        for file in ["schema/x.ts", "schema/x.json", "schema/LICENSE"] {
            fs::write(root.join(file), "").unwrap();
        }
        let gens = super::parse(root, &toml::from_str(GLOBBED).unwrap()).unwrap();
        for entry in ["schema", "schema/v1.2", "./schema/v1.2", "schema/x.json"] {
            assert_eq!(touched(&gens, &files(&[entry])).len(), 1, "{entry}");
        }
        for entry in ["schema/x.ts", "schema/LICENSE"] {
            assert!(touched(&gens, &files(&[entry])).is_empty(), "{entry}");
        }
    }

    #[test]
    fn touching_entries_names_folder_and_file_entries_only() {
        let gens = parse(GOOD).unwrap();
        let got = touching_entries(
            &gens[0],
            &files(&["src", "./src/tokens.css", "lib", "src/other.css"]),
        );
        assert_eq!(got, ["src", "src/tokens.css"]);
        assert!(touching_entries(&gens[0], &files(&["lib"])).is_empty());
    }

    #[test]
    fn canonical_path_drops_empty_and_dot_segments() {
        assert_eq!(canonical_path("src/./a.rs"), "src/a.rs");
        assert_eq!(canonical_path(".\\src//a.rs"), "src/a.rs");
        assert_eq!(canonical_path("./"), "");
        assert_eq!(canonical_path("//etc/./passwd"), "/etc/passwd");
        assert_eq!(canonical_path("src/../a.rs"), "src/../a.rs");
        assert_eq!(path_key("Src/./A.rs"), path_key("src//a.rs"));
    }

    #[test]
    fn missing_config_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn malformed_configs_name_the_generator() {
        let missing = GOOD.replace("check = \"bun run tokens --check\"\n", "");
        let dup = format!("{GOOD}{GOOD}");
        let glob = GOOD.replace("src/tokens.gen.ts", "src/*.gen.ts");
        let unknown = format!("{GOOD}extra = 1\n");
        for (text, needle) in [
            (missing, "`check`"),
            (dup, "duplicate id"),
            (glob, "literal path"),
            (unknown, "unknown key `extra`"),
        ] {
            let err = parse(&text).err().expect("malformed config is refused");
            assert!(err.contains("tokens") && err.contains(needle), "{err}");
        }
    }
}
