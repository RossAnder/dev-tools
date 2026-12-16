Status: done — pytest `-k` is read as naming no test only when some top-level `or` clause holds no keyword outside a `not`

```toml run-note
files_touched = ["tomlctl/src/gate/runner/python.rs", "tomlctl/tests/agents_audit.rs"]

[[deviations]]
what = "Parse the -k expression with pytest's precedence (or < and < not, parentheses) and ask whether every match must match some keyword, instead of a flat split on top-level `or`"
why = "A flat split misreads nested forms such as `not (cart and slow)` or `(cart or (not slow))`; the evaluator agrees with the split on every flat expression and handles nesting. An expression that does not parse falls back to the earlier rule (negated when it holds `not`)"
means = "split on a top-level `or`"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 50"
result = "pass"
```

## What changed

- `tomlctl/src/gate/runner/python.rs`: the `-k` negation check is now `keyword_negated`, which
  tokenises the expression into words and parentheses, parses it as pytest's `-k` grammar into a
  keyword-free tree, and reports negated when a test matching none of its keywords can match
  (`not slow`, `cart or not slow`, `not (cart and slow)`). `cart and not slow`,
  `(cart or bag) and not slow` and `not not cart` still name tests; a word merely containing
  `not` (`not_slow`, `test_cart[not]`) is a keyword. The earlier working-tree edit (the
  `NEGATIONS` table and `selection_names_unless` call) was kept. Added the unit test
  `a_keyword_expression_names_no_test_when_a_clause_holds_no_positive_keyword`.
- `tomlctl/tests/agents_audit.rs`: added `uv run pytest -k 'not slow'` and
  `uv run pytest -k 'a or not b'` to the flagged list of
  `narrow_runs_on_every_stack_are_allowed_and_whole_runs_are_flagged`; `cart and not slow` stays
  in the narrowed list.

The task check (lint, narrow and both accept checks) passed.
