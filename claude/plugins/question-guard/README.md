# question-guard

A Claude Code mod that checks every `AskUserQuestion` call before the dialog opens. It refuses a call, with a one-line fix the model reads and acts on, when a question has fewer than two or more than four options, or when an option asks the user to type: "tell me", "type your" or "type it" anywhere in a label or description, or a label that opens with "specify" or "describe". A call holding several questions is never refused for that alone.

Install it once at user scope from the `dev-tools-local` folder marketplace:

```bash
claude plugin install question-guard@dev-tools-local --scope user
```

Each refusal is counted per rule in the plugin's own store, under `denials.option-count` and `denials.asks-to-type`. Uninstall with `claude plugin uninstall question-guard`.

Check it with `claude plugin validate claude/plugins/question-guard` and `claude plugin test claude/plugins/question-guard`.
