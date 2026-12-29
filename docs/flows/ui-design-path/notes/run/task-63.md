Status: done — ten findings on the critique, its page, the finished look and the config readers are fixed, with tests for the code changes

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/tests/plan_critique.rs",
  "claude/skills/implement-engine/references/finished-look.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/backlog-capture/references/in-a-flow.md",
  "tomlctl/src/plan/page.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/run_look.rs",
  "tomlctl/src/plan/surface.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/plan/surface_brief.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/plan/critique_score.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/config_fields.rs",
]

[[deviations]]
what = "Two rule quotes are the same when they have as many words and either one says the other"
why = "passages::says keeps a full stop, so asking for it in both directions at once still lists the finding's own two quotes twice. Asking for either direction alone would fold a part of a rule into the whole. Comparing by the normalised key needs a new function in passages.rs, which the task does not hold"
means = "compare two rule blockers by passages::says in both directions"

[[deviations]]
what = "A break's locator is compared with the spaces around the named one trimmed"
why = "The critic's locator is trimmed when it is judged, and the comparison this replaces ignored such spaces too"
means = "keep the exact comparison for a break locator"

[[deviations]]
what = "A landed surface with no judged round is compared with the look's own capture, moved aside to seen/"
why = "No round holds the pictures the user saw there. The alternative, showing it again each time, costs a stop"
means = "compare a landed surface with round-<judged>"

[[provides]]
symbol = "config_fields::known_keys"
path = "tomlctl/src/config_fields.rs"
use = "refuse the first key a hand-written TOML table may not hold"
changed = "critique score names an entry as answer[0] or break[0], refuses a blank text and trims each value"

[[provides]]
symbol = "MilestoneSpec::surface"
path = "tomlctl/src/tasks/schema.rs"
use = "find a milestone's surface by id"
changed = ""

[[provides]]
symbol = "schema::unknown_surface"
path = "tomlctl/src/tasks/schema.rs"
use = "the not_found refusal of a surface id a milestone does not hold"
changed = ""

[[provides]]
symbol = "design::declared_passages"
path = "tomlctl/src/design/mod.rs"
use = "the passages design.toml names under a key"
changed = "a refusal of a missing core, firm or area passage always carries .claude/design.toml as its file"

[[provides]]
symbol = "design::find_all"
path = "tomlctl/src/design/mod.rs"
use = "the passages a list of names means, saying in a refusal where the names stand"
changed = ""

[[provides]]
symbol = "critique::BETTER, WORSE, NO_DIFFERENCE, COMPARED, NOT_COMPARED, FORCED, NEEDLESS_NEW, WRONG_JOB"
path = "tomlctl/src/plan/critique.rs"
use = "the words a critique is written in"
changed = ""

[[provides]]
symbol = "Give back the items of a removed row"
path = "claude/skills/backlog-capture/references/in-a-flow.md"
use = "give back the backlog items of a row that goes, or whose work was taken out"
changed = "it also covers a done row that stays without its work"

[[reuse]]
need = "compare two quotes of a rule however they are marked or cased"
found = "tomlctl/src/design/passages.rs says"
did = "called"

[[reuse]]
need = "refuse an unknown key of a config table"
found = "tomlctl/src/design/mod.rs known_keys"
did = "extended"

[[reuse]]
need = "find a surface of a milestone by id, and refuse an unknown one"
found = "tomlctl/src/plan/emit.rs surface_in, and Store::find with unknown_task for the shape"
did = "extended"

[[reuse]]
need = "look up the passages design.toml names"
found = "tomlctl/src/plan/surface_brief.rs declared and find_all"
did = "extended"

[[reuse]]
need = "read the texts and lists of the test set's answers"
found = "tomlctl/src/config_fields.rs text and strings"
did = "called"

[[reuse]]
need = "give back the backlog items of work the user declined"
found = "claude/skills/backlog-capture/references/in-a-flow.md, section 5"
did = "extended"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/finished-look.md"
summary = "Taking the other version does not say what happens to a builder's accept check that is true only of the version taken out"
why = "The gate would go on running that check and fail on a version the user passed over"
proposal = "Point the 'Take the other version' list at 'Checks of what the user declined', as the other two answers do"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 63"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_critique::(rule_|read_refuses|score_refuses|passage_|unchanged_|blocker_carried|open_follows)/) | test(config_fields) | test(gates_config::tests) | test(generated::tests) | test(/^design::/) | test(/^plan_page::/) | test(/^plan_surface::/)'"
result = "pass"
```

## What changed

- **One blocker for one rule** (`critique.rs`): `Blocker::is_same` decides whether two blockers rest on the same thing, and both `Sorted::add` and `Sorted::holds` use it. Rules are compared by their words, must-haves by `same_text`, breaks by locator. A quote of only part of a rule stays a blocker of its own.
- **The round before** (`critique.rs`): `Key::previous` is an `Option<Round>`. A `key.toml` whose `previous` names no round is refused like any other bad field. The file format is unchanged.
- **The critique's words** (`critique.rs`, `page.rs`): constants, used on both sides. The page's text is unchanged.
- **Surfaces by id**: `MilestoneSpec::surface` replaces the five lookups, and `unknown_surface` the two copies of the refusal. `plan run look` keeps its own refusal, which also lists the surfaces there are.
- **Declared passages** (`design/mod.rs`, `surface_brief.rs`): one lookup, whose refusal always carries the file.
- **Unknown keys** (`config_fields.rs` and its callers): one check. `concern_owners.rs` `parse_new` keeps its own, because it walks JSON keys and has a separate answer for `id` and `added`.
- **The finished look** (`finished-look.md`): the screens that land are compared once more after a kept old screen as well as after a pick. The checks and backlog items of the rows that built a declined screen are put right with the mint. A new section says how a patch or `git status` proof follows a later edit, and `gate-fix.md` points to it.
- **Backlog** (`in-a-flow.md`, section 5): covers a `done` row that stays while its work is gone. Its heading is kept, since other pages link to it.

The section "Before the commit that follows a pick" is now "Before the commit that follows a pick or a kept screen"; only `finished-look.md` linked to it.

The hand-run tests, 125 of them, all passed. The page changes are prose and have no test of their own.
