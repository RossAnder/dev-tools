Status: done — one helper says which version landed, which other one the user may take and what judged it, and a look can record the pick

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/schema_look.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/README.md",
  "tomlctl/tests/plan_critique.rs",
  "tomlctl/tests/plan_next.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/flow-preflight/SKILL.md",
]

[[deviations]]
what = "a blocker in the newest after-<n> of either version hides the other one, not only a blocker in the after-<n> of the version that did not land"
why = "the design text can be read either way; the accept check, the decision on milestone G and the next tasks' constraints all speak of either version"
means = ""

[[deviations]]
what = "a round that is read but has no changes.patch still counts as built when a round is opened or the page is written; plan next leaves a surface out when the version that landed has no patch, and other_version needs both patches"
why = "the page and critique tests, and any run directory without patches, hold read rounds alone, and refusing them would have changed how they are compared"
means = ""

[[deviations]]
what = "after a pick, an answer without lists takes those of the pick and adds what the notes of rows minted for a later change say"
why = "once a change is built on the picked version, the first builder's note still tells of the version taken out, and its patterns would have been written into the design document"
means = ""

[[deviations]]
what = "plan critique open takes a round as already read only when it also follows the same version"
why = "two versions can share the one picture that changed, and the critique would then have gone on speaking for the version passed over"
means = ""

[[deviations]]
what = "tomlctl/tests/capabilities.rs is unchanged"
why = "its tests already hold the README sample and table against the feature list, so they cover the new name; its --require case names a few features on purpose"
means = ""

[[deviations]]
what = "the first batch of source edits in tomlctl/src was applied by a script of exact, once-only replacements and not with the Edit tool"
why = "a slip against the worker's rule on file edits; the diff was read afterwards, holds no carriage return and only the intended changes, and every later edit went through the Edit tool"
means = ""

[[provides]]
symbol = "critique::Versions::now"
path = "tomlctl/src/plan/critique.rs"
use = "for one surface: the version that landed, the other one the user may take, and the round that judged the landed one last with its critique"
changed = "takes the place of landed_before, and reads the looks; a landed build no critic read gives no judged round, where an older round was given"
owns = "which version of a surface landed and which other one there is"

[[provides]]
symbol = "critique::is_saved"
path = "tomlctl/src/plan/critique.rs"
use = "whether a round's changes.patch is there"
changed = ""

[[provides]]
symbol = "schema_look::last_pick"
path = "tomlctl/src/plan/schema_look.rs"
use = "the newest other-version answer on a surface, with the departures and new patterns of the version it took"
changed = ""

[[provides]]
symbol = "schema_look::answers_on"
path = "tomlctl/src/plan/schema_look.rs"
use = "every answer of the user on a surface, oldest first"
changed = ""

[[provides]]
symbol = "run_look::attempts_building"
path = "tomlctl/src/plan/run_look.rs"
use = "the attempts whose notes speak for the version of a surface in place"
changed = "once the user took the other version, only the rows minted from a look are left"

[[provides]]
symbol = "The version that landed"
path = "claude/skills/tomlctl/references/plan-next.md"
use = "what landed, other_version and judged mean in the surfaces key of plan next"
changed = ""

[[reuse]]
need = "the version that landed and the round to compare with"
found = "tomlctl/src/plan/critique.rs landed_before"
did = "extended"

[[reuse]]
need = "what was made of a round"
found = "tomlctl/src/plan/critique.rs critique_of"
did = "called"

[[reuse]]
need = "every answer on a surface"
found = "tomlctl/src/plan/schema_look.rs newest_answer"
did = "extended"

[[reuse]]
need = "refusing an answer the milestone does not bear out"
found = "tomlctl/src/plan/run_look.rs check_surfaces"
did = "extended"

[[reuse]]
need = "whether a critique holds a blocker"
found = "tomlctl/src/plan/critique.rs, a condition inside read_build"
did = "extended"

[[reuse]]
need = "whether a row was minted from a look"
found = "tomlctl/src/plan/origin.rs Origin::of"
did = "called"

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/references/surface-loop.md"
summary = "a second build with the same pictures as round 1 is given up when `open` prints `stands`, but its round-2/changes.patch stays saved and unread, so round 2 is then printed as the version that landed"
why = "plan next would name the wrong version with no judged round, and after-<n> would be refused, on a surface whose round 1 landed"
proposal = "in step 5, where `readings` is empty and the builder goes on with the round `stands` names, have it take the build out by its patch and then remove that round's changes.patch"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 52"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_(critique|page|next)::/) | test(/^plan_run_records::look_/) | test(/^capabilities::/) | test(/schema_look|plan::critique::|plan::run_look/)'"
result = "pass"
```

## What changed

- `critique.rs`: `Versions` works out `landed`, `other` and `judged` from the rounds on the disk and every answer the looks hold on the surface. `plan critique open` asks for them as they stood before the round it opens, so a round opened again is never compared with itself. Its refusal of an `after-<n>` still begins "no round before it is read", which finished-look.md quotes. How a critique is read, `keep`, `next` and `against` are as they were.
- `next.rs`: the key `surfaces`, `[]` on every plan with nothing to say. The step rules needed no change: a look with no `change` in it leads to the commit.
- `schema_look.rs`: the answer `other-version`, with no new store version.
- `run_look.rs`: the answer is refused without both lists of its own and for a surface with no other version. The check runs inside the store's write, since it reads the looks.
- `page.rs`: one sentence for the new answer, and the capture is compared with `judged`.
- The references, the README and the pre-flight row name the capability `other_version`.

## For the tasks after this one

- The page still tells departures and new patterns from the attempts alone. After a pick those are only the rows of a later change, so until the page also reads `last_pick` it says that no note is recorded.
- Recording `other-version` twice takes the first pick back. `plan-run.md` says so.
- The pre-flight now asks for `other_version`, so an engine stops until `cargo xtask install tomlctl` is run.
