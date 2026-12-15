Verdict: No similarity, area or evidence threshold safely names the same item: only an identical normalised summary does (2 pairs, both true repeats, both missed today because `tomlctl/src/backlog/ids.rs:30` hashes kind and area); above that, text should only rank about five candidates for the agent to judge, and area alone should stop counting as a match (`tomlctl/src/backlog/check.rs:139`).

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = []

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 121
claim = "The match ladder: trigram, words, area, tags, with the first that applies reported"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 41
claim = "Two shared leading area components are enough for a related verdict"

[[source]]
path = "tomlctl/src/backlog/check.rs"
line = 379
claim = "Candidates sort by rung first, then score, and the list is capped at five"

[[source]]
path = "tomlctl/src/backlog/normalise.rs"
line = 22
claim = "Trigram Jaccard threshold 0.75 for likely-duplicate; word Jaccard 0.35 for related at line 27"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 30
claim = "The fingerprint covers kind, area and summary"

[[source]]
path = "claude/skills/backlog-capture/SKILL.md"
line = 49
claim = "What an agent is told to do with likely-duplicate and related"

[[source]]
path = ".claude/backlog.toml"
line = 5246
claim = "This repository's store, one of the seven measured"
```

## Answer

- **May be called the same item:** the existing fingerprint match, plus an identical normalised summary whatever the kind or area. The second rule joins 2 pairs in 1.6 million, both real repeats.
- **Must be left to the agent:** everything else. At today's `likely-duplicate` line (trigram 0.75) 1 of 3 joins is wrong. At trigram 0.50, 9 of 13 are wrong; at 0.35, 57 of 78.
- **Why text fails:** the store holds many sibling rows worded alike, such as "file X is over the line cap" or "case Y fails under load and passes alone". They score as high as true repeats.
- **Text ranks well.** For 28 judged repeats, the older row was in the top five by trigram score for 26; today's `check` lists it in the top five for 20 and not at all for 8.
- **Area is noise.** It alone decides the verdict for 86% of rows, with a median of 46 matches per capture. None of 90 sampled low-text area matches was a repeat.
- **Shared evidence is a supporting signal only.** One repeat turned up in 120 sampled pairs sharing evidence. With a rare-word score of 0.4 or more, 4 of 11 were repeats and 3 more overlapped.
- **Suggested shape:** `same` for identical normalised text; otherwise the top five by text score, marked "read these", with shared area or evidence shown as a fact beside each. Grouping sibling rows into one piece of work is a separate use, where the same scores do much better.
- **Limits:** one reader judged the pairs, mostly from summaries, and 18 of the 22 repeats in the main set come from one repository.

## How it was measured

2,767 rows in 7 stores (862 here, then 1,575, 109, 123, 51, 32 and 15 in repo-1 to repo-6), giving 1,625,881 within-repository pairs. An eighth listed repository has no backlog store. The trigram and word scores were ported from `normalise.rs`; one live `backlog check` probe returned the same scores as the port for its top two rows.

Every pair at trigram 0.35, word 0.35, rare-word cosine 0.40 or summary-plus-context cosine 0.35 was judged (195 pairs). A further 320 were sampled from the weaker matches. Scores were hidden while judging. Labels:

- **same**: one fix settles both, or a repeat sighting of one fault;
- **overlap**: one row contains part of the other;
- **sibling**: the same kind of fault in another place, or a follow-up;
- **different**: unrelated faults.

Siblings and different pairs both count as wrong joins, because folding them loses a piece of work.

| Signal and threshold | Pairs | Same | Overlap | Sibling | Different | Share same |
|---|---|---|---|---|---|---|
| trigram 0.75 (today's `likely-duplicate`) | 3 | 2 | 0 | 1 | 0 | 67% |
| trigram 0.60 | 6 | 3 | 1 | 2 | 0 | 50% |
| trigram 0.50 | 13 | 3 | 1 | 9 | 0 | 23% |
| trigram 0.40 | 42 | 8 | 3 | 30 | 1 | 19% |
| trigram 0.35 | 78 | 13 | 8 | 55 | 2 | 17% |
| word 0.60 | 6 | 3 | 0 | 3 | 0 | 50% |
| word 0.50 | 16 | 4 | 2 | 10 | 0 | 25% |
| word 0.35 (today's `related`) | 81 | 9 | 7 | 64 | 1 | 11% |
| rare-word cosine 0.60 | 20 | 7 | 2 | 10 | 1 | 35% |
| rare-word cosine 0.40 | 123 | 17 | 11 | 89 | 6 | 14% |
| summary plus context 0.50 | 12 | 3 | 0 | 9 | 0 | 25% |
| rare-word 0.40 and same area | 45 | 7 | 7 | 31 | 0 | 16% |
| rare-word 0.40 and a shared evidence file | 11 | 4 | 3 | 4 | 0 | 36% |

| Weaker matches, sampled | Pairs | Sampled | Same | Overlap |
|---|---|---|---|---|
| shared evidence `file:line` | 239 | 70 | 1 | 0 |
| shared evidence file, different line | 1,240 | 50 | 0 | 0 |
| rare-word cosine 0.30 to 0.40 | 211 | 60 | 5 | 0 |
| rare-word cosine 0.20 to 0.30 | 1,526 | 50 | 0 | 3 |
| identical area, text below 0.20 | 14,855 | 50 | 0 | 0 |
| two or more leading area parts, text below 0.20 | 242,965 | 40 | 0 | 0 |

Scaling the 0.30 to 0.40 sample gives about 18 more repeats (95% range 6 to 38) on top of the 22 found, so roughly 40 in total. Today's 0.75 line finds 2 of them.

## Findings

- **Library/API or file**: `tomlctl/src/backlog/ids.rs:30` `BACKLOG_FINGERPRINT_FIELDS`
- **Source**: pair scan over the 7 stores for equal normalised summaries
- **Evidence-grade**: high for the count, medium for the rule, since two pairs is a small base
- **Finding**: An identical normalised summary is the only text signal with no wrong join, and the fingerprint misses it when kind or area differs.
- **Details**: Two pairs in repo-1 have word-for-word equal summaries. One pair differs in area, the other in kind and area, and the user later dismissed one row of each as a duplicate. `index_by_dedup` (`check.rs:240`) looks up the full fingerprint only, so both reached the trigram rung. No store holds two rows with the same stored fingerprint.
- **Counter**: A short generic summary reused for two areas would be joined wrongly; none exists in these stores, though the median summary is about 15 words.
- **Impact on plan / report**: `check` may answer "same item" on normalised summary alone. No stored id needs to change, since this is a second lookup rather than a new hash.

---

- **Library/API or file**: `tomlctl/src/backlog/normalise.rs:22` `SIMILARITY_STRONG`, and `:27` `SIMILARITY_RELATED`
- **Source**: the first table above
- **Evidence-grade**: medium
- **Finding**: No threshold on any of the four text scores separates repeats from siblings, so none should join rows automatically.
- **Details**: The wrong pair at trigram 0.75 or above is two similar backends for two different hosts, scoring 0.78. Another true sibling pair, two reference files near the same line ceiling, scores just under 0.75. Meanwhile real repeats go as low as trigram 0.14. Line-cap and fails-under-load rows make up 72 of the 145 siblings in the main set, but removing them barely helps: at rare-word 0.40 the share of true repeats moves from 14% to 17%.
- **Counter**: A second reader who counts siblings as the same problem would reverse this; on that reading nearly every pair above trigram 0.45 is a correct join.
- **Impact on plan / report**: Reword `likely-duplicate` as a prompt to read, or drop it. Lowering its threshold to catch more would mostly add siblings.

---

- **Library/API or file**: `tomlctl/src/backlog/check.rs:139` `Probe::grade`, area rung, with the sort at `:379`
- **Source**: replay of each row against the rows created before it; live probe `tomlctl backlog check --area tomlctl/src/backlog --limit 6`, whose header read `"limited":{"shown":6,"total":413}`
- **Evidence-grade**: high
- **Finding**: The area rung swamps the verdict and hides weaker text matches; rank by text and show area as a fact.
- **Details**: In the replay the strongest reason was area for 2,393 of 2,767 rows, words for 58, tags for 36, trigram for 3, and 277 were novel. 2,157 rows had more matches than the five shown. Because area needs two shared leading parts, a repeat filed under another directory with middling text is not listed at all, which is what happened to 8 of the 28.
- **Counter**: The 28 pairs were mostly found by text similarity, which flatters text ranking. The check that avoids this is the next finding.
- **Instances**: the rung at `check.rs:139` and its constant at `:41`; the advice row at `claude/skills/backlog-capture/SKILL.md:50`. Read from these files only, so incomplete (≥3)
- **Impact on plan / report**: `related` on area alone carries no information. B-4053fd70, already resolved, stopped agents linking such rows but left the rung in place.

---

- **Library/API or file**: duplicate links and dismissals recorded in repo-1's store
- **Source**: 22 pairs taken from `duplicate_of`, dismissal reasons and one "same root cause" resolution, chosen without using similarity
- **Evidence-grade**: medium
- **Finding**: Text ranking finds most recorded duplicates but not rows folded under a general "these tests fail under load" row, which need judgement.
- **Details**: Nine of the 22 are individual failing tests folded under one general row; by trigram, 3 of those 9 rank in the top five. Of the other 13, 11 rank in the top five, by trigram and by rare-word score alike. Today's text rungs (trigram 0.75 or word 0.35) catch 6 of the 22. One of the misses has a broken summary of a single dash, so no text measure could find it.
- **Counter**: All 22 come from one repository and reflect what its user chose to record.
- **Impact on plan / report**: The existing trigram score is good enough for ranking; the rare-word score did no better here, so a new measure is not justified. General rows need an agent or a deliberate grouping step.

---

- **Library/API or file**: `evidence` on backlog rows, not read by `Probe::grade` (`tomlctl/src/backlog/check.rs:121`)
- **Source**: both tables above
- **Evidence-grade**: medium
- **Finding**: Shared evidence is too sparse and too broad to match on, but it is worth showing beside a text candidate.
- **Details**: 1,233 of 2,767 rows (45%) have any evidence and 969 (35%) give a line. Of the 22 repeats, 6 had a file on both rows and 5 of those shared one. Linking rows by shared file chains 249 rows into one group, because rows minted from one sweep cite the same file. Ten rows share a single evidence line.
- **Counter**: The 4 repeats in 11 pairs at rare-word 0.40 is a small count, and another store could differ.
- **Impact on plan / report**: Print "shares evidence file" on a candidate; give it no verdict of its own.

---

- **Library/API or file**: grouping for a cleanup round, as against `backlog check`
- **Source**: the first table, reading same, overlap and sibling together
- **Evidence-grade**: medium
- **Finding**: The scores that fail for "same item" do well for "worth planning together".
- **Details**: At trigram 0.35, 76 of 78 pairs were at least siblings, and at rare-word 0.40, 117 of 123. Groups stay small: the largest chain is 9 rows at trigram 0.35 and 14 at rare-word 0.40, but 30 at 0.30.
- **Counter**: Siblings were judged by kind of fault, not by whether one change would fix them, so a group may still split into several tasks.
- **Impact on plan / report**: A cleanup round can propose groups from text at these thresholds, for a person or agent to confirm.

Coverage: read `normalise.rs` to its tests, `check.rs` to line 420, the first 80 lines of `ids.rs`, and the `backlog-capture` skill in full. Checks run: pair scan, 515 pairs judged, replay in creation order, recorded-duplicate ranking, one live `check` probe. Ruled out: tags as a matching signal (2,781 pairs share two or more, not judged); requiring the same named file or symbol in both summaries (at rare-word 0.40, only 16 pairs name exactly the same ones and 5 of those are repeats); existing `related` links as a truth set (median rare-word score 0.11, many of them from area matches). Not measured: matches across repositories, a second reader's agreement, embedding or model-based matching, and the four smallest stores on their own, which gave no pair at rare-word 0.40.
