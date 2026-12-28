//! The worker view's `## What you can use` section: what the tasks this one
//! waited on built, what the unfinished rows beside it are to build, what the
//! finished ones own and provide, and the project's recorded owners, gathered
//! by owner file. All but the first are chosen by the telling words they share
//! with the row.
//!
//! A task's run note is read from disk first, since `plan run notes` records
//! an attempt only after the launch that wrote the note has ended. A note that
//! cannot be read is one line in the section, never a failed view.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{Plan, bullets, code};
use crate::concern_owners::{self, NearOwner, top_folder};
use crate::convert::{one_line, telling_words};
use crate::generated::path_key;
use crate::io::repo_or_cwd_root;
use crate::output::truncate_text;
use crate::plan::claims::{FlowPaths, overlaps_folded};
use crate::plan::emit::EXECUTORS;
use crate::plan::holders::unfinished_beside;
use crate::plan::run_note;
use crate::plan::run_notes::{NoteRead, note_path, read_note};
use crate::plan::schema::{NoteBlock, Provides};
use crate::tasks::schema::{Status, Store, TaskRow};

const MOST_NEEDS: usize = 8;
const MOST_FILES: usize = 6;
const MOST_PLANNED: usize = 5;
const MOST_OWNERS: usize = 5;
const ENTRY_CHARS: usize = 200;
/// The rare words a finished row shares with the task to keep its full lines.
const RARE_SHARED: usize = 2;

/// The telling words of the viewed row's text, and how many of the flow's tasks
/// use each telling word.
struct Telling {
    own: BTreeSet<String>,
    users: BTreeMap<String, usize>,
    tasks: usize,
}

impl Telling {
    fn of(tasks: &Store, row: &TaskRow) -> Self {
        let mut users = BTreeMap::new();
        for task in &tasks.items {
            for word in task_words(tasks, task) {
                *users.entry(word).or_default() += 1;
            }
        }
        Self {
            own: task_words(tasks, row),
            users,
            tasks: tasks.items.len(),
        }
    }

    /// For each word of `words` the row's text shares, how many tasks use it.
    fn shared<'a>(&'a self, words: &'a BTreeSet<String>) -> impl Iterator<Item = usize> + 'a {
        self.own
            .intersection(words)
            .filter_map(|word| self.users.get(word).copied())
    }

    /// The sum of ln(tasks / users) over the shared words, in millionths, so
    /// that equal sums compare equal whatever order they were added in.
    fn closeness(&self, words: &BTreeSet<String>) -> u64 {
        let sum: f64 = self
            .shared(words)
            .map(|users| (self.tasks as f64 / users as f64).ln())
            .sum();
        (sum * 1e6).round() as u64
    }

    /// How many shared words at most a tenth of the tasks use, or at most two
    /// tasks in a small flow.
    fn rare(&self, words: &BTreeSet<String>) -> usize {
        self.shared(words)
            .filter(|users| *users <= (self.tasks / 10).max(2))
            .count()
    }
}

fn task_words(tasks: &Store, task: &TaskRow) -> BTreeSet<String> {
    let outcome = tasks
        .spec_for(&task.r#ref)
        .map_or("", |spec| spec.outcome.as_str());
    let files = task.files.iter().map(String::as_str);
    words(&[&task.title, outcome], files)
}

/// The telling words of `texts` and of the names of `files`, their folders left
/// out.
fn words<'a>(texts: &[&str], files: impl Iterator<Item = &'a str>) -> BTreeSet<String> {
    let names = files.filter_map(|file| Path::new(file).file_name()?.to_str());
    let all: Vec<&str> = texts.iter().copied().chain(names).collect();
    telling_words(&all.join(" "))
}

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
    let telling = Telling::of(&view.tasks, row);
    let mut section = String::new();
    bullets(
        &mut section,
        "Built by the tasks this one waited on",
        &need_lines(view, row, shown),
    );
    bullets(
        &mut section,
        "Planned beside this task",
        &planned_lines(view, row, &telling),
    );
    bullets(
        &mut section,
        "Finished beside this task",
        &finished_lines(view, row, shown, &telling),
    );
    bullets(
        &mut section,
        "Recorded owners nearby",
        &owner_lines(row, &telling),
    );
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

/// The closest unfinished rows of the row's milestone. No status is given: a
/// worker marks its row only after reading this view, so none says who runs.
fn planned_lines(view: &Plan<'_>, row: &TaskRow, telling: &Telling) -> Vec<String> {
    if row.milestone.is_empty() {
        return Vec::new();
    }
    let mut planned = unfinished_beside(&view.tasks, row);
    planned.sort_by_cached_key(|other| Reverse(telling.closeness(&task_words(&view.tasks, other))));
    let mut lines: Vec<String> = planned
        .iter()
        .take(MOST_PLANNED)
        .map(|other| {
            let mut parts = vec![heading(other)];
            if let Some(spec) = view.tasks.spec_for(&other.r#ref)
                && !spec.outcome.trim().is_empty()
            {
                parts.push(entry(&spec.outcome));
            }
            parts.extend(owned(view, other));
            nested(&parts)
        })
        .collect();
    let left = planned.len().saturating_sub(MOST_PLANNED);
    if left > 0 {
        let list = format!(
            "tomlctl tasks list --slug {} --where milestone={} --where-not status=done \
             --select id,title --lines",
            view.slug, row.milestone
        );
        lines.push(format!("{left} more, listed by {}", code(&list)));
    }
    lines
}

/// The other done rows of the row's milestone that hold a file of its kind and
/// own or provide something, less the needs already `shown`.
fn finished_lines(view: &Plan<'_>, row: &TaskRow, shown: &[u32], telling: &Telling) -> Vec<String> {
    view.tasks
        .items
        .iter()
        .filter(|other| other.id != row.id && !shown.contains(&other.id))
        .filter(|other| other.status == Status::Done)
        .filter(|other| !row.milestone.is_empty() && other.milestone == row.milestone)
        .filter(|other| share_a_kind(&row.files, &other.files))
        .filter_map(|other| {
            let built = built(view, other.id);
            let offered = offered(view, other, &built);
            if offered.is_empty() {
                return None;
            }
            let mut parts = vec![heading(other)];
            if telling.rare(&task_words(&view.tasks, other)) >= RARE_SHARED {
                parts.extend(offered);
                return Some(nested(&parts));
            }
            parts.extend(unread(&built));
            parts.extend(names_by_file(&built.provides));
            parts.extend(owned(view, other));
            Some(parts.join("; "))
        })
        .collect()
}

/// Whether a path of `a` and one of `b` overlap, or lie under one top folder
/// and have one extension. A path with none may be a folder, which can hold any
/// kind.
fn share_a_kind(a: &[String], b: &[String]) -> bool {
    let b: Vec<String> = b.iter().map(|path| path_key(path)).collect();
    let extension = |key: &str| Path::new(key).extension().map(|kind| kind.to_owned());
    a.iter().map(|path| path_key(path)).any(|a| {
        b.iter().any(|b| {
            overlaps_folded(&a, b)
                || top_folder(&a) == top_folder(b)
                    && match (extension(&a), extension(b)) {
                        (Some(a), Some(b)) => a == b,
                        _ => true,
                    }
        })
    })
}

/// The names provided in each file, one text a file.
fn names_by_file(provides: &[Provides]) -> Vec<String> {
    let mut files: Vec<(&str, Vec<String>)> = Vec::new();
    for provided in provides {
        let name = entry(&provided.symbol);
        match files.iter_mut().find(|(path, _)| *path == provided.path) {
            Some((_, names)) => names.push(name),
            None => files.push((&provided.path, vec![name])),
        }
    }
    files
        .iter()
        .map(|(path, names)| format!("{}: {}", entry(path), names.join(", ")))
        .collect()
}

/// The closest owner files, each as close as its closest entry. A malformed
/// record gives nothing here, since the row's `Owners` list already names the
/// problem.
fn owner_lines(row: &TaskRow, telling: &Telling) -> Vec<String> {
    let Ok(root) = repo_or_cwd_root() else {
        return Vec::new();
    };
    let entries = concern_owners::load(&root).unwrap_or_default();
    let mut near = concern_owners::near(&entries, &row.files);
    near.sort_by_cached_key(|owner| {
        let closest = owner.entries.iter().map(|entry| {
            let file = std::iter::once(owner.owner);
            telling.closeness(&words(&[&entry.concern, &entry.symbol], file))
        });
        Reverse(closest.max())
    });
    let mut lines: Vec<String> = near
        .iter()
        .take(MOST_OWNERS)
        .flat_map(|owner| owner_entry(&root, owner))
        .collect();
    let left = near.len().saturating_sub(MOST_OWNERS);
    if left > 0 {
        lines.push(format!(
            "{left} more files, listed by \
             `tomlctl owners list --template '{{concern}}: {{owner}} {{symbol}} (stale: {{stale}})'`"
        ));
    }
    lines
}

/// The lines of one owner file: its concerns gathered by the owner text each
/// prints, which differs with the symbol recorded.
fn owner_entry(root: &Path, near: &NearOwner<'_>) -> Vec<String> {
    let mut gathered: Vec<(String, Vec<String>)> = Vec::new();
    for entry in &near.entries {
        let owner = one_line(&entry.shown(root, near.owner));
        let concern = one_line(&entry.concern);
        match gathered.iter_mut().find(|(held, _)| *held == owner) {
            Some((_, concerns)) => concerns.push(concern),
            None => gathered.push((owner, vec![concern])),
        }
    }
    gathered
        .into_iter()
        .flat_map(|(owner, concerns)| concern_lines(&owner, concerns))
        .collect()
}

/// The concerns joined on as many lines as keep each within `ENTRY_CHARS`,
/// every line naming `owner`. A concern too long for a line has one to itself,
/// uncut.
fn concern_lines(owner: &str, concerns: Vec<String>) -> Vec<String> {
    let room = ENTRY_CHARS.saturating_sub(owner.chars().count() + ": ".len());
    let mut joined: Vec<String> = Vec::new();
    for concern in concerns {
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
            .latest_attempt(task)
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
    let provided = built
        .provides
        .iter()
        .map(|p| entry(&format!("{} in {}: {}", p.symbol, p.path, p.usage)));
    unread(built)
        .into_iter()
        .chain(owned(view, row))
        .chain(provided)
        .collect()
}

fn unread(built: &Built) -> Option<String> {
    (!built.problem.is_empty())
        .then(|| entry(&format!("Its note cannot be read: {}", built.problem)))
}

fn owned(view: &Plan<'_>, row: &TaskRow) -> Vec<String> {
    view.tasks
        .file_notes
        .iter()
        .filter(|note| note.r#ref == row.r#ref)
        .filter_map(|note| {
            let concern = note.owned_concern().filter(|c| !c.trim().is_empty())?;
            Some(entry(&format!("owns {concern}: {}", note.file)))
        })
        .collect()
}

fn heading(row: &TaskRow) -> String {
    entry(&format!("{}: {}", row.id, row.title))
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
