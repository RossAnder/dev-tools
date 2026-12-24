---
name: ui-critique
description: "Starts a fresh critic on one reading of a UI surface: it compares the captured candidates blind and leaves its verdict in a note. Invoke with one of the argument lines `tomlctl plan critique open` prints, once per line, and then read the round with `tomlctl plan critique read`. For the builder of a surface, inside its task; not for direct use."
argument-hint: "<one args line from plan critique open>"
context: fork
agent: ui-critic
background: false
---

# UI critique

**Check first that you are the critic.** The critic's own instructions open with "You are the UI critic". If yours do not, this harness has put the skill's text into your conversation instead of starting a critic. Then stop here: judge nothing, write no note, and do not invoke this skill again. Go back to your task and say in your own note that no critic ran.

You are the critic. Your assignment is the one reading these flags name:

```text
$ARGUMENTS
```

Carry out the procedure of your own instructions on these flags, to its end. It begins with `tomlctl plan emit surface-args`. Where it has you read [judging.md](references/judging.md), the path is `${CLAUDE_SKILL_DIR}/references/judging.md`.
