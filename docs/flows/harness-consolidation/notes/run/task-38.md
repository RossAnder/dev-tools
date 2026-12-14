Status: done — lumina removed from the five ignore, attribute and workspace files

```toml run-note
files_touched = [".gitignore", ".gitattributes", "Cargo.toml", "tomlctl/Cargo.toml", ".cargo/config.toml"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 38"
result = "pass"
```

## What changed

- .gitignore: dropped the bun.lock comment and the lumina/web/bun.lock negation.
- .gitattributes: dropped the whole `*.sql` stanza, which existed only for lumina's sqlx migrations.
- Cargo.toml: removed "lumina" from the exclude list (statusline kept) and reworded the comment.
- tomlctl/Cargo.toml and .cargo/config.toml: reworded comments to drop lumina.
