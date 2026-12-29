Status: done — a round that left unchanged states out keeps the parts no new reading names, and the finished page shows each under the round that said it

```toml run-note
files_touched = [
  "tomlctl/src/plan/critique.rs",
  "tomlctl/src/plan/page.rs",
  "tomlctl/tests/plan_critique.rs",
  "tomlctl/tests/plan_page.rs",
  "claude/skills/tomlctl/references/plan-critique.md",
  "claude/skills/implement-engine/references/finished-look.md",
]

[[provides]]
symbol = "plan::critique::carried"
path = "tomlctl/src/plan/critique.rs"
use = "copy an entry of an earlier critique, stamped with the round it was first said in"
changed = ""

[[provides]]
symbol = "plan::page::Told::round_of"
path = "tomlctl/src/plan/page.rs"
use = "the round a critique entry was said in, which the legend of the letters then covers"
changed = ""

[[provides]]
symbol = "plan::page::Told::objection"
path = "tomlctl/src/plan/page.rs"
use = "one reading's objection to a part, made in a given round"
changed = "takes the round it was made in; the text for a part of the shown round is the same"

[[reuse]]
need = "stamp a carried entry with its round"
found = "tomlctl/src/plan/critique.rs states_of, inline"
did = "extended"

[[reuse]]
need = "name a carried round and add it to the legend"
found = "tomlctl/src/plan/page.rs Told::whys, inline"
did = "extended"

[[reuse]]
need = "tell whether two part names are the same"
found = "tomlctl/src/convert.rs same_text"
did = "called"

[[reuse]]
need = "carry what the round before said"
found = "tomlctl/src/plan/critique.rs carry_blockers"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug backlog-batch --task 2"
result = "pass"
```

## What changed

- `tomlctl/src/plan/critique.rs`: `read_build` calls the new `carry_parts` when the round left a state out as unchanged. It does so after the wrong parts are counted, so a carried part never reaches `next`. The `carried` stamp moved out of `states_of` into a helper both use.
- `tomlctl/src/plan/page.rs`: `whys` and `wrong_parts` take the round from one method, which also adds it to the legend. A carried objection without a reason still names its round and reading; one of the shown round prints what it did before.
- `tomlctl/tests/plan_critique.rs`, `tomlctl/tests/plan_page.rs`: one new test each. The page test uses a carried state with no words of its own, so the part alone has to bring round 1 into the legend.
- `plan-critique.md`: the `parts` row says what is carried and what `carried` holds.
- `finished-look.md`: the sentence that sent the reader to the round before is gone.

## Choices the spec left open

- A new reading names a part when it names it of the build. One that names it only of the build before says nothing of the new build, so the earlier entry is still carried; dropping it would lose the objection.
- Part names are compared without regard to letter case and spacing, as carried blockers' evidence is.
- Carried parts come after the parts the new round names.
- A part the earlier round called right is carried as well. The page still lists only objections.

The installed `tomlctl` predates this change, and `finished-look.md` now relies on it, so it has to be installed again before the next finished look.
