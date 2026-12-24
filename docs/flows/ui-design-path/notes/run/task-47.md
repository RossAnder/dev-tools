Status: done — one script saves a round's and a direction's patch, and both texts call it

```toml run-note
files_touched = [
  "claude/skills/ui-capture/scripts/save-patch.sh",
  "claude/skills/implement-engine/references/surface-loop.md",
  "claude/agents/direction-builder.md",
  "claude/skills/ui-capture/fixtures/self-test.sh",
]

[[deviations]]
what = "new files are noted by name in a throwaway index holding HEAD, and one git diff writes the whole patch, instead of a second --no-index diff for each new file"
why = "one command handles every kind of file, and what the user has staged cannot change the result; the cost is that git may write its empty blob into the object store"
means = "the two-command form the texts used before"

[[deviations]]
what = "the script also refuses a folder, and a call where nothing differs from HEAD"
why = "a folder would leave its new files out or take in too much, and git apply rejects an empty patch without saying why"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 47"
result = "pass"
```

## What changed

- `save-patch.sh`: `save-patch.sh <patch> <file>...`, run from anywhere inside a git tree. Names are taken literally, so brackets need no escape. Besides the options the task names, it fixes the settings that would also spoil a patch: text conversion, renames, `diff.relative`, the context size, and `apply.whitespace` in the proof. The draft is written beside the target and moved into place only once `git apply --check -R` passes, from the top of the tree. On a failure an earlier patch at that path stays as it was. An unknown option exits 2, as in `render.sh`; every failure the task lists exits 1.
- `surface-loop.md`, step 4: the call, where the script is found, which files to name, and what a failure asks for. The order, straight after the last capture and before any other edit, is unchanged, and so is step 7.
- `direction-builder.md`: the call in place of the commands, a pointer to `grades.md` in place of the grade table, and the sentence after the file-edits block now names the script. The shared blocks are untouched.
- `self-test.sh`: `test_save_patch`, in its own scratch repository, covers what the task lists. It also calls the script from a folder below the top, checks that an unnamed edited file which a bracket pattern would match stays out, and checks that a path nobody has is refused.

By hand, in a scratch repository, I also tried a symlink, an empty file, an ignored file, a file already staged, a mode change, a path outside the tree, `diff.context=0` and `apply.whitespace=error`. Each behaved as it should.

Nothing was run on Windows.
