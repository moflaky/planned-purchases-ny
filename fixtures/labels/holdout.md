# Held-out filings

The sorting rules are judged on filings their author has not read. Those filings and their labels are not in the repo until the rules are frozen.

**Whoever writes the rules must not redraw them.** The seed, word list and method below are enough to work out which filings were chosen. Do not do that, do not run the word list over 2023 or 2024 filings to read the matches, and do not ask for the held-out files.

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

## Proof that the labels came first

SHA-256 of the labeled file, recorded once the owner has signed it and before the rules are frozen:

`not signed yet`
