//! Carrier skill-invocation guard tests for the dispatch layer.

use std::fs;
use std::path::Path;

/// Whether `text` invokes `skill`, as opposed to merely naming or describing it.
///
/// An invocation is a `Skill("x"…)`, `Skill(x…)` or `Skill({skill: "x"…})` call,
/// or a backtick-quoted name followed by the noun "skill" and governed by an
/// invoke/load/run/call verb — directly ("invoke the `x` skill"), through a
/// coordinated mention ("invoke the `a` skill and the `x` skill"), or by a
/// trailing "(invoke it" — whose clause carries no negation cue. "A thin carrier
/// over the `x` skill" does not count. A mention inherits the verb only directly
/// after "and [the]": a comma list, "and then", an inflected verb ("Invoking") or
/// a prefixed one ("rerun") fails closed, so a carrier gives each skill its own verb.
fn invokes_skill(text: &str, skill: &str) -> bool {
    const NEGATIONS: &[&str] = &[
        "do not",
        "don't",
        "never",
        "no longer",
        "must not",
        "cannot",
        "can't",
        "rather than",
        "instead of",
    ];
    // How far back a negation cue may sit and still govern the phrase.
    const CLAUSE_WINDOW: usize = 160;

    let is_negated = |start: usize| {
        let window_start = text[..start]
            .char_indices()
            .rev()
            .take(CLAUSE_WINDOW)
            .last()
            .map_or(0, |(i, _)| i);
        let preceding = text[window_start..start].to_ascii_lowercase();
        let clause = match preceding.rfind(['.', '!', '?', '\n']) {
            Some(i) => &preceding[i + 1..],
            None => &preceding[..],
        };
        NEGATIONS.iter().any(|n| clause.contains(n))
    };

    for call in [
        format!("Skill(\"{skill}\""),
        format!("Skill({skill}"),
        format!("Skill({{skill: \"{skill}\""),
    ] {
        let mut cursor = 0usize;
        while let Some(rel) = text[cursor..].find(&call) {
            let start = cursor + rel;
            cursor = start + call.len();
            if text[cursor..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                continue;
            }
            if !is_negated(start) {
                return true;
            }
        }
    }

    let quoted = format!("`{skill}`");
    let mut cursor = 0usize;
    while let Some(rel) = text[cursor..].find(&quoted) {
        let start = cursor + rel;
        cursor = start + quoted.len();
        let Some(after_noun) = skill_noun_end(text, cursor) else {
            continue;
        };
        if !governed_by_invocation_verb(text, start) && !trailing_invoke_it(&text[after_noun..]) {
            continue;
        }
        if is_negated(start) {
            continue;
        }
        return true;
    }
    false
}

/// The byte offset just past the noun "skill" when it follows the closing
/// backtick at `after_quote`; markdown emphasis and a wrapped line break may
/// sit between. Accepts "skill", "skill's", "skill**"; rejects "skillset".
fn skill_noun_end(text: &str, after_quote: usize) -> Option<usize> {
    let rest = &text[after_quote..];
    let tail = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '*' || c == '_');
    let head = tail.get(..5)?;
    if !head.eq_ignore_ascii_case("skill")
        || tail[5..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(after_quote + (rest.len() - tail.len()) + 5)
}

/// Whether the backtick quote opening at `quote_start` is the object of an
/// invocation verb: "<verb> [the] `x`", or "… `y` skill[,] and [the] `x`"
/// where the `y` mention is itself so governed.
fn governed_by_invocation_verb(text: &str, quote_start: usize) -> bool {
    const VERBS: &[&str] = &["invoke", "load", "run", "call"];
    let trim = |s: &str| -> usize {
        s.trim_end_matches(|c: char| c.is_whitespace() || c == '*' || c == '_')
            .len()
    };
    let ends_with_word = |s: &str, word: &str| -> bool {
        let lower = s.to_ascii_lowercase();
        lower.ends_with(word)
            && !lower[..lower.len() - word.len()]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric())
    };

    let mut end = trim(&text[..quote_start]);
    if ends_with_word(&text[..end], "the") {
        end = trim(&text[..end - 3]);
    }
    let before = &text[..end];
    if VERBS.iter().any(|v| ends_with_word(before, v)) {
        return true;
    }
    if !ends_with_word(before, "and") {
        return false;
    }
    let before_and = text[..end - 3].trim_end_matches(|c: char| c.is_whitespace() || c == ',');
    let before_noun = &before_and[..trim(before_and)];
    if !ends_with_word(before_noun, "skill") {
        return false;
    }
    let quoted_end = trim(&before_noun[..before_noun.len() - 5]);
    if !before_noun[..quoted_end].ends_with('`') {
        return false;
    }
    match before_noun[..quoted_end - 1].rfind('`') {
        Some(open) => governed_by_invocation_verb(text, open),
        None => false,
    }
}

/// Whether the text after the noun opens a parenthetical "(invoke it".
fn trailing_invoke_it(after_noun: &str) -> bool {
    let rest = after_noun.trim_start();
    rest.get(..10)
        .is_some_and(|h| h.eq_ignore_ascii_case("(invoke it"))
        && !rest[10..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
}

/// Progressive-disclosure invocation guard. A skeletonised carrier must
/// still INVOKE each `flow-contract-*` skill it delegates to — `command_lint`
/// only catches CLI-flag drift, so without this test a carrier could silently
/// drop an "Invoke the `flow-contract-X` skill" line and no check would fail. For
/// each migrated carrier we assert the file text carries an invocation phrase
/// (see `invokes_skill`) for every expected skill. Same repo-root resolution +
/// graceful-skip-on-absent-files pattern as `command_lint`.
#[test]
fn carrier_invokes_required_skills() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = crate_dir.parent().expect("repo root").to_path_buf();
    let commands_dir = repo_root.join("claude").join("commands");
    if !commands_dir.exists() {
        eprintln!("carrier_invokes_required_skills: claude/commands/ not found, skipping");
        return;
    }

    // Expected carrier → required flow-contract skills mapping. A miss means
    // a skeletonised carrier dropped its delegation to a skill it must still
    // invoke. The test self-skips when `claude/commands/` is absent (a
    // packaged or partial checkout), so it guards this repo's own tree
    // rather than every checkout.
    let expected: &[(&str, &[&str])] = &[
        (
            "implement.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "backlog-capture",
            ],
        ),
        (
            "review.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-ledger-disposition-sweep",
                "flow-contract-vet-research",
                "backlog-capture",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "plan-new.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-plan-output-format",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "flow-contract-vet-research",
                "backlog-capture",
            ],
        ),
        (
            "review-plan.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-plan-output-format",
                "flow-contract-task-store",
                "flow-contract-vet-research",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "tdd.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-execution-record-schema",
                "backlog-capture",
            ],
        ),
        (
            "optimise.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-ledger-disposition-sweep",
                "flow-contract-vet-research",
                "backlog-capture",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "optimise-apply.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-apply-pipeline",
                "flow-contract-apply-dependency-sort",
                "flow-contract-apply-vet-implement-lite",
                "flow-contract-apply-rollback-protocol",
                "flow-contract-apply-constraints",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "review-apply.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-ledger-schema",
                "flow-contract-apply-pipeline",
                "flow-contract-apply-dependency-sort",
                "flow-contract-apply-vet-implement-lite",
                "flow-contract-apply-rollback-protocol",
                "flow-contract-apply-constraints",
                "flow-contract-user-inputs",
            ],
        ),
        (
            "plan-update.md",
            &[
                "tomlctl",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-execution-record-schema",
                "flow-contract-task-store",
                "flow-contract-plan-restructure",
                "flow-contract-reconciler",
                "flow-contract-vet-research",
                "backlog-capture",
            ],
        ),
        (
            "test-bootstrap.md",
            &[
                "flow-contract-showcase-bundle",
                "flow-contract-vet-research",
            ],
        ),
        (
            "backlog.md",
            &["tomlctl", "backlog-capture", "flow-contract-user-inputs"],
        ),
        (
            "review-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "optimise-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "review-plan-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "flow-contract-flow-context",
                "flow-contract-plansdirectory-prompt",
                "flow-contract-task-store",
                "flow-contract-plan-output-format",
                "review-v2-engine",
                "backlog-capture",
            ],
        ),
        (
            "plan-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "plan-v2-engine",
                "commit-conventions",
            ],
        ),
        (
            "implement-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "implement-v2-engine",
                "commit-conventions",
                "backlog-capture",
            ],
        ),
        (
            "apply-v2.md",
            &[
                "tomlctl",
                "v2-dialogue",
                "apply-v2-engine",
                "commit-conventions",
                "backlog-capture",
            ],
        ),
    ];

    let mut missing: Vec<String> = Vec::new();
    for (carrier, skills) in expected {
        let path = commands_dir.join(carrier);
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => {
                // A carrier we expect but cannot read is itself a miss.
                missing.push(format!("{carrier}: file not readable"));
                continue;
            }
        };
        for skill in *skills {
            if !invokes_skill(&text, skill) {
                missing.push(format!("{carrier}: missing invocation of `{skill}`"));
            }
        }
    }

    // Asserting the invocation TEXT is only half the contract: a carrier can
    // faithfully name a skill that no longer exists, and nothing else catches
    // that — `command_lint` gates its scan on `skill.exists()`, so a deleted
    // skill silently drops out of linting rather than failing.
    let mut required: Vec<&str> = expected
        .iter()
        .flat_map(|(_, skills)| skills.iter().copied())
        .collect();
    required.sort_unstable();
    required.dedup();
    let skills_dir = repo_root.join("claude").join("skills");
    for skill in required {
        if !skills_dir.join(skill).join("SKILL.md").is_file() {
            missing.push(format!(
                "claude/skills/{skill}/SKILL.md: required by a carrier but absent"
            ));
        }
    }

    if !missing.is_empty() {
        let mut msg = String::from(
            "carrier_invokes_required_skills: skeletonised carrier(s) dropped a \
             required flow-contract skill invocation:\n",
        );
        for m in &missing {
            msg.push_str(&format!("  {m}\n"));
        }
        panic!("{msg}");
    }
}

/// The predicate behind `carrier_invokes_required_skills`. A bare-substring
/// check passes every one of the rejected fixtures below, which is what made
/// the guard satisfiable by prose.
#[test]
fn invokes_skill_requires_an_invocation_phrase() {
    let accepted = [
        "Invoke the `flow-contract-vet-research` skill to load the vet pass.",
        "5. **Vet pass** — invoke the `flow-contract-vet-research` skill for the run.",
        "run the `backlog-capture` skill's check-then-add gate before minting",
        "honour the contract — **invoke the `flow-contract-plan-restructure` skill** to load it",
        "The pipeline belongs to the engine. **Invoke the `review-v2-engine` skill** and run it.",
        "Invoke the\n`flow-contract-showcase-bundle` skill.",
        "load the `research-methods` skill first",
        "call the `plan-update` skill with literal arg `status`",
        "run the candidate survey from the `flow-contract-showcase-bundle` skill (invoke it now)",
    ];
    for text in accepted {
        assert!(
            invokes_skill(text, text.split('`').nth(1).unwrap()),
            "should count as an invocation: {text}"
        );
    }

    // The second of two coordinated objects inherits the verb.
    for text in [
        "Invoke the `tomlctl` skill and the `flow-contract-flow-context` skill as stage 0 says.",
        "invoke the `tomlctl` skill, and the `flow-contract-flow-context` skill",
    ] {
        assert!(
            invokes_skill(text, "flow-contract-flow-context"),
            "a coordinated object should count: {text}"
        );
    }
    assert!(
        invokes_skill(
            "invoke the `a-one` skill and the `b-two` skill and the `c-three` skill",
            "c-three"
        ),
        "the verb should carry down a chain of coordinated objects"
    );
    assert!(invokes_skill(
        "call `Skill(\"plan-update\", \"status\")` now",
        "plan-update"
    ));
    assert!(invokes_skill("call Skill(plan-update) now", "plan-update"));
    assert!(invokes_skill(
        "First, `Skill({skill: \"research-methods\"})`.",
        "research-methods"
    ));
    assert!(!invokes_skill(
        "Never call `Skill(\"plan-update\")` here.",
        "plan-update"
    ));
    assert!(
        !invokes_skill("`Skill(\"plan-update-extra\")`", "plan-update"),
        "a longer skill name must not satisfy the call form"
    );

    // Descriptive mentions only: the shape of a carrier whose Run-section
    // handoff was deleted.
    let descriptive_only = "\
# /implement-v2 — run an approved v2 plan

> Thin carrier. The `implement-v2-engine` skill owns every step from pre-flight.

This command is a thin carrier over the `implement-v2-engine` skill.
";
    assert!(
        !invokes_skill(descriptive_only, "implement-v2-engine"),
        "a carrier that only describes the skill must fail the guard"
    );

    // A carrier whose only mention is a warning against the skill.
    let negative_only = "\
# /demo

Do NOT invoke the `flow-contract-vet-research` skill here; this carrier is
single-step and dispatches no research agent.
";
    assert!(
        !invokes_skill(negative_only, "flow-contract-vet-research"),
        "a negative sentence must not satisfy the invocation guard"
    );

    let rejected = [
        // Bare name, no noun — a cross-reference, not a delegation.
        (
            "per the `flow-contract-ledger-schema` contract",
            "flow-contract-ledger-schema",
        ),
        // Unquoted prose mention.
        (
            "the flow-contract-vet-research skill is documented elsewhere",
            "flow-contract-vet-research",
        ),
        // A frontmatter/path occurrence with no phrase at all.
        ("claude/skills/backlog-capture/SKILL.md", "backlog-capture"),
        // Word-boundary: the noun must be "skill".
        (
            "the `flow-contract-flow-context` skillset overview",
            "flow-contract-flow-context",
        ),
        // Quoted and followed by the noun, but no invocation verb governs it.
        (
            "see the\n`flow-contract-showcase-bundle` skill.",
            "flow-contract-showcase-bundle",
        ),
        (
            "emits the file per the `flow-contract-showcase-bundle` skill's Part 2",
            "flow-contract-showcase-bundle",
        ),
        (
            "The `tomlctl` skill loaded at Step 0 carries the idioms.",
            "tomlctl",
        ),
        // A verb governs a different object; "and the" coordinates with a
        // mention no verb governs.
        (
            "run the gate from the `a-skill` skill and the `backlog-capture` skill",
            "backlog-capture",
        ),
        // "Invoke" earlier in the sentence, but not governing this mention.
        (
            "Invoke it once; the `backlog-capture` skill owns the gate.",
            "backlog-capture",
        ),
        // The trailing form needs the word "it", not a prefix of a longer one.
        (
            "use the `backlog-capture` skill (invoke its gate)",
            "backlog-capture",
        ),
        // The unquoted call form, suffixed or negated.
        ("Skill(plan-update-extra)", "plan-update"),
        ("Never call Skill(plan-update) here.", "plan-update"),
        // Negation reaches a coordinated mention and the trailing form.
        (
            "Do not invoke the `tomlctl` skill and the `flow-contract-flow-context` skill",
            "flow-contract-flow-context",
        ),
        (
            "Never use the `backlog-capture` skill (invoke it later)",
            "backlog-capture",
        ),
        // A mention inherits the verb only directly after "and [the]".
        (
            "invoke the `a-one` skill, the `b-two` skill and the `c-three` skill",
            "b-two",
        ),
        (
            "invoke the `a-one` skill and then the `b-two` skill",
            "b-two",
        ),
        // Only the bare verb governs, not an inflected or prefixed form.
        ("Invoking the `backlog-capture` skill", "backlog-capture"),
        ("rerun the `backlog-capture` skill", "backlog-capture"),
    ];
    for (text, skill) in rejected {
        assert!(
            !invokes_skill(text, skill),
            "should not count as an invocation: {text}"
        );
    }
}
