Status: done — each page that starts a critic says what reaches it, and has its reader tell the user when it was not blind

```toml run-note
files_touched = [
  "claude/skills/ui-critique/references/test-set.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/implement-engine/references/surface-loop.md",
]

[[deviations]]
what = "test-set.md and ui-directions.md say that a critic a Workflow starts is often handed earlier messages of the user in the session too, not only the one that launched the run"
why = "the transcripts of two Workflow runs of 2026-12-29 hold two and three messages of the user in the critic's request, and one run launched after a notification holds none, so the one message the task's detail names is not the rule"
means = ""

[[deviations]]
what = "the pages also name the changed files and the latest commit subjects among what a critic is handed, and test-set.md wants no answer or score in a commit subject"
why = "every critic transcript looked at carries the git status of the session's start"
means = ""

[[deviations]]
what = "the look's `word` carries \"it was not blind\" when that was so"
why = "the recorded word is all a later session has of what the user was told"
means = ""

[[provides]]
symbol = "Was the critic blind?, in step 5 of The builder's critic loop"
path = "claude/skills/implement-engine/references/surface-loop.md"
use = "how a builder sees from the critic's notes that it was not blind, and what its own note then says"
changed = "a builder looks in the note of each reading after every round it reads"

[[provides]]
symbol = "Was the critic blind?, in step 5 of The finished look"
path = "claude/skills/implement-engine/references/finished-look.md"
use = "which rounds' notes the orchestrator looks in, and what it says in the chat"
changed = "the critic's word is told with \"it was not blind\" when a note says so"

[[provides]]
symbol = "Throw out a run that was not blind, in Testing the critic"
path = "claude/skills/ui-critique/references/test-set.md"
use = "what makes a run of the test set void"
changed = "the set runs only from a new session, and a failed run holds up no other work"

[[reuse]]
need = "a way for a critic to say that it learned which candidate is new"
found = "claude/agents/ui-critic.md, Stay blind"
did = "called"

[[reuse]]
need = "a command that reports whether a critic was blind"
found = ""
did = "new"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/critique.rs"
summary = "`plan critique read` does not pass on a `## Seen by mistake` section, so three pages each search the notes for it"
why = "a reader who skips the search tells the critic's word as blind"
proposal = "a key in the object `read` prints and saves, naming the readings whose note holds the section"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 55"
result = "pass"
```

## What a critic started by a builder is handed

I started one critic through the `ui-critique` skill, on the line the task gives, from inside this worker of a Workflow, and read its transcript. Its request held the skill's text with the line, the permission mode's rules, the global and project CLAUDE.md, the memory index, and the git status with the latest commit subjects. It held no message of the user, not the one that launched the run either, and nothing of this task or its worker's conversation. Its note has no `## Seen by mistake` section. This is one sample, on Claude Code 2.1.358, in a session where the user had typed little.

For the two other ways I compared the transcripts of earlier critics, by kind, count and length of what they were handed:

- Started by a Workflow: none, one, two or three messages of the user in four runs. A long message that carried answers reached one run whole, beside two earlier ones.
- Started from the conversation: every message, as the task says. I did not check this again beyond seeing five of them in one transcript.

## What changed

- `test-set.md`: the set runs only from a new session, with no answer or score in a message, the memory index or a commit subject. A run with the section in any note is not scored and runs again into a new directory. A failed run holds up no other work.
- `ui-directions.md`: step 9 says what reaches the critic, step 10 looks in each reading's note, and step 11 says "it was not blind" at the stop. A round taken by hand is named as the least blind.
- `surface-loop.md`: step 5 says what reaches a critic the builder starts and how to look, and step 8 has the note say it. The look covers every round opened, so that a restarted builder makes it too.
- `finished-look.md`: step 3 says that a critic started from the conversation is handed everything the user wrote. Step 5 looks in the notes of every round whose word is told, the builder's own included, and says it in the chat.

None of them starts a critic again, stops the user or asks a question. The critic's agent file and `judging.md` are unchanged. The answers to the test pairs were not opened, and the set was not run.
