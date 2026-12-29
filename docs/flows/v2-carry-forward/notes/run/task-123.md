Status: done — a premise naming a link, or a path under one, that leads to a flow-store root or out of the repository now warns

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/tests/plan_check.rs"]

[[provides]]
symbol = "gate::outside_content_digest"
path = "tomlctl/src/gate/run_list.rs"
use = "which of a list of repo-relative paths can change with the content digest staying the same"
changed = "a path that a link leads to a flow-store root, and a path naming a link that leads out of the repository, are now among them"

[[reuse]]
need = "judge every name a path passes through by the digest's rules"
found = "tomlctl/src/gate/run_list.rs names_through_links and outside_content_digest"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 123"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_list.rs`: `outside_content_digest` applies `excluded` to every name `names_through_links` returns, and the leads-out test to the first of them even when it is the path itself. Its doc comment matches. `content_digest` and `names_through_links` are unchanged.
- `tomlctl/tests/plan_check.rs`: the test of premises through links gains a link to the flow-store folder and a premise naming a link that leads out of the repository. It is renamed to `a_premise_path_through_a_link_warns_when_the_digest_leaves_out_where_it_leads`, since its cases are no longer only ignored paths.

The two edits were made with a short script run through the shell, not with the Edit tool. The script replaced exact, unique strings and kept each file's line endings.
