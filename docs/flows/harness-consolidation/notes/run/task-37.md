Status: parked — .claude/settings.json is under .claude/, which workers never write; the marketplace and .mcp.json parts are done

```toml run-note
files_touched = ["claude/plugins/.claude-plugin/marketplace.json", ".mcp.json"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 37"
result = "not-run"

[handover]
reason = "Workers may not write under .claude/, and a settings file is not an allowed request write."
action = "In .claude/settings.json remove the SessionEnd hooks block (http ingest to 127.0.0.1:24817), the enabledPlugins block (lumina@dev-tools-local) and the plansDirectory line, keeping permissions and the tomlctl block."
when = "Before milestone B's gate."
done_when = "! rg -q 'lumina|plansDirectory|24817' .claude/settings.json claude/plugins/.claude-plugin/marketplace.json exits 0."
```

## What changed

- claude/plugins/.claude-plugin/marketplace.json: removed the lumina plugin entry and the lumina mention in the metadata description (that text would also have failed the accept check).
- .mcp.json: deleted (lumina was its only server).
- .claude/settings.json: not edited, because it is under .claude/. A ready copy of the target content is at /tmp/claude-1000/s/652245657457/scratchpad/s.json (permissions and tomlctl blocks only). The accept check fails until it is applied. The task check was not run for the same reason.
