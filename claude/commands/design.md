---
description: Find, write down, change or grade a project's design with the user — the design document and `.claude/design.toml`, built from the code, a conversation and reference images or links
argument-hint: '[--area <name>] [what to work on, with any image paths or links]'
---

# /design — work on the design

> Thin carrier. The `design-language` skill owns the whole session; this file checks the session can run it, binds the arguments, and hands over.

## Bindings

| Binding | Value |
|---|---|
| `--area <name>` | The one area the session reads, asks about and writes, as the skill's One area rule says |
| Anything else | What the user wants to work on, any image paths or links in it included |

## Pre-flight

Before anything else, invoke the `flow-preflight` skill and run its `design` row. Any failure it reports stops the command.

## Run

Invoke the `design-language` skill and follow it, with `$ARGUMENTS` and the bindings above.
