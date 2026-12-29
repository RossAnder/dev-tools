Status: done — one function now says what the content digest leaves out, and the brief and premise corrections and test changes are in place

```toml run-note
files_touched = ["tomlctl/src/plan/check.rs", "tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/mod.rs", "tomlctl/src/backlog/evidence_ops.rs", "tomlctl/src/backlog/mod.rs", "tomlctl/tests/plan_check.rs", "tomlctl/src/git_stdin.rs", "claude/skills/tomlctl/references/plan.md"]

[[provides]]
symbol = "gate::outside_content_digest"
path = "tomlctl/src/gate/run_list.rs"
use = "which of a list of repo-relative paths can change with the content digest staying the same"
changed = ""

[[reuse]]
need = "which paths the content digest leaves out"
found = "tomlctl/src/gate/run_list.rs excluded"
did = "extended"

[[reuse]]
need = "which paths git ignores"
found = "tomlctl/src/git_stdin.rs check_ignore"
did = "called"

[[reuse]]
need = "whether a link leads out of the repository"
found = "tomlctl/src/gate/run_list.rs relative_to"
did = "called"

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/run_list.rs"
summary = "outside_content_digest judges a path beyond a link by the link alone, so an unignored link to an ignored folder inside the repository, and a premise naming a link itself rather than a path under it, raise no plan/premise-untracked-path"
why = "the verdict of such a premise stands after the file it reads changes"
proposal = "also judge the path the link resolves to when that lies inside the repository"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 101"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib --no-fail-fast -E 'test(plan::check::tests) | test(check_ignore) | test(content_digest) | test(evidence_ops)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --test it --no-fail-fast -E 'test(/^plan_check::/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/gate/run_list.rs`: `outside_content_digest` holds the whole reading. A path beyond a symbolic link takes the answer of its shallowest link, and is also left out when that link resolves outside the repository. When git refuses the whole list, each path is asked alone. `content_digest` is untouched. A link whose target does not exist counts as leading nowhere, so it alone raises no warning.
- `tomlctl/src/gate/mod.rs`: re-exports it.
- `tomlctl/src/plan/check.rs`: the premise check calls that function once. `Outline::of_brief` ends the user's words at the last `Intent` no deeper than `Request`, falling back to the last of any depth. Two unit tests added: headings under `Request` (at both depths, so the fallback is covered), and how a word reads as a path (unix only).
- `tomlctl/src/backlog/evidence_ops.rs`, `tomlctl/src/backlog/mod.rs`: `ignored_set` is private again. The evidence audit behaves as before.
- `tomlctl/src/git_stdin.rs`: the doc comment of `check_ignore` names the submodule case.
- `tomlctl/tests/plan_check.rs`: cases added for ignored and outward links, a submodule path, a deeper `Intent` heading and a finished row's premise; the repeated base-link test and the two repeated proof-unreadable cases are gone.
- `claude/skills/tomlctl/references/plan.md`: the sentence on headings inside Request states the new rule.

## Checks

The integration tests of `plan_check` could not be built: `tomlctl/tests/plan_checkpoint.rs`, held by a task running beside this one, did not compile in any of three tries (`missing tokens in macro arguments` in a `json!` near line 780). The new integration cases have therefore not run; the gate runs them. In their place the freshly built debug binary's `plan check` was run on one scratch flow holding every new link, submodule and brief case: it warned of the ignored links, the outward link and the ignored file beside a submodule path, stayed quiet on the link to a tracked folder, and reported no empty brief section. The finished row's case was not tried there.
