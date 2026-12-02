Status: done — the milestone pool now keeps a folder task apart from any task holding a path under it

```toml run-note
files_touched = ["claude/workflows/implement-v2-milestone.js", "claude/workflows/tests/harness.test.mjs"]

[[deviations]]
what = "The canonical form drops every empty and `.` segment and keeps a leading `/`, mirroring tomlctl's canonical_path, rather than only the leading ./ and trailing / the detail lists"
why = "claims::owns canonicalises through generated::canonical_path, which drops all empty and `.` segments; matching it exactly keeps the pool and lane-check on one rule"
means = ""

[[checks]]
command = "node -e (load implement-v2-milestone.js body as an AsyncFunction, parse only)"
result = "pass"

[[checks]]
command = "node --check claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "grep -q 'packages/a.ts' claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/harness.test.mjs"
result = "not-run"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "not-run"
```

## What changed

- `claude/workflows/implement-v2-milestone.js`: added `ownerKey` (slash-normalised, case-folded, empty and `.` segments dropped, leading `/` kept, as tomlctl's `canonical_path` then lower-case), `owns` (equal, or under the entry on a `/` boundary; an empty entry owns nothing) and `overlaps` (either way). `held` is now an array of owner keys, one per held file; `canStart` refuses a task any of whose keys overlaps a held key, `start` pushes and the completion path splices one occurrence per file. `fileKey` stays for the crate-compile test. The args schema is unchanged.
- `claude/workflows/tests/harness.test.mjs`: two pool cases. A task holding `./Packages/` and one holding `packages/a.ts` never run together, while `packagesX/b.ts` runs beside the folder task; and the reverse order, a file task holding back a later `packages` folder task while `packagesX` starts.

The harness run and the dispatch tests are marked `Run by: gate` and were not run here; the new cases were traced by hand against the pool loop.
