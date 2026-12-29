Status: done — a premise naming a link, or a path under one, that leads to an ignored path inside the repository now warns

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/tests/plan_check.rs"]

[[deviations]]
what = "every link met on the way is judged as well as the path finally reached, by following the links one at a time instead of resolving the path once"
why = "resolving once skips an ignored link in the middle of a chain, and gives nothing for a path that does not exist, which a premise such as `test ! -e link/x` names"
means = "Also judge the path the link resolves to, when that lies inside the repository"

[[provides]]
symbol = "gate::outside_content_digest"
path = "tomlctl/src/gate/run_list.rs"
use = "which of a list of repo-relative paths can change with the content digest staying the same"
changed = "a path that a link leads to an ignored path inside the repository is now among them"

[[reuse]]
need = "judge a path beyond a link by where the link leads"
found = "tomlctl/src/gate/run_list.rs outside_content_digest"
did = "extended"

[[reuse]]
need = "follow a path's links one at a time"
found = ""
did = "new"

[[tangential]]
kind = "defect"
area = "tomlctl/src/gate/run_list.rs"
summary = "outside_content_digest still passes a link that leads to a flow-store root, and a premise naming, rather than reaching beneath, a link that leads out of the repository"
why = "the content digest leaves both targets out, so such a premise's verdict stands after what it reads changes"
proposal = "apply `excluded` to every name on the way, and the leads-out test to the link itself"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 122"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_list.rs`: a new private function, `names_through_links`, lists each link a path goes by and where the last one leads, keeping those inside the repository. `outside_content_digest` asks git about all of them. It stops after 40 links, so a loop ends. The outward-link rule is as it was, and `content_digest` is untouched.
- `tomlctl/tests/plan_check.rs`: one new test. It warns for a link to an ignored folder (named itself, and a path under it), a relative link to an ignored file, an absolute link with a missing file beneath it, a chain through an ignored link, and an ignored folder reached through a link to the root. It stays quiet for links to a tracked folder and a tracked file, and for a link to itself.

The two cases under `[[tangential]]` were left because the outcome names only ignored paths inside the repository, and the constraints allow no other change.
