# Direction

## Overarching

Build the tools first, then switch the engines over. The new backlog, the checkpoint support in tomlctl and the glimpse changes are built and installed together; the plan, implement, review and apply text then changes once, against verbs that exist.

What this optimises for is writing each thing once and leaving running flows alone. What it gives up is time: checkpoints reach the user in the second half.

Every task stays consistent with these:

- **The user decides value; tools and agents decide facts.** An agent may close an item it can prove fixed, or whose subject is gone, citing the proof. Whether something is worth doing, or belongs in the flow, is always the user's pick.
- **An item's id never changes.** It is minted once from its first wording. Everything else about the item can be corrected, and the item remembers each wording it was known by.
- **Text suggests, a reader decides.** Similarity ranks candidates to read. Only identical normalised wording counts as the same item without being read.
- **Nothing is invented.** Converted text is moved whole, never rewritten. A field nobody filled stays empty.
- **Join what exists.** A checkpoint calls the review and apply engines as they are. No new engine, store or agent type.
- **Offers are light.** An offer says why it is made, stops a run only when the next work stands on what it questions, and is not repeated once declined.
- **Reports follow the dialogue skill.** No step here adds a fixed section to a report.

## Milestone A

The tools. After it, the installed tomlctl and glimpse understand the new backlog, can measure what a review has not yet covered, can drop a milestone and can say what a checkpoint would rest on. Nothing a running flow does changes yet: the engines' text still uses the old flags, so those flags and the old kind names keep working through this milestone (see `backlog.md`, "The window between the milestones"). Read every task here as building a fact the engines will later rely on, never as building the judgement itself.

## Milestone B

The behaviour. The plan, implement, review and apply engines, the backlog skills and the agents switch to the tools milestone A installed, and the old spellings are then removed. Read every task here as text an orchestrator follows in a live session: short, in order, naming only verbs that exist, and stating once what another file already owns by linking to it. A rule about value or scope always ends at the user.
