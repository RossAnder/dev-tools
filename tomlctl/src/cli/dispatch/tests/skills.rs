//! Skill-contract tests for the dispatch layer.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The date-key names enumerated in the prose of the tomlctl skill's `write`
/// reference: the run of backtick-quoted names between the two em-dashes that
/// follow the `` `DATE_KEYS` set `` anchor.
///
/// The search is clamped to the paragraph carrying the anchor, so a re-wrapped
/// sentence still parses while a missing dash cannot reach forward and collect
/// unrelated backticked prose. A rewrite that drops the anchor, either dash, or
/// the backticks yields an empty set — which the caller must reject rather than
/// read as agreement.
fn enumerated_date_keys(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(anchor) = text.find("`DATE_KEYS` set") else {
        return out;
    };
    let tail = &text[anchor..];
    let paragraph_end = tail
        .find("\n\n")
        .into_iter()
        .chain(tail.find("\n\r\n"))
        .min()
        .unwrap_or(tail.len());
    let rest = &tail[..paragraph_end];
    let Some(open) = rest.find('—') else {
        return out;
    };
    let after = &rest[open + '—'.len_utf8()..];
    let Some(close) = after.find('—') else {
        return out;
    };

    let segments: Vec<&str> = after[..close].split('`').collect();
    let mut i = 1;
    while i + 1 < segments.len() {
        out.insert(segments[i].to_string());
        i += 2;
    }
    out
}

/// `DATE_KEYS` is enumerated verbatim in the tomlctl skill's `write` reference,
/// with nothing but a doc comment asking the next editor to widen both. That
/// instruction has already been missed once. The crate gates the slice against
/// its `is_date_key` jump table the same way.
#[test]
fn write_reference_enumerates_every_date_key() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let reference = repo_root
        .join("claude")
        .join("skills")
        .join("tomlctl")
        .join("references")
        .join("write.md");
    let Ok(text) = fs::read_to_string(&reference) else {
        eprintln!("write_reference_enumerates_every_date_key: write.md not found, skipping");
        return;
    };
    let rel = repo_relative(&reference, &repo_root);

    let documented = enumerated_date_keys(&text);
    assert!(
        !documented.is_empty(),
        "write_reference_enumerates_every_date_key: parsed zero names out of \
         {rel} — the enumeration must stay a run of backtick-quoted names \
         between the two em-dashes following the `DATE_KEYS` set anchor, or \
         this gate compares an empty set against itself"
    );

    let declared: BTreeSet<String> = crate::convert::DATE_KEYS
        .iter()
        .map(|k| (*k).to_string())
        .collect();
    if documented != declared {
        let mut msg = format!(
            "write_reference_enumerates_every_date_key: {rel} and `DATE_KEYS` in \
             tomlctl/src/convert.rs disagree:\n"
        );
        let undocumented: Vec<&String> = declared.difference(&documented).collect();
        let stale: Vec<&String> = documented.difference(&declared).collect();
        if !undocumented.is_empty() {
            msg.push_str(&format!(
                "  in DATE_KEYS, absent from the reference: {undocumented:?}\n"
            ));
        }
        if !stale.is_empty() {
            msg.push_str(&format!(
                "  in the reference, absent from DATE_KEYS: {stale:?}\n"
            ));
        }
        msg.push_str("  fix: widen the constant and the reference in lockstep");
        panic!("{msg}");
    }
}

/// The extractor behind `write_reference_enumerates_every_date_key`, over
/// synthetic prose so the live reference cannot make it look right by accident.
/// Every rejected shape returns the empty set, which is exactly the input the
/// caller's non-empty assertion exists to catch.
#[test]
fn enumerated_date_keys_needs_the_documented_shape() {
    let sentence = "Date-shaped strings (`YYYY-MM-DD`) in the `DATE_KEYS` set — \
                    `created`, `updated`, `last_seen` — are promoted. The \
                    `DATE_KEYS` constant in `tomlctl/src/convert.rs` owns the set.";
    let keys = enumerated_date_keys(sentence);
    assert_eq!(
        keys,
        ["created", "last_seen", "updated"]
            .iter()
            .map(|s| s.to_string())
            .collect::<BTreeSet<_>>(),
        "names outside the em-dash span must not leak in"
    );

    for empty in [
        // No anchor: the sentence was rewritten around the constant.
        "the promoted keys are `created`, `updated`",
        // Anchor, but the enumeration lost its dashes.
        "keys in the `DATE_KEYS` set: `created`, `updated` are promoted",
        // Only an opening dash — an unterminated span names nothing.
        "the `DATE_KEYS` set — `created`, `updated` are promoted",
        // Dashes, but the names lost their backticks.
        "the `DATE_KEYS` set — created, updated — are promoted",
    ] {
        assert!(
            enumerated_date_keys(empty).is_empty(),
            "must parse to nothing rather than a partial set: {empty}"
        );
    }
}

/// Backtick-quoted spans of `text`, in order.
fn quoted(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// `text` without its `open`…`close` spans. The skill's spans do not nest.
fn without_spans(text: &str, open: char, close: char) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for ch in text.chars() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            out.push(ch);
        }
    }
    out
}

fn field_name(quoted: &str) -> String {
    quoted.trim_end_matches("[]").to_string()
}

type Documented = BTreeMap<String, (BTreeSet<String>, BTreeMap<String, BTreeSet<String>>)>;

/// Per type, the required fields and enum sets of the skill's type table.
/// A cell's required fields are the names before its first `;`, with
/// parentheticals and `∈ {…}` sets dropped; `each ∈ {…}` applies the set
/// to every name ahead of it.
fn documented_types(skill: &str) -> Documented {
    let mut out = Documented::new();
    let Some(anchor) = skill.find("### Type vocabulary") else {
        return out;
    };
    let rows = skill[anchor..]
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .filter(|line| line.starts_with("| `"));
    for row in rows {
        let Some((ty_cell, cell)) = row.trim_matches('|').split_once('|') else {
            continue;
        };
        let Some(ty) = quoted(ty_cell).first().map(|t| t.to_string()) else {
            continue;
        };
        let cell = without_spans(cell, '(', ')');
        let head = cell.split(';').next().unwrap_or_default();
        let required = quoted(&without_spans(head, '{', '}'))
            .into_iter()
            .map(field_name)
            .collect();

        let mut enums = BTreeMap::new();
        let mut rest = cell.as_str();
        let mut consumed = 0;
        while let Some(at) = rest.find("∈ {") {
            let prefix = cell[consumed..consumed + at].trim_end();
            let after = &rest[at + "∈ {".len()..];
            let Some(end) = after.find('}') else { break };
            let values: BTreeSet<String> = quoted(&after[..end])
                .into_iter()
                .map(str::to_string)
                .collect();
            let fields: Vec<String> = match prefix.strip_suffix("each") {
                Some(names) => {
                    let clause = names.rfind([';', '}']).map_or(names, |i| &names[i + 1..]);
                    quoted(clause).into_iter().map(field_name).collect()
                }
                None => quoted(prefix)
                    .last()
                    .copied()
                    .map(field_name)
                    .into_iter()
                    .collect(),
            };
            for field in fields {
                enums.insert(field, values.clone());
            }
            let advance = at + "∈ {".len() + end + 1;
            consumed += advance;
            rest = &rest[advance..];
        }
        out.insert(ty, (required, enums));
    }
    out
}

/// `(field, cap, unit)` per name in the skill's field-length-caps bullets,
/// `unit` being `bytes` or `elements`.
fn documented_caps(skill: &str) -> Vec<(String, usize, &'static str)> {
    let mut out = Vec::new();
    let Some(anchor) = skill.find("#### Field length caps") else {
        return out;
    };
    let bullets = skill[anchor..]
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with("- `"))
        .take_while(|line| line.starts_with("- `"));
    for bullet in bullets {
        let Some((names, bound)) = bullet.split_once('≤') else {
            continue;
        };
        let (digits, unit) = if let Some(open) = bound.find('(') {
            (&bound[open + 1..], "bytes")
        } else {
            (bound.trim_start(), "elements")
        };
        let digits: String = digits.chars().take_while(char::is_ascii_digit).collect();
        let Ok(cap) = digits.parse::<usize>() else {
            continue;
        };
        for name in quoted(names) {
            out.push((name.to_string(), cap, unit));
        }
    }
    out
}

/// `flow::record_schema` and the `flow-contract-execution-record-schema` skill
/// each state the entry contract; this keeps the type table and the length
/// caps of the two in step. Skips when the checkout carries no skill tree.
#[test]
fn skill_states_the_enforced_contract() {
    use crate::flow::{FAILED_IDS_CAP, RecordType, TEXT_CAPS, TYPES, type_enums, type_required};

    let skill_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("claude/skills/flow-contract-execution-record-schema/SKILL.md");
    let Ok(skill) = fs::read_to_string(&skill_path) else {
        eprintln!("skill_states_the_enforced_contract: skill not found, skipping");
        return;
    };

    let documented = documented_types(&skill);
    let documented_names: Vec<&str> = documented.keys().map(String::as_str).collect();
    let mut declared_names = TYPES.to_vec();
    declared_names.sort_unstable();
    assert_eq!(
        documented_names, declared_names,
        "the skill's type table and `RecordType` disagree on the vocabulary"
    );

    for ty in RecordType::ALL {
        let (required, enums) = &documented[ty.as_str()];
        let declared: BTreeSet<String> = type_required(ty).iter().map(|f| f.to_string()).collect();
        assert_eq!(
            required,
            &declared,
            "required fields of `{}` differ between the skill and `type_required`",
            ty.as_str()
        );
        let declared: BTreeMap<String, BTreeSet<String>> = type_enums(ty)
            .iter()
            .map(|(field, allowed)| {
                let values = allowed.iter().map(|v| v.to_string()).collect();
                (field.to_string(), values)
            })
            .collect();
        assert_eq!(
            enums,
            &declared,
            "enum sets of `{}` differ between the skill and `type_enums`",
            ty.as_str()
        );
    }

    let caps = documented_caps(&skill);
    let text_caps: BTreeMap<String, usize> = caps
        .iter()
        .filter(|(_, _, unit)| *unit == "bytes")
        .map(|(name, cap, _)| (name.clone(), *cap))
        .collect();
    let declared: BTreeMap<String, usize> = TEXT_CAPS
        .iter()
        .map(|(name, cap)| (name.to_string(), *cap))
        .collect();
    assert_eq!(
        text_caps, declared,
        "the skill's byte caps and `TEXT_CAPS` disagree"
    );
    let element_caps: Vec<(&str, usize)> = caps
        .iter()
        .filter(|(_, _, unit)| *unit == "elements")
        .map(|(name, cap, _)| (name.as_str(), *cap))
        .collect();
    assert_eq!(
        element_caps,
        vec![("failed_ids", FAILED_IDS_CAP)],
        "the skill's element caps and `FAILED_IDS_CAP` disagree"
    );
}

/// Anthropic's skill-authoring guidance caps a SKILL.md body at 500 lines
/// and nothing upstream enforces it, so a body drifts past the ceiling with
/// no signal at all. Same graceful skip as `command_lint` for a checkout
/// without the harness tree.
#[test]
fn skill_bodies_under_line_ceiling() {
    const CEILING: usize = 500;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_bodies_under_line_ceiling: claude/skills/ not found, skipping");
        return;
    }

    let mut offenders: Vec<(String, usize)> = Vec::new();
    for entry in fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
    {
        let body = entry.path().join("SKILL.md");
        let Ok(text) = fs::read_to_string(&body) else {
            continue;
        };
        let lines = text.lines().count();
        if lines > CEILING {
            let rel = body
                .strip_prefix(&repo_root)
                .unwrap_or(&body)
                .to_string_lossy()
                .replace('\\', "/");
            offenders.push((rel, lines));
        }
    }
    offenders.sort();

    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_bodies_under_line_ceiling: {} skill body/bodies over the \
             {CEILING}-line ceiling. Move the overflow into \
             `references/*.md` and leave a navigational body:\n",
            offenders.len()
        );
        for (f, n) in &offenders {
            msg.push_str(&format!("  {f}: {n} lines ({} over)\n", n - CEILING));
        }
        panic!("{msg}");
    }
}

/// A reference file is where an over-long body gets moved to, so leaving it
/// ungated just relocates the drift. The ceiling is looser than a body's:
/// a reference is read on demand rather than loaded with the skill.
#[test]
fn skill_references_under_line_ceiling() {
    const CEILING: usize = 600;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_references_under_line_ceiling: claude/skills/ not found, skipping");
        return;
    }

    let mut offenders: Vec<(String, usize)> = Vec::new();
    for entry in fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
    {
        let references = entry.path().join("references");
        let Ok(files) = fs::read_dir(&references) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let lines = text.lines().count();
            if lines > CEILING {
                let rel = path
                    .strip_prefix(&repo_root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                offenders.push((rel, lines));
            }
        }
    }
    offenders.sort();

    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_references_under_line_ceiling: {} reference file(s) over the \
             {CEILING}-line ceiling. Split the overflow into a further \
             `references/*.md` and link it from the body:\n",
            offenders.len()
        );
        for (f, n) in &offenders {
            msg.push_str(&format!("  {f}: {n} lines ({} over)\n", n - CEILING));
        }
        panic!("{msg}");
    }
}

/// The `description` value from a SKILL.md's YAML frontmatter, with surrounding
/// quotes stripped and indented continuation lines folded in with one space.
/// `None` when there is no frontmatter or no `description` key.
fn frontmatter_description(text: &str) -> Option<String> {
    let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
    if lines.next()? != "---" {
        return None;
    }
    let mut value: Option<String> = None;
    for line in lines {
        if line == "---" {
            break;
        }
        if let Some(v) = value.as_mut() {
            if line.starts_with([' ', '\t']) {
                v.push(' ');
                v.push_str(line.trim());
                continue;
            }
            break;
        }
        if let Some(rest) = line.strip_prefix("description:") {
            value = Some(rest.trim().to_string());
        }
    }
    let value = value?;
    let unquoted = if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1].replace("\\\"", "\"")
    } else if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        value[1..value.len() - 1].replace("''", "'")
    } else {
        value
    };
    Some(unquoted)
}

/// The Agent Skills specification caps a skill's `description` at 1024
/// characters, and Claude Code truncates an over-long one in the skill
/// listing, so the trigger conditions at its tail stop reaching the model.
#[test]
fn skill_descriptions_under_spec_cap() {
    const CAP: usize = 1024;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_descriptions_under_spec_cap: claude/skills/ not found, skipping");
        return;
    }

    // Plugin skills load into the same listing, so they share the cap.
    let mut skill_dirs: Vec<PathBuf> = fs::read_dir(&skills_dir)
        .expect("read claude/skills")
        .flatten()
        .map(|e| e.path())
        .collect();
    if let Ok(plugins) = fs::read_dir(repo_root.join("claude").join("plugins")) {
        for plugin in plugins.flatten() {
            if let Ok(skills) = fs::read_dir(plugin.path().join("skills")) {
                skill_dirs.extend(skills.flatten().map(|e| e.path()));
            }
        }
    }

    let mut checked = 0usize;
    let mut offenders: Vec<(String, String)> = Vec::new();
    for dir in skill_dirs {
        let body = dir.join("SKILL.md");
        let Ok(text) = fs::read_to_string(&body) else {
            continue;
        };
        let rel = repo_relative(&body, &repo_root);
        match frontmatter_description(&text) {
            None => offenders.push((rel, "no frontmatter `description`".to_string())),
            Some(d) => {
                checked += 1;
                let n = d.chars().count();
                if n > CAP {
                    offenders.push((rel, format!("{n} chars ({} over)", n - CAP)));
                }
            }
        }
    }
    offenders.sort();

    assert!(
        checked > 0,
        "skill_descriptions_under_spec_cap: read no description under claude/skills/ — \
         the walk or the frontmatter extractor is broken, not the corpus"
    );
    if !offenders.is_empty() {
        let mut msg = format!(
            "skill_descriptions_under_spec_cap: {} skill(s) over the {CAP}-character \
             `description` cap. Keep what the skill is and when to use it; drop \
             enumerations the body already carries:\n",
            offenders.len()
        );
        for (f, why) in &offenders {
            msg.push_str(&format!("  {f}: {why}\n"));
        }
        panic!("{msg}");
    }
}

#[test]
fn frontmatter_description_reads_the_yaml_shapes_in_use() {
    assert_eq!(
        frontmatter_description("---\r\nname: x\r\ndescription: \"a \\\"b\\\" c\"\r\n---\r\n"),
        Some("a \"b\" c".to_string()),
        "double-quoted, CRLF"
    );
    assert_eq!(
        frontmatter_description("---\nname: x\ndescription: plain `a` — b\n---\nbody\n"),
        Some("plain `a` — b".to_string()),
        "plain scalar"
    );
    assert_eq!(
        frontmatter_description("---\ndescription: one\n  two\nname: x\n---\n"),
        Some("one two".to_string()),
        "continuation lines fold into the value"
    );
    assert_eq!(
        frontmatter_description("---\nname: x\n---\ndescription: in the body\n"),
        None,
        "a body line is not frontmatter"
    );
    assert_eq!(
        frontmatter_description("description: no fence\n"),
        None,
        "no frontmatter"
    );
}

/// Every markdown file the link check scans: each skill's body plus one level
/// of its `references/`, sorted.
fn skill_markdown_files(skills_dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return files;
    };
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
                if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    files
}

/// The inline-link targets in `text`, in source order, with any `"title"`
/// suffix dropped. Reference-style links (`[a][b]`) carry no target and an
/// escaped `\](` is not a link, so neither appears.
fn markdown_link_targets(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out: Vec<&str> = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = text[cursor..].find("](") {
        let open = cursor + rel + 2;
        cursor = open;
        if open >= 3 && bytes[open - 3] == b'\\' {
            continue;
        }
        let Some(close) = text[open..].find(')') else {
            break;
        };
        let target = text[open..open + close].trim();
        cursor = open + close + 1;
        if let Some(target) = target.split_whitespace().next() {
            out.push(target);
        }
    }
    out
}

/// Collapse `.` and `..` without touching the filesystem, so a resolved path
/// is reportable as the location a reader would go and create.
fn lexical_normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn repo_relative(path: &Path, repo_root: &Path) -> String {
    path.strip_prefix(repo_root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Link-existence outcome over one file set.
#[derive(Default)]
struct MarkdownLinkReport {
    /// Relative path targets resolved against their linking file's directory.
    /// Zero means the walk found nothing and the check proved nothing.
    checked: usize,
    /// (linking file, raw target, resolved path that is absent).
    broken: Vec<(String, String, String)>,
}

/// Resolve every relative path link in `files` against its own linking file's
/// directory. Absolute URLs and pure-anchor links name no path; a `#fragment`
/// on a path link is dropped, since anchor resolution needs GitHub's slug
/// algorithm and is out of scope.
fn check_markdown_links(files: &[PathBuf], repo_root: &Path) -> MarkdownLinkReport {
    let mut report = MarkdownLinkReport::default();

    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rel = repo_relative(file, repo_root);
        let dir = file.parent().unwrap_or(Path::new("."));

        for target in markdown_link_targets(&text) {
            if target.starts_with('#') || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let path_part = target.split('#').next().unwrap_or("");
            if path_part.is_empty() {
                continue;
            }
            report.checked += 1;
            let resolved = dir.join(path_part);
            if !resolved.exists() {
                report.broken.push((
                    rel.clone(),
                    target.to_string(),
                    repo_relative(&lexical_normalise(&resolved), repo_root),
                ));
            }
        }
    }

    report
}

/// A skill's cross-references are its navigation, and a body trimmed under the
/// line ceiling pushes ever more of itself behind them — so a link to a file
/// that was renamed or never split out strands the content silently. Same
/// graceful skip as `command_lint` for a checkout without the harness tree.
#[test]
fn skill_markdown_links_resolve() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let skills_dir = repo_root.join("claude").join("skills");
    if !skills_dir.exists() {
        eprintln!("skill_markdown_links_resolve: claude/skills/ not found, skipping");
        return;
    }

    let files = skill_markdown_files(&skills_dir);
    let report = check_markdown_links(&files, &repo_root);

    // A walk rooted at the wrong directory, or an extractor that never fires,
    // yields an empty broken list and a green test that gated nothing.
    assert!(
        report.checked > 0,
        "skill_markdown_links_resolve: scanned {} file(s) and found zero relative \
         links to check — the walk or the link extractor is broken, not the corpus",
        files.len()
    );

    if !report.broken.is_empty() {
        let mut msg = format!(
            "skill_markdown_links_resolve: {} of {} relative link(s) point at a \
             path that does not exist:\n",
            report.broken.len(),
            report.checked
        );
        for (file, target, resolved) in &report.broken {
            msg.push_str(&format!(
                "  {file}\n    link:     {target}\n    resolved: {resolved}\n"
            ));
        }
        panic!("{msg}");
    }
}

/// The link checker over a temp tree, so the live corpus cannot make it pass
/// by accident: a missing sibling is named, traversal resolves against the
/// linking file rather than the root, and anchors/URLs are not paths.
#[test]
fn skill_markdown_links_flags_a_missing_target() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let skills = root.join("claude").join("skills");
    let skill = skills.join("x");
    fs::create_dir_all(skill.join("references")).unwrap();

    fs::write(skill.join("references").join("present.md"), "# present\n").unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "See [present](references/present.md) and [gone](references/gone.md).\n\
         Not paths: [anchor](#a-section), [url](https://example.com/nope.md).\n\
         A fragment on a path checks the path only: [p](references/present.md#verbs).\n",
    )
    .unwrap();
    fs::write(
        skill.join("references").join("nested.md"),
        "Traversal is relative to this file: [body](../SKILL.md), [up](../../../nope.md).\n",
    )
    .unwrap();

    let files = skill_markdown_files(&skills);
    assert_eq!(
        files.len(),
        3,
        "scan set must reach body + references: {files:?}"
    );

    let report = check_markdown_links(&files, root);
    assert_eq!(
        report.checked, 5,
        "anchors and URLs must not be counted as paths: {:?}",
        report.broken
    );

    let broken: Vec<&str> = report.broken.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(
        broken,
        ["references/gone.md", "../../../nope.md"],
        "every broken link must be reported, not just the first: {:?}",
        report.broken
    );
    assert_eq!(
        report.broken[0].2, "claude/skills/x/references/gone.md",
        "the report must name the resolved path: {:?}",
        report.broken
    );
    assert_eq!(
        report.broken[1].2, "claude/nope.md",
        "`../` must resolve against the linking file's directory: {:?}",
        report.broken
    );
}
