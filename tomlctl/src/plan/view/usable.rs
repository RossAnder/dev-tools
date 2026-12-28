//! The worker view's `## What you can use` section: what the tasks this one
//! waited on built, what finished rows beside it own and provide, and the
//! project's recorded owners, one entry per owner file.
//!
//! A task's run note is read from disk first, since `plan run notes` records
//! an attempt only after the launch that wrote the note has ended. A note that
//! cannot be read is one line in the section, never a failed view.

use super::{Plan, bullets, code};
use crate::concern_owners::{self, NearOwner};
use crate::convert::one_line;
use crate::io::repo_or_cwd_root;
use crate::output::truncate_text;
use crate::plan::claims::FlowPaths;
use crate::plan::emit::EXECUTORS;
use crate::plan::run_note;
use crate::plan::run_notes::{NoteRead, note_path, read_note};
use crate::plan::schema::{NoteBlock, Provides};
use crate::tasks::schema::{Status, TaskRow};

const MOST_NEEDS: usize = 8;
const MOST_FILES: usize = 6;
const MOST_OWNERS: usize = 40;
const ENTRY_CHARS: usize = 200;

/// What one task's note or, with no note, its latest stored attempt says it
/// built.
#[derive(Default)]
struct Built {
    summary: String,
    provides: Vec<Provides>,
    files: Vec<String>,
    /// The note's repo-relative path, `None` when there is no note.
    note: Option<String>,
    /// Why the note could not be read, `""` when it could.
    problem: String,
}

/// Prints nothing for a row no worker is launched for.
pub(super) fn usable_block(out: &mut String, view: &Plan<'_>, row: &TaskRow) {
    let executor = view.tasks.spec_for(&row.r#ref).map(|spec| &spec.executor);
    if !executor.is_some_and(|executor| EXECUTORS.contains(&executor.as_str())) {
        return;
    }
    let shown = &row.needs[..row.needs.len().min(MOST_NEEDS)];
    let mut section = String::new();
    bullets(
        &mut section,
        "Built by the tasks this one waited on",
        &need_lines(view, row, shown),
    );
    bullets(
        &mut section,
        "Finished beside this task",
        &beside_lines(view, row, shown),
    );
    bullets(&mut section, "Recorded owners nearby", &owner_lines(row));
    if !section.is_empty() {
        out.push_str("## What you can use\n\n");
        out.push_str(&section);
    }
}

fn need_lines(view: &Plan<'_>, row: &TaskRow, shown: &[u32]) -> Vec<String> {
    let mut lines: Vec<String> = shown
        .iter()
        .filter_map(|id| view.tasks.find(*id))
        .map(|need| {
            let built = built(view, need.id);
            let mut parts = vec![entry(&format!(
                "{} ({}): {}",
                need.id,
                need.status.as_str(),
                need.title
            ))];
            if !built.summary.is_empty() {
                parts.push(entry(&built.summary));
            }
            parts.extend(offered(view, need, &built));
            if built.provides.is_empty() {
                let files = if built.files.is_empty() {
                    &need.files
                } else {
                    &built.files
                };
                parts.extend(files_line(files));
            }
            if let Some(note) = &built.note {
                parts.push(format!("Note: {}", code(note)));
            }
            nested(&parts)
        })
        .collect();
    let left = row.needs.len() - shown.len();
    if left > 0 {
        lines.push(format!("{left} more, under **Needs** above"));
    }
    lines
}

/// The other done rows of the row's milestone that own or provide something,
/// less the needs already `shown`.
fn beside_lines(view: &Plan<'_>, row: &TaskRow, shown: &[u32]) -> Vec<String> {
    view.tasks
        .items
        .iter()
        .filter(|other| other.id != row.id && !shown.contains(&other.id))
        .filter(|other| other.status == Status::Done)
        .filter(|other| !row.milestone.is_empty() && other.milestone == row.milestone)
        .filter_map(|other| {
            let offered = offered(view, other, &built(view, other.id));
            if offered.is_empty() {
                return None;
            }
            let mut parts = vec![entry(&format!("{}: {}", other.id, other.title))];
            parts.extend(offered);
            Some(nested(&parts))
        })
        .collect()
}

/// A malformed record gives nothing here, since the row's `Owners` list
/// already names the problem.
fn owner_lines(row: &TaskRow) -> Vec<String> {
    let Ok(root) = repo_or_cwd_root() else {
        return Vec::new();
    };
    let entries = concern_owners::load(&root).unwrap_or_default();
    let near = concern_owners::near(&entries, &row.files);
    let mut lines: Vec<String> = near
        .iter()
        .take(MOST_OWNERS)
        .flat_map(owner_entry)
        .collect();
    let left = near.len().saturating_sub(MOST_OWNERS);
    if left > 0 {
        lines.push(format!(
            "{left} more files, listed by `tomlctl owners list`"
        ));
    }
    lines
}

/// The owner's concerns joined on as many lines as keep each within
/// `ENTRY_CHARS`, every line naming the owner. A concern too long for a line
/// has one to itself, uncut.
fn owner_entry(near: &NearOwner<'_>) -> Vec<String> {
    let owner = one_line(near.owner);
    let room = ENTRY_CHARS.saturating_sub(owner.chars().count() + ": ".len());
    let mut joined: Vec<String> = Vec::new();
    for concern in near.concerns.iter().map(|concern| one_line(concern)) {
        match joined.last_mut() {
            Some(line) if line.chars().count() + "; ".len() + concern.chars().count() <= room => {
                line.push_str("; ");
                line.push_str(&concern);
            }
            _ => joined.push(concern),
        }
    }
    joined
        .iter()
        .map(|concerns| format!("{concerns}: {owner}"))
        .collect()
}

fn built(view: &Plan<'_>, task: u32) -> Built {
    let relative = note_path(task);
    let read = read_note(view.authored_dir, &relative);
    let note = Some(format!("{}{relative}", FlowPaths::new(view.slug).docs_dir));
    let unread = |problem: String| Built {
        note: note.clone(),
        problem,
        ..Built::default()
    };
    match read {
        Ok(NoteRead::Text(text)) => match run_note::parse(&text) {
            Ok(parsed) => Built {
                problem: match parsed.block {
                    NoteBlock::Malformed => parsed.reason,
                    _ => String::new(),
                },
                summary: parsed.summary,
                provides: parsed.provides,
                files: parsed.files_touched,
                note,
            },
            Err(err) => unread(err.to_string()),
        },
        Ok(NoteRead::Outside) => {
            unread("it resolves outside the flow's docs directory".to_string())
        }
        Err(err) => unread(format!("{err:#}")),
        Ok(NoteRead::Missing) => view
            .plan
            .attempts
            .iter()
            .rfind(|attempt| attempt.task == task)
            .map(|attempt| Built {
                summary: attempt.summary.clone(),
                provides: attempt.provides.clone(),
                files: attempt.files_touched.clone(),
                ..Built::default()
            })
            .unwrap_or_default(),
    }
}

/// What is wrong with the row's note, the concerns its file notes say it owns
/// and what its note provides, one line each.
fn offered(view: &Plan<'_>, row: &TaskRow, built: &Built) -> Vec<String> {
    let problem = (!built.problem.is_empty())
        .then(|| entry(&format!("Its note cannot be read: {}", built.problem)));
    let owned = view
        .tasks
        .file_notes
        .iter()
        .filter(|note| note.r#ref == row.r#ref)
        .filter_map(|note| {
            let concern = note.owned_concern().filter(|c| !c.trim().is_empty())?;
            Some(entry(&format!("owns {concern}: {}", note.file)))
        });
    let provided = built
        .provides
        .iter()
        .map(|p| entry(&format!("{} in {}: {}", p.symbol, p.path, p.usage)));
    problem.into_iter().chain(owned).chain(provided).collect()
}

fn files_line(files: &[String]) -> Option<String> {
    let shown: Vec<String> = files
        .iter()
        .take(MOST_FILES)
        .map(|file| code(&entry(file)))
        .collect();
    let left = files.len() - shown.len();
    let more = match left {
        0 => String::new(),
        left => format!(", and {left} more"),
    };
    (!shown.is_empty()).then(|| format!("Files: {}{more}", shown.join(", ")))
}

fn entry(text: &str) -> String {
    truncate_text(&one_line(text), ENTRY_CHARS).into_owned()
}

/// A bullet whose first part heads the rest.
fn nested(parts: &[String]) -> String {
    parts.join("\n  - ")
}
