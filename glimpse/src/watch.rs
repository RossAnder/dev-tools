//! Filesystem watch over `.claude` and `docs/flows`, used only as a wake-up signal for the
//! poller.
//!
//! One watcher holds several scopes: `.claude/flows` and `docs/flows` recursively, and
//! `.claude` itself non-recursively. Each path is watched once, since a second `watch` on one
//! path leaks a handle and doubles events on Windows.
//!
//! The watcher never decides what changed: it maps each raw event to a [`Wake`] naming how
//! much cached state the poller should evict, and the poller's own fingerprinting stays the
//! judge. Paths are matched against an allowlist, so lock churn, sidecars, temp files and
//! every other `.claude` entry wake nothing. The `on_wake` callback runs on notify's event
//! thread, so it must never block — a stalled callback stalls every later event.
//!
//! `Access` events are dropped because inotify reports every `open`, including glimpse's own
//! snapshot reads; waking on them would make each fetch schedule the next one.

use std::path::{Component, Path, PathBuf};

use notify::event::{ModifyKind, RenameMode};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tomlctl::{LedgerRef, layout};

/// How much of the poller's cache a filesystem event invalidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Wake {
    /// Only the named flow changed.
    Flow { slug: String },
    /// A repo-level file directly under `.claude` changed.
    Repo(RepoFile),
    /// A markdown file under `docs/flows/<slug>/` changed, or a directory there came or went.
    Authored { slug: String },
    /// Something unplaceable changed: evict everything, keep the watcher.
    All,
    /// The watch itself is suspect: evict everything and re-create the watcher.
    Rewatch,
}

/// The repo-level files under `.claude` that wake the poller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum RepoFile {
    Backlog,
    Inputs,
}

impl RepoFile {
    pub(crate) const ALL: [RepoFile; 2] = [RepoFile::Backlog, RepoFile::Inputs];

    /// The file's path relative to the repo root, where tomlctl keeps it.
    fn path(self) -> Option<PathBuf> {
        match self {
            RepoFile::Backlog => LedgerRef::Backlog.path(Path::new("")).ok(),
            RepoFile::Inputs => Some(tomlctl::inputs_path(Path::new(""))),
        }
    }

    fn named(name: &str) -> Option<RepoFile> {
        RepoFile::ALL.into_iter().find(|f| {
            f.path()
                .is_some_and(|path| path.file_name().is_some_and(|n| n == name))
        })
    }
}

/// The watched directories as notify reports them: canonical when possible, so event paths
/// strip cleanly.
#[derive(Debug, Clone)]
pub(crate) struct Roots {
    claude: PathBuf,
    flows: PathBuf,
    /// `docs/flows` beside `.claude`, derived from the canonical `.claude` rather than
    /// canonicalised itself, so it names one path whether or not it exists yet.
    authored: PathBuf,
}

impl Roots {
    pub(crate) fn new(claude_dir: &Path) -> Roots {
        let claude = canonical(claude_dir);
        let repo = claude.parent().unwrap_or(&claude);
        Roots {
            authored: layout::docs_flows_dir(repo),
            flows: canonical(&claude_dir.join(layout::store_name(layout::FLOWS_DIR))),
            claude,
        }
    }

    /// The `docs/flows` directory, watched and matched at exactly this path.
    pub(crate) fn authored(&self) -> &Path {
        &self.authored
    }
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Whether an event path names something arriving, leaving, or changing in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Motion {
    Arrive,
    Depart,
    Change,
}

/// The motion of the `index`th path of an event of `kind`; a two-path rename runs from the
/// first path to the second.
fn motion(kind: EventKind, index: usize) -> Motion {
    match kind {
        EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(RenameMode::To)) => {
            Motion::Arrive
        }
        EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
            Motion::Depart
        }
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) if index == 0 => Motion::Depart,
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => Motion::Arrive,
        _ => Motion::Change,
    }
}

/// Maps one notify event to a wake, or `None` when it should be ignored. An event whose paths
/// place in two different scopes, such as a cross-directory rename, is unplaceable.
pub(crate) fn classify(event: &notify::Result<notify::Event>, roots: &Roots) -> Option<Wake> {
    let event = match event {
        Ok(event) => event,
        Err(_) => return Some(Wake::Rewatch),
    };
    if event.need_rescan() {
        return Some(Wake::All);
    }
    if matches!(event.kind, EventKind::Access(_)) {
        return None;
    }
    let mut placed: Option<Wake> = None;
    for (index, path) in event.paths.iter().enumerate() {
        let Some(wake) = place(path, motion(event.kind, index), roots) else {
            continue;
        };
        if wake == Wake::Rewatch {
            return Some(Wake::Rewatch);
        }
        placed = Some(match placed {
            Some(prev) if prev != wake => Wake::All,
            _ => wake,
        });
    }
    placed
}

/// The wake one event path calls for, by the allowlist.
fn place(path: &Path, motion: Motion, roots: &Roots) -> Option<Wake> {
    if path == roots.flows || path == roots.claude || path == roots.authored {
        return (motion == Motion::Depart).then_some(Wake::Rewatch);
    }
    let name = path.file_name()?.to_str()?;
    if name.ends_with(".sha256") || name.starts_with(".tmp") {
        return None;
    }
    if let Ok(rel) = path.strip_prefix(&roots.authored) {
        return authored_wake(rel, name, motion);
    }
    if let Ok(rel) = path.strip_prefix(&roots.flows) {
        let mut parts = rel.components();
        let Component::Normal(slug) = parts.next()? else {
            return None;
        };
        let slug = slug.to_str()?.to_owned();
        return match parts.next() {
            Some(Component::Normal(_)) => Some(Wake::Flow { slug }),
            Some(_) => None,
            // The flow directory's own in-place change is a dir-entry modify that each
            // changed entry also reports.
            None => (motion != Motion::Change).then_some(Wake::Flow { slug }),
        };
    }
    let rel = path.strip_prefix(&roots.claude).ok()?;
    let mut parts = rel.components();
    match (parts.next()?, parts.next()) {
        (Component::Normal(entry), None) => RepoFile::named(entry.to_str()?).map(Wake::Repo),
        _ => None,
    }
}

/// The wake for `rel`, a path under `docs/flows` whose last component is `name`: a `.md` file
/// inside a flow's directory, or an extensionless entry (a directory) arriving or departing,
/// since a moved directory reports only itself. Any other file wakes nothing.
fn authored_wake(rel: &Path, name: &str, motion: Motion) -> Option<Wake> {
    let mut parts = rel.components();
    let Component::Normal(slug) = parts.next()? else {
        return None;
    };
    let slug = slug.to_str()?.to_owned();
    let inside = parts.next().is_some();
    let wakes = match Path::new(name).extension() {
        Some(ext) => ext == "md" && inside,
        None => motion != Motion::Change,
    };
    wakes.then_some(Wake::Authored { slug })
}

/// Watches `dir` recursively unless it is missing: `Ok(false)` then, not an error, since
/// the Windows backend reports a missing path as a generic error.
pub(crate) fn add_tree(watcher: &mut RecommendedWatcher, dir: &Path) -> notify::Result<bool> {
    if !dir.is_dir() {
        return Ok(false);
    }
    watcher.watch(dir, RecursiveMode::Recursive)?;
    Ok(true)
}

/// Starts the watch over `claude_dir`, whose `flows` directory must exist; the watcher stops
/// when dropped.
pub(crate) fn start(
    claude_dir: &Path,
    on_wake: impl Fn(Wake) + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let roots = Roots::new(claude_dir);
    let classify_roots = roots.clone();
    // `.claude/flows` is repo content, so a link below the root must not pull the watch
    // outside the flows tree.
    let config = notify::Config::default().with_follow_symlinks(false);
    let mut watcher = RecommendedWatcher::new(
        move |event: notify::Result<notify::Event>| {
            if let Some(wake) = classify(&event, &classify_roots) {
                on_wake(wake);
            }
        },
        config,
    )?;
    watcher.watch(&roots.flows, RecursiveMode::Recursive)?;
    watcher.watch(&roots.claude, RecursiveMode::NonRecursive)?;
    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use notify::event::{
        AccessKind, AccessMode, CreateKind, DataChange, Flag, ModifyKind, RemoveKind, RenameMode,
    };
    use notify::{Event, EventKind};

    use super::*;

    fn claude() -> PathBuf {
        PathBuf::from("/repo/.claude")
    }

    fn root() -> PathBuf {
        claude().join("flows")
    }

    fn roots() -> Roots {
        Roots {
            claude: claude(),
            flows: root(),
            authored: docs(),
        }
    }

    fn docs() -> PathBuf {
        PathBuf::from("/repo/docs/flows")
    }

    fn authored(slug: &str) -> Option<Wake> {
        Some(Wake::Authored { slug: slug.into() })
    }

    #[test]
    fn a_note_under_docs_flows_wakes_its_flow_and_other_files_wake_nothing() {
        let note = docs().join("a").join("notes").join("run").join("task-1.md");
        assert_eq!(classify(&event(write(), note), &roots()), authored("a"));
        let to = EventKind::Modify(ModifyKind::Name(RenameMode::To));
        assert_eq!(
            classify(&event(to, docs().join("a").join("brief.md")), &roots()),
            authored("a"),
            "the rename that lands a save"
        );
        for path in [
            docs().join("a").join("notes").join("scratch.txt"),
            docs().join("a").join("brief.md.tmp"),
            docs().join("README.md"),
            PathBuf::from("/repo/docs/other.md"),
        ] {
            assert_eq!(
                classify(&event(write(), path.clone()), &roots()),
                None,
                "{path:?}"
            );
        }
    }

    #[test]
    fn a_directory_under_docs_flows_wakes_only_when_it_moves() {
        let notes = docs().join("a").join("notes");
        let created = EventKind::Create(CreateKind::Folder);
        assert_eq!(
            classify(&event(created, notes.clone()), &roots()),
            authored("a")
        );
        let removed = EventKind::Remove(RemoveKind::Folder);
        assert_eq!(
            classify(&event(removed, docs().join("a")), &roots()),
            authored("a")
        );
        let any = EventKind::Modify(ModifyKind::Any);
        assert_eq!(classify(&event(any, notes), &roots()), None);
        let removed = EventKind::Remove(RemoveKind::Folder);
        assert_eq!(
            classify(&event(removed, docs()), &roots()),
            Some(Wake::Rewatch),
            "its watch is gone"
        );
    }

    fn event(kind: EventKind, path: PathBuf) -> notify::Result<Event> {
        Ok(Event::new(kind).add_path(path))
    }

    fn write() -> EventKind {
        EventKind::Modify(ModifyKind::Data(DataChange::Content))
    }

    #[test]
    fn access_is_ignored() {
        let open = EventKind::Access(AccessKind::Open(AccessMode::Read));
        assert_eq!(
            classify(&event(open, root().join("a/tasks.toml")), &roots()),
            None
        );
    }

    #[test]
    fn rename_into_a_flow_names_that_flow() {
        let to = EventKind::Modify(ModifyKind::Name(RenameMode::To));
        let got = classify(&event(to, root().join("a").join("tasks.toml")), &roots());
        assert_eq!(got, Some(flow("a")));
    }

    fn flow(slug: &str) -> Wake {
        Wake::Flow { slug: slug.into() }
    }

    #[test]
    fn a_flow_wake_names_the_flow_of_any_entry_under_it() {
        assert_eq!(
            classify(
                &event(write(), root().join("a").join("sub").join("x.toml")),
                &roots()
            ),
            Some(flow("a")),
            "a deeper path names its flow"
        );
        let both = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path(root().join("a").join("one.toml"))
            .add_path(root().join("a").join("two.toml"));
        assert_eq!(
            classify(&Ok(both), &roots()),
            Some(flow("a")),
            "two entries of one flow wake that flow"
        );
        let across = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path(root().join("a").join("one.toml"))
            .add_path(root().join("b").join("one.toml"));
        assert_eq!(classify(&Ok(across), &roots()), Some(Wake::All));
    }

    #[test]
    fn the_flow_dir_itself_wakes_the_whole_flow_only_when_it_moves() {
        let dir = root().join("a");
        let created = EventKind::Create(CreateKind::Folder);
        assert_eq!(
            classify(&event(created, dir.clone()), &roots()),
            Some(flow("a"))
        );
        let removed = EventKind::Remove(RemoveKind::Folder);
        assert_eq!(
            classify(&event(removed, dir.clone()), &roots()),
            Some(flow("a"))
        );
        let any = EventKind::Modify(ModifyKind::Any);
        assert_eq!(
            classify(&event(any, dir), &roots()),
            None,
            "a dir-entry modify"
        );
    }

    #[test]
    fn a_path_outside_every_scope_is_ignored() {
        let kind = EventKind::Modify(ModifyKind::Any);
        let got = classify(
            &event(kind, PathBuf::from("/elsewhere/a/tasks.toml")),
            &roots(),
        );
        assert_eq!(got, None);
    }

    #[test]
    fn a_rescan_wakes_everything() {
        let rescan = Event::new(EventKind::Other)
            .add_path(root().join("a").join("tasks.toml"))
            .set_flag(Flag::Rescan);
        assert_eq!(classify(&Ok(rescan), &roots()), Some(Wake::All));
    }

    #[test]
    fn an_error_rewatches() {
        let err = notify::Error::generic("watch lost");
        assert_eq!(classify(&Err(err), &roots()), Some(Wake::Rewatch));
    }

    #[test]
    fn removing_the_root_rewatches() {
        let remove = EventKind::Remove(RemoveKind::Folder);
        assert_eq!(
            classify(&event(remove, root()), &roots()),
            Some(Wake::Rewatch)
        );
    }

    #[test]
    fn a_backlog_write_wakes_the_repo_scope_not_all() {
        let backlog = claude().join("backlog.toml");
        assert_eq!(
            classify(&event(write(), backlog.clone()), &roots()),
            Some(Wake::Repo(RepoFile::Backlog))
        );
        let to = EventKind::Modify(ModifyKind::Name(RenameMode::To));
        assert_eq!(
            classify(&event(to, backlog), &roots()),
            Some(Wake::Repo(RepoFile::Backlog)),
            "the rename that lands a temp-file write"
        );
        assert_eq!(
            classify(&event(write(), claude().join("inputs.toml")), &roots()),
            Some(Wake::Repo(RepoFile::Inputs))
        );
        assert_eq!(
            classify(&event(write(), claude().join("settings.json")), &roots()),
            None,
            "not on the allowlist"
        );
    }

    #[test]
    fn a_lock_file_event_is_ignored() {
        let any = EventKind::Modify(ModifyKind::Any);
        for path in [
            claude().join(".locks"),
            claude().join(".locks").join("backlog.toml.lock"),
            claude().join("worktrees"),
            root(),
        ] {
            assert_eq!(
                classify(&event(any, path.clone()), &roots()),
                None,
                "{path:?}"
            );
        }
    }

    #[test]
    fn a_sidecar_or_temp_name_is_ignored() {
        for path in [
            claude().join(".tmpAb12Cd"),
            claude().join("backlog.toml.sha256"),
            root().join("a").join("tasks.toml.sha256"),
        ] {
            assert_eq!(
                classify(&event(write(), path.clone()), &roots()),
                None,
                "{path:?}"
            );
        }
        let from_tmp = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path(claude().join(".tmpQ9"))
            .add_path(claude().join("backlog.toml"));
        assert_eq!(
            classify(&Ok(from_tmp), &roots()),
            Some(Wake::Repo(RepoFile::Backlog)),
            "a rename matches on its final name"
        );
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glimpse-watch-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".claude").join("flows").join("a")).unwrap();
        canonical(&dir.join(".claude"))
    }

    /// Waits up to 5 s for `want`, ignoring any other wake that arrives first.
    fn expect_wake(rx: &mpsc::Receiver<Wake>, want: &Wake, what: &str) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(wake) if wake == *want => return,
                Ok(_) => {}
                Err(_) => break,
            }
        }
        panic!("no {want:?} within 5 s after {what}");
    }

    /// Discards wakes until none has arrived for 500 ms.
    fn drain_until_quiet(rx: &mpsc::Receiver<Wake>) {
        while rx.recv_timeout(Duration::from_millis(500)).is_ok() {}
    }

    #[test]
    fn live_writes_wake_their_flow() {
        let claude = scratch("flow");
        let flows = claude.join("flows");
        let (tx, rx) = mpsc::channel();
        let watcher = start(&claude, move |wake| {
            let _ = tx.send(wake);
        })
        .unwrap();
        let tasks = flows.join("a").join("tasks.toml");
        let flow_a = flow("a");

        let tmp = flows.join("a").join(".tmpAb12");
        fs::write(&tmp, "x = 1\n").unwrap();
        fs::rename(&tmp, &tasks).unwrap();
        expect_wake(&rx, &flow_a, "a rename");

        drain_until_quiet(&rx);
        fs::write(&tasks, "x = 2\n").unwrap();
        expect_wake(&rx, &flow_a, "an in-place write");

        drop(watcher);
        let _ = fs::remove_dir_all(claude.parent().unwrap());
    }

    #[test]
    fn live_repo_writes_wake_the_repo_scope() {
        let claude = scratch("repo");
        let (tx, rx) = mpsc::channel();
        let watcher = start(&claude, move |wake| {
            let _ = tx.send(wake);
        })
        .unwrap();

        fs::write(claude.join("backlog.toml"), "x = 1\n").unwrap();
        expect_wake(&rx, &Wake::Repo(RepoFile::Backlog), "a backlog write");

        drop(watcher);
        let _ = fs::remove_dir_all(claude.parent().unwrap());
    }

    #[test]
    fn live_note_writes_under_an_added_docs_tree_wake_their_flow() {
        let claude = scratch("authored");
        let (tx, rx) = mpsc::channel();
        let mut watcher = start(&claude, move |wake| {
            let _ = tx.send(wake);
        })
        .unwrap();
        let docs = Roots::new(&claude).authored().to_path_buf();
        assert!(!add_tree(&mut watcher, &docs).unwrap(), "missing");

        let notes = docs.join("a").join("notes");
        fs::create_dir_all(&notes).unwrap();
        assert!(add_tree(&mut watcher, &docs).unwrap());
        drain_until_quiet(&rx);
        fs::write(notes.join("lens.md"), "# Lens\n").unwrap();
        let wake = Wake::Authored { slug: "a".into() };
        expect_wake(&rx, &wake, "a note write");

        drop(watcher);
        let _ = fs::remove_dir_all(claude.parent().unwrap());
    }
}
