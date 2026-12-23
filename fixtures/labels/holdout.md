# Held-out filings

The sorting rules were judged on filings their author had not read: [holdout.json](holdout.json). They and their labels stayed out of the repo until the rules were frozen and scored.

**They are now a regression set, not a hidden test.** Anyone changing the rules can read them, so a later score on them says nothing about filings the rules have never seen. Measuring that again needs a fresh draw.

## Score

Text only (without the state's application type), rules at commit `e841792`:

| Set | Result |
| --- | --- |
| Sample of 100 | precision 93.7% (59 of 63), recall 96.7% (59 of 61) |
| Unscored check of 30 (no equipment word) | all 30 correctly left out |

To score the current rules on them:

```sh
cargo run -p pp-pipeline --example score -- fixtures/labels/holdout.json
```

The daily job does not use this file, so it never blocks a deploy.

## How they were drawn

- Source: the state dataset, filings received in 2023 and 2024, retrieved 2026-12-22.
- Filings received in those years: 1,286. Blank descriptions, left out of both draws: 89.
- Pool with an equipment word: 312. Without one: 885.
- Seed: `20261222`. Filings are ordered by SHA-256 of `seed:project number`, and the first N are taken.
- **Sample:** 100 from the pool with a word. This is what the pass mark is measured on.
- **Unscored check:** 30 from the pool without one. It shows what the word list misses and is not part of the pass mark.
- SHA-256 of the frozen snapshot: `1f5b395d0cc310f59d231716624c066a7eeba8889a27be31dbe106b40eab770b`

## Word list

Deliberately broader than any sensible rule. A description is in the pool if it matches at least one of these regular expressions. Case is ignored, except for `OR`, `PET`, `CAT` and `EP`.

```
\bbeds?\b          \bbassinets?\b     \bICU\b|\bPICU\b|\bNICU\b
\bCT\b             \bCAT\b            \bPET\b
\bMRI\b            magnet             scan
tomograph          imaging            radiolog
\bx-?ray           fluoroscop         mammograph
angio              ultrasound         nuclear|camera
accelerator|\bLINAC\b                 radiation|radiotherap|radiosurg|brachytherap
oncolog|cancer     knife              operating
\bORs?\b           surg               procedure
cath               electrophysiolog|\bEP\b
intervention       endoscop           lithotrip
robot              c-arm|bi-?plane    equipment
machine            simulator
```

## How the labels were made

AI made these labels. No person checked the held-out labels. The owner accepted this method instead of labeling by hand.

- The labelers followed a nine-rule written guide, [guide.md](guide.md), based on fixtures A and B and the answers for fixture C.
- Two Claude models (Opus and Sonnet) each labeled all 184 filings (fixture C, the sample and the unscored check) separately, from the guide and the text only. They agreed on all 184, exact types included.
- A third reading (Opus) argued both sides of 44 of them: the 24 hardest (a labeler was unsure, or an earlier draft suggestion differed) and 20 ordinary ones. It matched on included or not for all 44, and on exact types for 43. For the other one, the 2 to 1 majority stands.

| Set | Filings | Included | Not included |
| --- | --- | --- | --- |
| Sample | 100 | 61 | 39 |
| Unscored check | 30 | 0 | 30 |

### Limits

- Related models can share blind spots. Full agreement shows that the guide is clear, not that the answers are right.
- Passing the test means the rules agree with the guide as Claude reads it. It does not mean a sales rep or the owner would agree.

## Proof that the labels came first

SHA-256 of the final labeled file, recorded before the rules were written. `holdout.json` has the same hash:

`6fdea1189d3da002711845097f88e646cf34c80f3a9408b5dacf015a2999142c`
