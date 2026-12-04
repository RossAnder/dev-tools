Status: done — Prove moved to references/prove.md and the cold read to references/cold-read.md, every link and citation updated

```toml run-note
files_touched = [
  "claude/skills/plan-v2-engine/references/prove.md",
  "claude/skills/plan-v2-engine/references/cold-read.md",
  "claude/skills/plan-v2-engine/references/write-and-prove.md",
  "claude/skills/plan-v2-engine/references/elaborate.md",
  "claude/skills/plan-v2-engine/SKILL.md",
]

[[deviations]]
what = "Each new file opens with a `#` title and a one-paragraph intro (what `<slug>`, `<scratch>` and record payloads mean, and when the file is read); cold-read.md's heading is `## 4c. Cold read` rather than `###`, and prove.md keeps a two-line `### 4c. Cold read` pointer between 4b and 4d"
why = "The moved text uses `<slug>` and `<scratch>` defined only in write-and-prove's intro, and a file opening at `###` skips levels; heading text, and so every slug (#4a-check-the-store, #4b-premises, #4c-cold-read, #4d-probes), is unchanged. The pointer keeps Prove's stated order readable in prove.md"
means = "Move section 4 verbatim"

[[deviations]]
what = "Bare in-section references that now cross files became links: 'as in 4c' (prove 4d), 'section 1, Milestones' and the `How many` rule (prove), 'as in 4a/4b', 'rewritten in 4d' (cold-read); write-and-prove section 1's '(section 4d)' and its intro now link prove.md, and its section 4 is a one-line pointer"
why = "Without a link these name a section in another file; the constraint allows link-only changes to moved text"
means = "Moved text is verbatim except links"

[[checks]]
command = "test -f claude/skills/plan-v2-engine/references/prove.md && ! grep -rq 'write-and-prove.md#4' claude/skills"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `references/prove.md` (new): write-and-prove section 4 (4a, 4b, 4d, 4e) verbatim except links, with a pointer for 4c. Verified with a `diff` of the old line ranges against the new file: only the link edits differ.
- `references/cold-read.md` (new): section 4c verbatim except links, same diff check.
- `references/write-and-prove.md`: section 4 removed; a short `## 4. Prove` pointer names both files; the intro and Design's baseline-gate sentence link prove.md.
- `references/elaborate.md`: the #4a, #4b, #4c, #4d links and the unanchored citations (outcome table, status table, "Apply the results", "Rerun a milestone's cold read", verdict table, "Relaunch") now name prove.md or cold-read.md.
- `SKILL.md`: the Prove step-table row, the References list (now three entries) and the Re-entry line naming the cold-read Relaunch rule.

The dispatch tests (56) pass, including `skill_markdown_links_resolve`. No file outside the task's files names a moved anchor: `implement-v2-engine/SKILL.md` and `review-v2-engine/references/plan-flow.md` cite write-and-prove section 1's "Outside facts", which stays.
