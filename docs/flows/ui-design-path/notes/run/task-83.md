Status: done — quotes of a rule are compared in passages.rs, and one quoted with and without its `>` marks is one blocker

```toml run-note
files_touched = ["tomlctl/src/design/passages.rs", "tomlctl/src/plan/critique.rs", "tomlctl/tests/plan_critique.rs"]

[[provides]]
symbol = "passages::same_quote"
path = "tomlctl/src/design/passages.rs"
use = "whether two quotes are of the same whole words, however marked up, wrapped, cased or closed"
changed = ""

[[provides]]
symbol = "passages::unquoted"
path = "tomlctl/src/design/passages.rs"
use = "a text without its block-quote marks, taken off before it is folded to one line"
changed = ""

[[reuse]]
need = "compare two quotes of a rule"
found = "tomlctl/src/design/passages.rs says, its key and its quote-mark pattern"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 83"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/design::passages::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/design/passages.rs`: `same_quote` compares two quotes by the key `says` uses, ignoring marks before the first word and after the last. The removal of `>` marks moved out of `says` into `unquoted`; what `says` accepts is unchanged. A unit test covers both the same quotes and parts of one.
- `tomlctl/src/plan/critique.rs`: the private comparison is gone and `Blocker::is_same` calls `same_quote`. A rule's `evidence` is printed without its `>` marks, since they cannot be told from text once folded. The refusal of a one-word quote now counts words without those marks, so `> Cards` is refused as one word.
- `tomlctl/tests/plan_critique.rs`: a rule quoted over two marked lines by one reading and plainly by another is one blocker naming both, and a marked single word is refused.

The old comparison counted words between spaces, so `known rules hold` passed for `Well-known rules hold`. That part now stays a quote of its own.

A critique stored earlier with a `>` folded into the middle of its evidence is not cleaned when it is carried over, so that one rule can still be listed twice in the next round.
