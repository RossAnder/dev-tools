Status: done — lumina, its plugin and the ADRs are archived with history in ~/Dev/lumina-archive and removed from this working tree

```toml run-note
files_touched = ["lumina", "claude/plugins/lumina-story-blocks", "docs/adr"]

[[deviations]]
what = "Copied the git-ignored local dev database lumina/lumina.db into the archive working tree (untracked, listed in the archive's .git/info/exclude) before deleting lumina/ here"
why = "It was the one ignored file under lumina/ holding data rather than build output (the others were web/dist and web/node_modules); rm -r would have destroyed it irreversibly, and keeping an untracked copy beside the archive is free and easy to delete later"
means = "remove lumina/ with rm -r"

[[deviations]]
what = "The archive's initial commit is a README.md describing the archive's layout and source commit"
why = "git subtree add refuses an empty repo, and the detail left the initial commit's content open; a README is the most useful placeholder"
means = "an initial commit"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 36"
result = "pass"
```

## What changed

- Scratch clone (`git clone --no-local`) of this repo at 273e9eac; `git subtree split --prefix=lumina -b crate` (374 commits) and `--prefix=claude/plugins/lumina-story-blocks -b plugin` (67 commits). Each split branch's tree was checked equal to `HEAD:<prefix>` before use.
- `~/Dev/lumina-archive`: `git init -b main`, an initial README commit, `git subtree add` of `crate` under `lumina/` and of `plugin` under `claude/plugins/lumina-story-blocks/`, then one snapshot commit adding `archive/flows/` (the 29 lumina flow dirs from survey-5 section 4), `archive/plans/` (49 files: the 29 flows' plans with their premerge/revised/preflight/CENSUS/FOLLOWUP siblings and the four lumina briefs) and `archive/adr/` (0001-0006). 445 commits on HEAD; no remote; no `.claude/flows/` in the archive.
- This repo: `rm -r lumina claude/plugins/lumina-story-blocks docs/adr`. No git command wrote here; the deletions are unstaged for the orchestrator. The lumina flow dirs and plans remain here, as the task says.
- Ignored build output under lumina/ (`web/dist`, `web/node_modules`, about 200 MB) was deleted with the tree and not archived.
