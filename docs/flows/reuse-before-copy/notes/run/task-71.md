Status: done — the five config files are loaded, their texts and lists read, and their path globs built by one set of helpers

```toml run-note
files_touched = [
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/config_fields.rs",
  "tomlctl/src/design/mod.rs",
  "tomlctl/src/design/passages.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/ui_capture.rs",
]

[[deviations]]
what = "the two `match` regexes of gates_config.rs are read by the same function as the two `transient` lists"
why = "a wrapper runner's `match` went through the old untrimmed `optional_text`; the shared one trims, and a space at the edge of a regex counts"
means = "one function in gates_config.rs for both `transient` lists"

[[deviations]]
what = "the `fixture` and `real` of a `[[shapes]]` entry are read through `config_fields::text`, while a blank `command` still reads as none declared"
why = "the outcome asks for one reader of texts, and a blank `fixture` or `real` could never work: it was reported as a fault of the capture check, now it is refused by name. No finding names `command`, and refusing it would change what the page and critique verbs accept"
means = "`strings` for `paths` and `themes` of ui_capture.rs"

[[provides]]
symbol = "config_fields::text, config_fields::optional_text, config_fields::strings"
path = "tomlctl/src/config_fields.rs"
use = "read a required text, an optional text or a list of texts from a config table, trimmed, a blank refused, the key named"
changed = ""

[[provides]]
symbol = "config_fields::said_of"
path = "tomlctl/src/config_fields.rs"
use = "put the entry an error is about before its message, or nothing for the file itself"
changed = ""

[[provides]]
symbol = "io::read_optional_table"
path = "tomlctl/src/io.rs"
use = "the table of an optional config, none when the file is missing, else a one-line reason with its error kind"
changed = ""

[[provides]]
symbol = "generated::path_glob"
path = "tomlctl/src/generated.rs"
use = "build a config's glob over repo-relative paths: leading `./` ignored, `*` stopping at `/`, letter case folded"
changed = "the UI capture `paths` and `fixture` globs now match in any letter case"

[[provides]]
symbol = "generated::PathGlobs::touches"
path = "tomlctl/src/generated.rs"
use = "whether a path glob matches a file, or could match a path inside a folder"
changed = "an entry written with `//` or `/./` now matches; a glob ending in `/` no longer matches a folder entry written with the same trailing slash, the only thing it ever matched"

[[provides]]
symbol = "generated::load"
path = "tomlctl/src/generated.rs"
use = "the generators of `.claude/generated.toml`"
changed = "outputs are held in canonical form; errors say missing and blank apart and always quote the generator's id"

[[provides]]
symbol = "gates_config::load"
path = "tomlctl/src/gates_config.rs"
use = "the gates config of the working tree"
changed = "a file that cannot be read no longer names `.claude/gates.toml` in its reason, as a malformed one never did; texts and `needs` are trimmed"

[[provides]]
symbol = "gates_config::Gate::covers"
path = "tomlctl/src/gates_config.rs"
use = "whether a gate's `files` and `fix` forms apply to a path"
changed = "a path written with `//` or `/./` is covered"

[[reuse]]
need = "read texts and lists of a config table"
found = "private copies in generated.rs, gates_config.rs, concern_owners.rs, ui_capture.rs and design/mod.rs"
did = "extended"

[[reuse]]
need = "read an optional config file"
found = "tomlctl/src/io.rs parse_toml_reason"
did = "extended"

[[reuse]]
need = "build a config's path glob"
found = "tomlctl/src/generated.rs PathGlobs::new"
did = "extended"

[[reuse]]
need = "canonical form of a path"
found = "tomlctl/src/generated.rs canonical_path"
did = "called"

[[reuse]]
need = "start git and word its failure"
found = "tomlctl/src/git_stdin.rs git_at, git_output, git_stdout, git_failed"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "keep the first of each repeated id"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[reuse]]
need = "strip a leading byte-order mark"
found = "tomlctl/src/io.rs strip_bom"
did = "called"

[[reuse]]
need = "the name of a flow's context file"
found = "tomlctl/src/layout.rs CONTEXT_FILE"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/check.rs"
summary = "`ui_findings` and `ui_scope_findings` match a row's files against the UI capture globs in the form `normal_path` writes, so `web//App.vue` is still no UI path there"
why = "the generated map, the gates config and the owner record match the canonical form, so the same row entry is read two ways"
proposal = "match `canonical_path(file)` in both functions"

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/gate/list.rs"
summary = "`milestone_config` refuses with the reason of `gates_config::load` alone, which names no file for a malformed or an unreadable working-tree config"
why = "the user reads a TOML or permission error without learning which file it is about; `load_at_head` does name it"
proposal = "prefix the working-tree reason with the config's path there"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 71"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^(config_fields|generated|gates_config|concern_owners|ui_capture|design)::/) | test(an_optional_table_tells) | test(/^(design|capture_check)::/) | test(check_ui_a_malformed_capture) | test(a_malformed_generated_config)'"
result = "pass"
```

## What changed

- `config_fields.rs` is new. It holds the readers of a text, an optional text and a list. An empty
  `who` is for a key of the file itself, as in the design and UI capture configs. Its tests put a blank
  entry into the list keys of all five configs.
- `io.rs` gains `read_optional_table`, and its own `CONTEXT_FILE` gives way to the one in `layout.rs`.
- `generated.rs` gains `path_glob`. `touches` matches the canonical path and asks whether the entry is
  a folder of the entry as given. The private `text_key` and `list_key` are gone.
- `gates_config.rs` reads through the shared helpers. Its four regex keys go through one function that
  keeps a pattern untrimmed, so a bad `match` is now reported before an unknown key of the same entry.
  Its private git command is gone, and the git error texts are unchanged.
- `ui_capture.rs` loses its own glob rule and refuses a blank entry in `paths` and `themes`.
- `concern_owners.rs` uses the shared readers, `errors::refusal` and `convert::distinct`. A store in a
  repository without the layout stamp is still told as that before a malformed one is.
- `design/mod.rs` uses the shared readers and glob rule, so its values are now trimmed. Read errors are
  still tagged `other` and parse errors `parse`.
- `design/passages.rs` strips one leading byte-order mark, where it used to strip a run of them.

No request or question was posted.
