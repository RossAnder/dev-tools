---
name: commit-conventions
description: ALWAYS invoke before drafting any `git commit`, `git commit --amend`, `git commit -s`, or `gh pr create` message — and before harness-driven commit steps (notably the flow engines' milestone, flow-store and approval commits). DO NOT write commit messages directly. Resolves project dialect via polyglot precedence (`.claude/commit-conventions.toml` → commitlint → `scopes.txt` → CONTRIBUTING/CLAUDE.md → `git log` inference → default Conventional Commits).
---

# Commit Conventions

## When to apply

Apply whenever a commit or PR creation is imminent. Triggers:

- A commit step (`git commit`, `--amend`, `-m`, `-s`).
- A workflow ending in "commit", "ship", "push", "open a PR", or similar.
- Staged changes exist and the next action would be to commit.
- A flow engine (plan, implement or apply) is about to make a milestone, flow-store or approval commit.
- The user typed `/commit`.

If a commit is requested but nothing is staged, run `git status` first and surface that before drafting.

## Step 1: Atomicity gate

Inspect what will be committed with `git diff --cached --stat` and `git diff --cached`.

Staged changes must describe **one logical change**. Test: can the change be summarised in a single declarative sentence without "and"?

If staged changes span multiple concerns:

1. STOP. Do not draft a combined message.
2. Propose a split — identify the logical units.
3. Reset and re-stage: `git reset` then `git add -p` or `git add <paths>`.
4. Commit each unit separately, looping back to step 1.

A commit must leave the tree buildable and testable. Half-finished work plus an unrelated fix is two commits.

Exception: a user-requested squash covering a whole branch is fine — pick one dominant type/scope and list constituent changes in the body.

### Engine carve-out (marker contract)

Detect an engine commit by matching the line `ENGINE-AUTOCOMMIT: <engine>` in the surrounding invocation context, where `<engine>` is `plan`, `implement` or `apply`, naming the committing engine. Each engine states that line in the context it hands this skill for a milestone, flow-store or approval commit.

- **With the marker**: the gate is informational only. The commit's boundary is fixed by the engine's plan, not negotiated per commit. Report a one-line assessment and proceed to Step 2 without offering the split protocol.
- **Without the marker**: the gate is mandatory and the split protocol above applies.

The marker belongs to the invocation context only: never write it into the commit message, as a trailer or anywhere else. It makes the carve-out an explicit contract, not a heuristic: the model must see the marker, not infer intent.

## Step 2: Resolve project conventions

Walk top to bottom; first match wins. **Check layer 1 first: if `.claude/commit-conventions.toml` exists, it settles everything — skip straight to it and do not read `references/detection.md`.** Only when layer 1 is absent do you consult `references/detection.md` (per-source parse routines + the polyglot regex set) for layers 2-6.

1. **`.claude/commit-conventions.toml`** — authoritative. If present, read it and **STOP: do not open `references/detection.md`, and do not run `git log` inference** — layers 2-5 exist only to reconstruct what this file states outright, so consulting them once layer 1 hits is wasted work (and wasted tokens). Read via `tomlctl get .claude/commit-conventions.toml dialect` and the matching per-dialect sub-table (`[conventional-commits]`, `[gitmoji]`, `[plain]`, or `[custom]` — the sub-table name equals the `dialect` value). Honour any `ban_subjects = [...]` list verbatim.
2. **Release / changelog / versioning tool config (polyglot)** — first-found wins; ecosystem order TS/Vue/React → Rust → .NET/C# → universal. Two flavours: *vocab sources* (commitlint, commitizen, release-please, git-cliff `[git.commit_parsers]`) export concrete type/scope vocabularies; *CC-presence signals* (semantic-release, changesets, cargo-release, GitVersion, Nerdbank.GitVersioning) pin the dialect to Conventional Commits without vocab, falling through for scope while keeping the dialect pinned. `git config commit.template` is also consulted.
3. **Repo-root or `.claude/`-rooted `scopes.txt`** — newline-delimited scopes.
4. **`CONTRIBUTING.md` / `CLAUDE.md`** — heuristic prose scan for "Conventional Commits", "gitmoji", or pinned-regex blocks.
5. **`git log` inference** — classify the last 50 commits into `{conventional-commits, gitmoji, plain}`. Threshold: ≥50% match. Skip on empty log.
6. **Default** — Conventional Commits, no scope restriction, type list per the table below.

If 1-5 yield nothing and the change is trivial, omit the scope rather than invent one.

## Step 3: Compose the message

Format (Conventional Commits dialect):

```
<type>(<scope>)<!?>: <subject>

<body, optional>

<footers, optional>
```

The `!` is included if and only if the change is breaking. The `<scope>` is omitted (along with its parens) if no scope applies.

### Type (Conventional Commits default set)

| Type | Use for | SemVer |
|---|---|---|
| `feat` | New capability | MINOR |
| `fix` | Bug fix | PATCH |
| `perf` | Perf improvement | PATCH |
| `refactor` | Restructure, no behavior change | none |
| `docs` | Docs only | none |
| `test` | Tests only | none |
| `build` | Build / deps | none |
| `ci` | CI config | none |
| `chore` | Housekeeping | none |
| `revert` | Reverting a prior commit | depends |
| `style` | Formatting only | none |

If the change spans multiple types, return to Step 1 — it should be multiple commits.

### Subject

- **Imperative mood**: "add", "fix", "remove" — never "added", "adds", "fixing".
- **Lowercase first letter** unless the project says otherwise.
- **No trailing period.**
- **Hard ceiling 72 chars; aim for ≤ 50.**
- Describe **what changed**, not why. The body holds the why.

Imperative test: prefix the subject with "If applied, this commit will…". If it isn't a grammatical English sentence, rewrite.

### Body

Include a body when the change is non-obvious, a reviewer would ask "why?", a trade-off was made, or relevant context lives outside the tracker. Blank line between subject and body; wrap at the project's `body_wrap_at` (default 72); explain **why**, not what. Skip the body for mechanical changes — typo fixes, dep bumps, formatting passes.

### Footers (RFC-2822 trailers)

One per line, `Token: value`, in a trailing block separated by a blank line:

- `BREAKING CHANGE: <migration>` — required if `!` is in the header.
- `Refs: #123` — references without closing.
- `Fixes: #123` / `Closes: #123` — auto-closes on merge.
- `Signed-off-by: Name <email>` — DCO. Generated by `git commit -s`; never type by hand.

**Do not manually add `Co-Authored-By:` or "Generated with Claude Code" lines** — those are controlled by `attribution.commit` in settings.

### Per-dialect branches

- **Conventional Commits** — rules above apply.
- **Gitmoji** — emoji or `:emoji_code:` prefix (`:sparkles: add OAuth flow`). The subject's length limits, `body_wrap_at`, body and footers still apply. Map type→emoji per project config or the public Gitmoji table.
- **Plain** — no prefix; subject + body discipline only. Imperative mood, the subject's length limits and `body_wrap_at` still bind.
- **Custom regex** — must match the pinned regex (`.claude/commit-conventions.toml [custom] header_regex`). On failure, emit the regex back with a note on which group failed and ask for guidance — never silently coerce.

See `references/examples.md` for worked examples across every dialect and a cookbook for tricky cases (multi-file refactors, partial reverts, revert-of-revert, mixed-language repos).

## Step 4: Self-validation checklist

Run through this checklist on the drafted message. Fix any failure before committing.

- [ ] Type is in the project's allowed set (or the dialect's default set).
- [ ] Scope is in the project's scope list when `require_scope = true`; otherwise the list is advisory, and a new scope that names a real area passes, as does no scope.
- [ ] Subject is imperative, lowercase-leading, no period, ≤ 72 chars (≤ 50 preferred).
- [ ] "If applied, this commit will [subject]" parses as English.
- [ ] Body (if present) explains *why*, blank line after subject, wrapped at `body_wrap_at`.
- [ ] Footers (if present) are RFC-2822 trailers, one per line.
- [ ] No manually written `Co-Authored-By:` or generation banners.
- [ ] If `!` is in the header, a `BREAKING CHANGE:` footer is present.
- [ ] The staged diff is one logical change (Step 1 honoured, or the engine marker applied).
- [ ] The message does not contain an `ENGINE-AUTOCOMMIT:` line.
- [ ] If `.claude/commit-conventions.toml` defines `ban_subjects`, the subject is not in that list.
- [ ] If `core.hooksPath` is set (e.g. `.githooks/`), be aware that the commit will run that directory's `pre-commit` — its failure aborts the commit and may emit diagnostics unrelated to the message.

If `commitlint` is installed, pipe the draft through it as a final check: `echo '<msg>' | npx --no-install commitlint`, quoted as Step 5 says.

## Step 5: Execute the commit

Pass the message with one `-m` per paragraph, each value in **single quotes**: `git commit -m '<subject>' -m '<body para 1>' -m '<body para 2>' …`. Git joins the `-m` values with blank lines, so each `-m` becomes its own paragraph. A single-quoted value may hold newlines, which bash and PowerShell both pass through: wrap a body paragraph at `body_wrap_at` inside its own `-m`, and put all footers together in the last `-m`, one per line, since git reads trailers only from the last paragraph. Do not use heredocs, here-strings (`@'…'@`), or temp-file `-F` plumbing.

```
git commit -m 'fix(cache): evict stale keys' -m 'Entries outlived their TTL when the clock stepped back, so reads
returned values the writer had already replaced.' -m 'Refs: #12
Closes: #13'
```

Never double-quote a value: inside double quotes bash runs what stands between backticks and expands `$` and, in an interactive shell, `!`, and PowerShell expands `$` and reads a backtick as an escape, so a name like `getUser` in backticks drops out of the message or arrives changed. Single quotes pass all of these through as written. Only an apostrophe needs care, by the shell of the tool you are calling:

- **bash**: `'\''`, as in `-m 'keep the cache'\''s key'`.
- **PowerShell**: doubled, as in `-m 'keep the cache''s key'`. A curly apostrophe also ends the string there, so write a straight one.

## Anti-patterns

Refuse to produce these:

- Subjects like `wip`, `fix`, `update`, `changes`, `stuff`, `misc`.
- `address review comments` without naming which.
- `feat: improvements` — type without a real subject.
- Mixing unrelated changes into one commit.
- Manually adding the AI attribution trailer.
- Subjects or bodies that restate the diff in prose.
- Past tense (`fixed`, `added`) or third person (`fixes`, `adds`).
- Subjects > 72 chars.
- Over-scoping like `feat(src/components/ui/forms/inputs/text)` — keep scope to one or two segments.

If the only message that fits is an anti-pattern, the **commit** is wrong, not the message. Split it.

## Breaking changes

Two markers, both required:

1. `!` after the type/scope in the header.
2. `BREAKING CHANGE:` footer describing the migration path.

```
feat(api)!: rename `getUser` to `fetchUser`

The old name conflicted with the cache layer's `get*` getters. The
new name is consistent with the `fetch*` pattern used for I/O calls
elsewhere in the module.

BREAKING CHANGE: clients calling `getUser` must migrate to
`fetchUser`. Behavior is identical; a codemod is available at
scripts/codemods/rename-getUser.sh.
```

Release tooling (semantic-release, release-please) consumes this footer to compute a MAJOR bump and populate the changelog. Make it useful.

## PR descriptions

When opening a PR (`gh pr create` or equivalent): open with one sentence on user-visible impact; list notable commits when the branch has > 3; call out anything reviewers should scrutinise (perf, security, migration); link the issue with `Fixes: #N`; do not append AI attribution (controlled by `attribution.pr` in settings). For the full PR-body shape, test-plan checklist convention, and worked examples, see `references/pr-descriptions.md`.

## Installation

This skill activates at `skills/commit-conventions/` in the Claude config dir (`CLAUDE_CONFIG_DIR`, default `~/.claude`; user-level) or `<repo>/.claude/skills/commit-conventions/` (project-level, overrides user-level on naming collision). Symlink or copy the directory; the frontmatter is identical in both cases.
