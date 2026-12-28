//! The task DAG engine — Kahn rounds, cycles, closures, frontier, file overlap and milestone groups.
//!
//! Owns its own `Node` and the one conversion into it, so a stored row reaches
//! the engine through a single seam and every id handed back is a task id,
//! never an internal position.
//!
//! In-degree is `needs ∪ coupling`; a shared file is advisory and never an
//! edge. Ascending task id breaks every tie — seeds, rounds, successor
//! decrements, pair lists — so two runs over one store agree byte for byte.
//!
//! Reachability is one fixed-width bit row per node, OR-folded along the
//! topological order, which is where the node cap comes from.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow, bail};

use super::schema::{Status, TaskRow, unknown_task};
use crate::errors::{ErrorKind, TaggedError, tagged_err};
use crate::plan::claims::overlaps;

/// Reachability is `[u64; WORDS]` per node; widening the cap costs a word per
/// 64 tasks and nothing else.
const MAX_NODES: usize = 512;
const WORDS: usize = MAX_NODES / 64;

type Bits = [u64; WORDS];

/// One task as the engine sees it. `milestone` is the raw store spelling — an
/// author-chosen group id the engine only ever compares.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) id: u32,
    pub(crate) files: Vec<String>,
    pub(crate) needs: Vec<u32>,
    pub(crate) coupling: Vec<u32>,
    pub(crate) status: Status,
    pub(crate) milestone: String,
}

impl From<&TaskRow> for Node {
    fn from(row: &TaskRow) -> Self {
        Self {
            id: row.id,
            files: row.files.clone(),
            needs: row.needs.clone(),
            coupling: row.coupling.clone(),
            status: row.status,
            milestone: row.milestone.clone(),
        }
    }
}

/// What a stored state means to a wave: `Pending` can still enter one, `Done`
/// is behind it, and `Stalled` is neither — no wave clears it, so a dependent
/// behind one waits forever. The mapping is exhaustive, so a new `Status`
/// variant is a compile error here rather than a silent third reading.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    Pending,
    Done,
    Stalled,
}

impl Standing {
    fn of(status: Status) -> Self {
        match status {
            Status::Pending => Self::Pending,
            Status::Done => Self::Done,
            Status::InProgress | Status::Failed | Status::Deferred | Status::Parked => {
                Self::Stalled
            }
        }
    }
}

/// The only route from stored rows into the engine — a verb that builds `Node`
/// itself can silently disagree with its siblings about what the graph sees.
pub(crate) fn nodes_of(rows: &[TaskRow]) -> Vec<Node> {
    rows.iter().map(Node::from).collect()
}

/// A graph the store cannot form is a `tasks check` finding, not a tool fault.
/// An error already tagged with a kind keeps it.
pub(crate) fn refuse(err: anyhow::Error) -> anyhow::Error {
    if err.downcast_ref::<TaggedError>().is_some() {
        return err;
    }
    tagged_err(ErrorKind::Validation, None, err.to_string())
}

/// Whether the nodes handed to `build_or_refuse` are the store as it stands or
/// the store a write would leave behind — the refusal says which.
#[derive(Clone, Copy)]
pub(crate) enum Tense {
    Stored,
    Candidate,
}

/// The builder a verb runs when a dangling edge or a cycle leaves it no answer
/// to give, `subject` naming what is refused — shared so the verbs cannot drift
/// apart on what a cycle means.
pub(crate) fn build_or_refuse<'a>(
    nodes: &'a [Node],
    subject: &str,
    tense: Tense,
) -> Result<Graph<'a>> {
    let graph = Graph::build(nodes).map_err(refuse)?;

    let cycle = graph.cycle_members();
    if !cycle.is_empty() {
        let members: Vec<String> = cycle.iter().map(u32::to_string).collect();
        let contains = match tense {
            Tense::Stored => "contains",
            Tense::Candidate => "would contain",
        };
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "refusing {subject}: the dependency graph {contains} a cycle through tasks {}",
                members.join(", ")
            ),
        ));
    }

    Ok(graph)
}

/// A ready task withheld because an in-flight task already claims one of its
/// files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Held {
    pub(crate) id: u32,
    pub(crate) blocked_on_file: String,
    pub(crate) holder: u32,
}

/// A pending task no wave can ever reach. `blocker` is the nearest ancestor
/// that is neither done, nor pending, nor declared in flight — the row a human
/// has to move, which an intermediate pending row is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Blocked {
    pub(crate) id: u32,
    pub(crate) blocker: u32,
    pub(crate) blocker_status: Status,
}

/// `ready` excludes everything in `held` — it is the dispatchable set, not the
/// unblocked set. `next` is the wave behind both. `blocked` names what none of
/// the three can ever hold, so an exhausted frontier still separates a finished
/// graph from a stalled one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Frontier {
    pub(crate) ready: Vec<u32>,
    pub(crate) held: Vec<Held>,
    pub(crate) next: Vec<u32>,
    pub(crate) blocked: Vec<Blocked>,
}

/// `maximal` is the group's antichain under reachability, the ids nothing
/// else in the group depends on. `valid_cut` covers this group unioned
/// with every earlier one, so an invalid prefix can be repaired by a later
/// group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Group {
    pub(crate) id: String,
    pub(crate) members: Vec<u32>,
    pub(crate) maximal: Vec<u32>,
    pub(crate) valid_cut: bool,
}

#[derive(Debug)]
struct Reach {
    up: Vec<Bits>,
    down: Vec<Bits>,
}

#[derive(Debug)]
pub(crate) struct Graph<'a> {
    /// Sorted ascending by id, so a position and its id sort alike and every
    /// ascending walk over positions is an ascending walk over ids.
    nodes: Vec<&'a Node>,
    pos: BTreeMap<u32, usize>,
    preds: Vec<Vec<usize>>,
    succs: Vec<Vec<usize>>,
    rounds: Vec<Vec<usize>>,
    residual: Vec<usize>,
    /// `None` when Kahn left a residue: reachability is undefined through a
    /// cycle, and a partial answer would be worse than an error.
    reach: Option<Reach>,
}

impl<'a> Graph<'a> {
    /// Rejects a duplicate id and an edge naming an absent task — both leave
    /// the graph ambiguous, and `check` reports each from the store before it
    /// reaches here. A cycle is not rejected: `cycle_members` is how callers
    /// diagnose one.
    pub(crate) fn build(nodes: &'a [Node]) -> Result<Self> {
        if nodes.len() > MAX_NODES {
            bail!("graph exceeds {MAX_NODES} tasks");
        }
        let mut ordered: Vec<&Node> = nodes.iter().collect();
        ordered.sort_by_key(|n| n.id);

        let mut pos = BTreeMap::new();
        for (p, node) in ordered.iter().enumerate() {
            if pos.insert(node.id, p).is_some() {
                bail!("duplicate task id {}", node.id);
            }
        }

        let n = ordered.len();
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (p, node) in ordered.iter().enumerate() {
            let mut seen = BTreeSet::new();
            for dep in node.needs.iter().chain(node.coupling.iter()) {
                let d = *pos
                    .get(dep)
                    .ok_or_else(|| anyhow!("task {} depends on absent task {dep}", node.id))?;
                if seen.insert(d) {
                    preds[p].push(d);
                    succs[d].push(p);
                }
            }
            preds[p].sort_unstable();
        }

        let (rounds, residual) = layered_kahn(n, &preds, &succs);
        let reach = residual
            .is_empty()
            .then(|| reachability(n, &preds, &succs, &rounds));

        Ok(Self {
            nodes: ordered,
            pos,
            preds,
            succs,
            rounds,
            residual,
            reach,
        })
    }

    /// Layers in dependency order, each sorted ascending. Empty for a graph
    /// that is entirely a cycle.
    pub(crate) fn kahn_rounds(&self) -> Vec<Vec<u32>> {
        self.rounds
            .iter()
            .map(|round| round.iter().map(|p| self.nodes[*p].id).collect())
            .collect()
    }

    /// One simple cycle, sorted ascending — not the whole residue, which also
    /// holds the tasks stranded downstream of it. Empty when acyclic.
    pub(crate) fn cycle_members(&self) -> Vec<u32> {
        cycle_within(&self.residual, &self.succs)
            .iter()
            .map(|p| self.nodes[*p].id)
            .collect()
    }

    /// Transitive dependencies of `id`, inclusive of `id`.
    pub(crate) fn closure_up(&self, id: u32) -> Result<Vec<u32>> {
        let p = self.position(id)?;
        Ok(self.ids(&self.reach()?.up[p]))
    }

    /// Transitive dependents of `id`, inclusive of `id`.
    pub(crate) fn closure_down(&self, id: u32) -> Result<Vec<u32>> {
        let p = self.position(id)?;
        Ok(self.ids(&self.reach()?.down[p]))
    }

    pub(crate) fn frontier(&self, in_flight: &[u32]) -> Result<Frontier> {
        let n = self.nodes.len();
        let mut claimed = vec![false; n];
        let mut holders: Vec<usize> = Vec::new();
        for id in in_flight {
            let p = self.position(*id)?;
            if !claimed[p] {
                claimed[p] = true;
                holders.push(p);
            }
        }
        holders.sort_unstable();

        let mut ready = Vec::new();
        let mut held = Vec::new();
        let mut wave = claimed.clone();
        for p in 0..n {
            if claimed[p] || !self.is_pending(p) {
                continue;
            }
            if !self.preds[p].iter().all(|d| self.is_done(*d)) {
                continue;
            }
            wave[p] = true;
            match self.first_claim(p, &holders) {
                Some((holder, file)) => held.push(Held {
                    id: self.nodes[p].id,
                    blocked_on_file: file,
                    holder,
                }),
                None => ready.push(self.nodes[p].id),
            }
        }

        let mut next = Vec::new();
        let mut blocked = Vec::new();
        for p in 0..n {
            if wave[p] || !self.is_pending(p) {
                continue;
            }
            // A stalled predecessor fails the `reachable` test below too, so
            // this only names an exclusion the wave already made.
            if let Some((blocker, blocker_status)) = self.first_stall(p, &wave) {
                blocked.push(Blocked {
                    id: self.nodes[p].id,
                    blocker,
                    blocker_status,
                });
                continue;
            }
            let reachable = self.preds[p]
                .iter()
                .filter(|d| !self.is_done(**d))
                .all(|d| wave[*d]);
            if reachable {
                next.push(self.nodes[p].id);
            }
        }

        Ok(Frontier {
            ready,
            held,
            next,
            blocked,
        })
    }

    /// Pairs claiming a common path with no directed path either way — a claim
    /// two agents could take at once. A folder entry claims every path beneath it.
    pub(crate) fn overlap_pairs(&self) -> Result<Vec<(u32, u32)>> {
        let reach = self.reach()?;
        let mut pairs = Vec::new();
        for a in 0..self.nodes.len() {
            for b in (a + 1)..self.nodes.len() {
                if bits_has(&reach.down[a], b) || bits_has(&reach.down[b], a) {
                    continue;
                }
                let shared = self.nodes[a]
                    .files
                    .iter()
                    .any(|x| self.nodes[b].files.iter().any(|y| overlaps(x, y)));
                if shared {
                    pairs.push((self.nodes[a].id, self.nodes[b].id));
                }
            }
        }
        Ok(pairs)
    }

    /// `order` is the store's milestone order; a task whose `milestone`
    /// names no entry there belongs to no group and appears in none.
    pub(crate) fn groups(&self, order: &[String]) -> Result<Vec<Group>> {
        let reach = self.reach()?;
        let mut prefix: Bits = [0; WORDS];
        let mut prefix_up: Bits = [0; WORDS];
        let mut groups = Vec::new();

        for id in order {
            let members: Vec<usize> = (0..self.nodes.len())
                .filter(|p| self.nodes[*p].milestone == *id)
                .collect();
            for p in &members {
                bits_set(&mut prefix, *p);
                let up = reach.up[*p];
                bits_or(&mut prefix_up, &up);
            }
            let maximal = members
                .iter()
                .filter(|p| {
                    !members
                        .iter()
                        .any(|q| q != *p && bits_has(&reach.down[**p], *q))
                })
                .map(|p| self.nodes[*p].id)
                .collect();
            groups.push(Group {
                id: id.clone(),
                members: members.iter().map(|p| self.nodes[*p].id).collect(),
                maximal,
                valid_cut: bits_subset(&prefix_up, &prefix),
            });
        }
        Ok(groups)
    }

    fn reach(&self) -> Result<&Reach> {
        self.reach.as_ref().ok_or_else(|| {
            let members: Vec<String> = self.cycle_members().iter().map(u32::to_string).collect();
            anyhow!("graph contains a cycle: {}", members.join(", "))
        })
    }

    fn position(&self, id: u32) -> Result<usize> {
        self.pos.get(&id).copied().ok_or_else(|| unknown_task(id))
    }

    fn is_pending(&self, p: usize) -> bool {
        Standing::of(self.nodes[p].status) == Standing::Pending
    }

    fn is_done(&self, p: usize) -> bool {
        Standing::of(self.nodes[p].status) == Standing::Done
    }

    /// Lowest holder id first, then the lexicographically first of this task's
    /// own entries that overlaps one of the holder's, a folder entry owning
    /// every path beneath it, so a task blocked on several claims always names
    /// the same one.
    fn first_claim(&self, p: usize, holders: &[usize]) -> Option<(u32, String)> {
        let mine: BTreeSet<&str> = self.nodes[p].files.iter().map(String::as_str).collect();
        for h in holders {
            let theirs = &self.nodes[*h].files;
            if let Some(file) = mine.iter().find(|x| theirs.iter().any(|y| overlaps(x, y))) {
                return Some((self.nodes[*h].id, (*file).to_string()));
            }
        }
        None
    }

    /// Lowest predecessor id first at every level, so a task behind several
    /// stalls always names the same one. A pending predecessor outside the wave
    /// is followed rather than reported: it is waiting itself, so the row a
    /// human has to move is the stall behind it.
    fn first_stall(&self, p: usize, wave: &[bool]) -> Option<(u32, Status)> {
        let mut seen = vec![false; self.nodes.len()];
        self.stall_above(p, wave, &mut seen)
    }

    fn stall_above(&self, p: usize, wave: &[bool], seen: &mut [bool]) -> Option<(u32, Status)> {
        if std::mem::replace(&mut seen[p], true) {
            return None;
        }
        for d in &self.preds[p] {
            if wave[*d] {
                continue;
            }
            match Standing::of(self.nodes[*d].status) {
                Standing::Done => continue,
                Standing::Stalled => return Some((self.nodes[*d].id, self.nodes[*d].status)),
                Standing::Pending => {
                    if let Some(found) = self.stall_above(*d, wave, seen) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }

    fn ids(&self, bits: &Bits) -> Vec<u32> {
        (0..self.nodes.len())
            .filter(|p| bits_has(bits, *p))
            .map(|p| self.nodes[p].id)
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    White,
    Grey,
    Black,
}

/// Seeds ascending, emits each round sorted, decrements successors ascending —
/// one O(V+E) pass giving both a stable total order and a stable batch
/// structure. Positions left unemitted are the cycles and whatever they strand.
/// Positional so `items clusters` can share it over ledger-item indices.
pub(crate) fn layered_kahn(
    n: usize,
    preds: &[Vec<usize>],
    succs: &[Vec<usize>],
) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut indeg: Vec<usize> = preds.iter().map(Vec::len).collect();
    let mut emitted = vec![false; n];
    let mut rounds: Vec<Vec<usize>> = Vec::new();
    let mut current: Vec<usize> = (0..n).filter(|p| indeg[*p] == 0).collect();

    while !current.is_empty() {
        current.sort_unstable();
        let mut next = Vec::new();
        for p in &current {
            emitted[*p] = true;
            for s in &succs[*p] {
                indeg[*s] -= 1;
                if indeg[*s] == 0 {
                    next.push(*s);
                }
            }
        }
        rounds.push(std::mem::take(&mut current));
        current = next;
    }

    (rounds, (0..n).filter(|p| !emitted[*p]).collect())
}

/// One simple cycle inside `residual` — the positions Kahn left unemitted —
/// as positions sorted ascending, never the whole residue, which also holds
/// whatever the cycle strands downstream. Empty when `residual` is.
pub(crate) fn cycle_within(residual: &[usize], succs: &[Vec<usize>]) -> Vec<usize> {
    let n = succs.len();
    let mut stranded = vec![false; n];
    for p in residual {
        stranded[*p] = true;
    }
    let mut mark = vec![Mark::White; n];

    for start in residual {
        if mark[*start] != Mark::White {
            continue;
        }
        mark[*start] = Mark::Grey;
        let mut stack: Vec<(usize, usize)> = vec![(*start, 0)];
        while let Some(&(p, i)) = stack.last() {
            if i >= succs[p].len() {
                mark[p] = Mark::Black;
                stack.pop();
                continue;
            }
            stack.last_mut().expect("frame present").1 = i + 1;
            let s = succs[p][i];
            if !stranded[s] {
                continue;
            }
            match mark[s] {
                Mark::White => {
                    mark[s] = Mark::Grey;
                    stack.push((s, 0));
                }
                Mark::Grey => {
                    let at = stack
                        .iter()
                        .position(|(q, _)| *q == s)
                        .expect("grey node is on the stack");
                    let mut members: Vec<usize> = stack[at..].iter().map(|(q, _)| *q).collect();
                    members.sort_unstable();
                    return members;
                }
                Mark::Black => {}
            }
        }
    }
    Vec::new()
}

fn reachability(
    n: usize,
    preds: &[Vec<usize>],
    succs: &[Vec<usize>],
    rounds: &[Vec<usize>],
) -> Reach {
    let topo: Vec<usize> = rounds.iter().flatten().copied().collect();

    let mut up = vec![[0u64; WORDS]; n];
    for p in &topo {
        bits_set(&mut up[*p], *p);
        for d in &preds[*p] {
            let folded = up[*d];
            bits_or(&mut up[*p], &folded);
        }
    }

    let mut down = vec![[0u64; WORDS]; n];
    for p in topo.iter().rev() {
        bits_set(&mut down[*p], *p);
        for s in &succs[*p] {
            let folded = down[*s];
            bits_or(&mut down[*p], &folded);
        }
    }

    Reach { up, down }
}

fn bits_set(bits: &mut Bits, i: usize) {
    bits[i / 64] |= 1u64 << (i % 64);
}

fn bits_has(bits: &Bits, i: usize) -> bool {
    bits[i / 64] & (1u64 << (i % 64)) != 0
}

fn bits_or(into: &mut Bits, from: &Bits) {
    for w in 0..WORDS {
        into[w] |= from[w];
    }
}

fn bits_subset(a: &Bits, b: &Bits) -> bool {
    (0..WORDS).all(|w| a[w] & !b[w] == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u32, needs: &[u32], files: &[&str], milestone: &str) -> Node {
        Node {
            id,
            files: files.iter().map(|f| (*f).to_string()).collect(),
            needs: needs.to_vec(),
            coupling: Vec::new(),
            status: Status::Pending,
            milestone: milestone.to_string(),
        }
    }

    /// Twelve tasks: a five-layer DAG, one isolated task (12), one coupling
    /// edge (7 → 3), two file overlaps with no path between them (2/3 on
    /// `t2.rs`, 5/12 on `t5.rs`) and one file shared *along* an edge (1/3 on
    /// `t1.rs`) that must not count as an overlap.
    fn fixture() -> Vec<Node> {
        let mut nodes = vec![
            node(1, &[], &["t1.rs"], "A"),
            node(2, &[], &["t2.rs"], "A"),
            node(3, &[1], &["t3.rs", "t2.rs", "t1.rs"], "A"),
            node(4, &[1, 2], &["t4.rs"], "A"),
            node(5, &[2], &["t5.rs"], "A"),
            node(6, &[3, 4], &["t6.rs"], "B"),
            node(7, &[4], &["t7.rs"], "B"),
            node(8, &[5], &["t8.rs"], "B"),
            node(9, &[6, 7], &["t9.rs"], "B"),
            node(10, &[8], &["t10.rs"], "B"),
            node(11, &[9, 10], &["t11.rs"], "C"),
            node(12, &[], &["t12.rs", "t5.rs"], "C"),
        ];
        nodes[6].coupling = vec![3];
        nodes
    }

    fn order() -> Vec<String> {
        vec!["A".to_string(), "B".to_string(), "C".to_string()]
    }

    fn find(nodes: &mut [Node], id: u32) -> &mut Node {
        nodes.iter_mut().find(|n| n.id == id).expect("fixture id")
    }

    #[test]
    fn kahn_rounds_are_ascending_layers_forming_a_topological_order() {
        let nodes = fixture();
        let graph = Graph::build(&nodes).expect("acyclic fixture builds");
        let rounds = graph.kahn_rounds();

        assert_eq!(
            rounds,
            vec![
                vec![1, 2, 12],
                vec![3, 4, 5],
                vec![6, 7, 8],
                vec![9, 10],
                vec![11]
            ]
        );
        for round in &rounds {
            assert!(
                round.windows(2).all(|w| w[0] < w[1]),
                "not ascending: {round:?}"
            );
        }

        let flat: Vec<u32> = rounds.concat();
        assert_eq!(flat.len(), nodes.len());
        let rank: BTreeMap<u32, usize> = flat.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        for n in &nodes {
            for dep in n.needs.iter().chain(n.coupling.iter()) {
                assert!(
                    rank[dep] < rank[&n.id],
                    "edge {dep} -> {} is inverted in {flat:?}",
                    n.id
                );
            }
        }
    }

    /// 5 hangs off the cycle without being on it, so reporting the whole
    /// residue would name four tasks.
    #[test]
    fn a_three_cycle_reports_exactly_its_members() {
        let nodes = vec![
            node(1, &[], &[], ""),
            node(2, &[4], &[], ""),
            node(3, &[2], &[], ""),
            node(4, &[3], &[], ""),
            node(5, &[4], &[], ""),
        ];
        let graph = Graph::build(&nodes).expect("a cycle is not a build error");

        assert_eq!(graph.cycle_members(), vec![2, 3, 4]);
        assert_eq!(graph.kahn_rounds(), vec![vec![1]]);
        assert!(graph.closure_up(1).is_err());
    }

    #[test]
    fn closures_run_down_to_dependents_and_up_to_dependencies() {
        let nodes = fixture();
        let graph = Graph::build(&nodes).expect("acyclic fixture builds");

        assert_eq!(graph.closure_down(1).unwrap(), vec![1, 3, 4, 6, 7, 9, 11]);
        assert_eq!(graph.closure_up(1).unwrap(), vec![1]);
        assert_eq!(graph.closure_up(9).unwrap(), vec![1, 2, 3, 4, 6, 7, 9]);
        assert_eq!(graph.closure_down(12).unwrap(), vec![12]);
    }

    #[test]
    fn a_group_missing_a_dependency_from_its_prefix_is_not_a_valid_cut() {
        let nodes = fixture();
        let graph = Graph::build(&nodes).expect("acyclic fixture builds");
        let groups = graph.groups(&order()).unwrap();

        assert_eq!(
            groups.iter().map(|g| g.valid_cut).collect::<Vec<_>>(),
            vec![true, true, true]
        );
        assert_eq!(groups[1].members, vec![6, 7, 8, 9, 10]);
        assert_eq!(groups[0].maximal, vec![3, 4, 5]);
        assert_eq!(groups[1].maximal, vec![9, 10]);

        // 10 needs 8; moving 8 into the later group C leaves A ∪ B open below.
        let mut moved = fixture();
        find(&mut moved, 8).milestone = "C".to_string();
        let graph = Graph::build(&moved).expect("acyclic fixture builds");
        let groups = graph.groups(&order()).unwrap();

        assert_eq!(
            groups.iter().map(|g| g.valid_cut).collect::<Vec<_>>(),
            vec![true, false, true]
        );
    }

    #[test]
    fn a_graph_above_the_node_cap_errors() {
        let over: Vec<Node> = (1..=513).map(|id| node(id, &[], &[], "")).collect();
        let err = Graph::build(&over).expect_err("513 nodes exceed the cap");
        assert!(
            err.to_string().contains("exceeds 512 tasks"),
            "unexpected message: {err}"
        );

        let at_cap: Vec<Node> = (1..=512).map(|id| node(id, &[], &[], "")).collect();
        assert!(Graph::build(&at_cap).is_ok());
    }

    #[test]
    fn a_file_claimed_by_an_in_flight_task_holds_a_ready_task() {
        let mut nodes = fixture();
        find(&mut nodes, 1).status = Status::Done;
        find(&mut nodes, 2).status = Status::InProgress;
        let graph = Graph::build(&nodes).expect("acyclic fixture builds");

        let frontier = graph.frontier(&[2]).unwrap();
        assert_eq!(frontier.ready, vec![12]);
        assert_eq!(
            frontier.held,
            vec![Held {
                id: 3,
                blocked_on_file: "t2.rs".to_string(),
                holder: 2,
            }]
        );
        assert_eq!(frontier.next, vec![4, 5]);
        assert!(frontier.blocked.is_empty());
        assert!(graph.frontier(&[99]).is_err());
    }

    /// Every bucket empties, yet nothing is finished — the answer a bare
    /// `ready`/`held`/`next` triple cannot tell from completion.
    #[test]
    fn a_predecessor_outside_the_wave_reports_the_task_it_strands() {
        let mut nodes = vec![
            node(1, &[], &[], ""),
            node(2, &[1], &[], ""),
            node(3, &[], &[], ""),
            node(4, &[3], &[], ""),
        ];
        find(&mut nodes, 1).status = Status::InProgress;
        find(&mut nodes, 3).status = Status::Failed;
        let graph = Graph::build(&nodes).expect("acyclic");

        let frontier = graph.frontier(&[]).unwrap();
        assert_eq!(frontier.ready, Vec::<u32>::new());
        assert_eq!(frontier.held, Vec::new());
        assert_eq!(frontier.next, Vec::<u32>::new());
        assert_eq!(
            frontier.blocked,
            vec![
                Blocked {
                    id: 2,
                    blocker: 1,
                    blocker_status: Status::InProgress,
                },
                Blocked {
                    id: 4,
                    blocker: 3,
                    blocker_status: Status::Failed,
                }
            ]
        );

        // Declaring 1 in flight makes 2 a task that is waiting rather than
        // stranded; 4 has no such claim to rejoin.
        let frontier = graph.frontier(&[1]).unwrap();
        assert_eq!(frontier.next, vec![2]);
        assert_eq!(
            frontier.blocked.iter().map(|b| b.id).collect::<Vec<_>>(),
            vec![4]
        );
    }

    #[test]
    fn a_pending_row_behind_a_parked_row_is_blocked_on_it() {
        let mut nodes = vec![node(1, &[], &[], ""), node(2, &[1], &[], "")];
        find(&mut nodes, 1).status = Status::Parked;
        let graph = Graph::build(&nodes).expect("acyclic");

        let frontier = graph.frontier(&[]).unwrap();
        assert_eq!(frontier.ready, Vec::<u32>::new());
        assert_eq!(frontier.next, Vec::<u32>::new());
        assert_eq!(
            frontier.blocked,
            vec![Blocked {
                id: 2,
                blocker: 1,
                blocker_status: Status::Parked,
            }]
        );
    }

    /// Every pending row here is either at the frontier or behind the stall at
    /// the root, so the four buckets partition them — the count reconciliation
    /// a reader does. A healthy row further out than `next` is in none of the
    /// four: `next` is the wave behind `ready`, not the whole remainder.
    #[test]
    fn every_pending_row_behind_a_stall_names_the_row_a_human_must_move() {
        let mut nodes = vec![
            node(1, &[], &[], ""),
            node(2, &[1], &[], ""),
            node(3, &[2], &[], ""),
            node(4, &[3], &[], ""),
            node(5, &[], &[], ""),
            node(6, &[5], &["a.rs"], ""),
            node(7, &[6], &[], ""),
            node(8, &[5], &["a.rs"], ""),
        ];
        find(&mut nodes, 1).status = Status::Failed;
        find(&mut nodes, 5).status = Status::Done;
        find(&mut nodes, 8).status = Status::InProgress;
        let graph = Graph::build(&nodes).expect("acyclic");

        let frontier = graph.frontier(&[8]).unwrap();
        assert_eq!(frontier.ready, Vec::<u32>::new());
        assert_eq!(
            frontier.held,
            vec![Held {
                id: 6,
                blocked_on_file: "a.rs".to_string(),
                holder: 8,
            }]
        );
        assert_eq!(frontier.next, vec![7]);
        // 3 and 4 are two and three hops back; naming 2 or 3 as the blocker
        // would point a reader at a row that is itself only waiting.
        assert_eq!(
            frontier.blocked,
            vec![
                Blocked {
                    id: 2,
                    blocker: 1,
                    blocker_status: Status::Failed,
                },
                Blocked {
                    id: 3,
                    blocker: 1,
                    blocker_status: Status::Failed,
                },
                Blocked {
                    id: 4,
                    blocker: 1,
                    blocker_status: Status::Failed,
                }
            ]
        );

        let pending: Vec<u32> = nodes
            .iter()
            .filter(|n| n.status == Status::Pending)
            .map(|n| n.id)
            .collect();
        let mut bucketed: Vec<u32> = frontier
            .ready
            .iter()
            .copied()
            .chain(frontier.held.iter().map(|held| held.id))
            .chain(frontier.next.iter().copied())
            .chain(frontier.blocked.iter().map(|blocked| blocked.id))
            .collect();
        bucketed.sort_unstable();
        assert_eq!(bucketed, pending, "{frontier:?}");
    }

    #[test]
    fn overlap_pairs_skip_files_shared_along_an_edge() {
        let nodes = fixture();
        let graph = Graph::build(&nodes).expect("acyclic fixture builds");

        assert_eq!(graph.overlap_pairs().unwrap(), vec![(2, 3), (5, 12)]);
    }

    #[test]
    fn a_folder_entry_overlaps_a_file_beneath_it() {
        let nodes = vec![
            node(1, &[], &["packages"], "A"),
            node(2, &[], &["packages/a.ts"], "A"),
            node(3, &[], &["packagesX/a.ts"], "A"),
        ];
        let graph = Graph::build(&nodes).expect("acyclic");

        assert_eq!(graph.overlap_pairs().unwrap(), vec![(1, 2)]);
    }

    #[test]
    fn first_claim_folder_holder_holds_a_row_with_a_file_beneath_it() {
        let mut nodes = vec![
            node(1, &[], &["packages"], "A"),
            node(2, &[], &["packages/a.ts"], "A"),
        ];
        find(&mut nodes, 1).status = Status::InProgress;
        let graph = Graph::build(&nodes).expect("acyclic");

        let frontier = graph.frontier(&[1]).unwrap();
        assert!(frontier.ready.is_empty());
        assert_eq!(
            frontier.held,
            vec![Held {
                id: 2,
                blocked_on_file: "packages/a.ts".to_string(),
                holder: 1,
            }]
        );
    }

    #[test]
    fn first_claim_folder_row_is_held_by_a_file_beneath_it() {
        let mut nodes = vec![
            node(1, &[], &["packages/a.ts"], "A"),
            node(2, &[], &["packages"], "A"),
        ];
        find(&mut nodes, 1).status = Status::InProgress;
        let graph = Graph::build(&nodes).expect("acyclic");

        let frontier = graph.frontier(&[1]).unwrap();
        assert_eq!(
            frontier.held,
            vec![Held {
                id: 2,
                blocked_on_file: "packages".to_string(),
                holder: 1,
            }]
        );
    }

    #[test]
    fn an_edge_to_an_absent_task_is_a_build_error() {
        let nodes = vec![node(1, &[], &[], ""), node(2, &[99], &[], "")];
        let err = Graph::build(&nodes).expect_err("99 is absent");
        assert!(err.to_string().contains("absent task 99"), "{err}");
    }
}
