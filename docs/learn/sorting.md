# How sorting works

The state sends filings; the page wants the ones a rep could act on. [`sort`](../../crates/core/src/sorting/decide.rs#L140) takes one filing and answers **listed** (types and a title), **not relevant** or **review**, and says which rule decided.

## One real filing

Filing 251230, NYU Langone Hospital-Brooklyn: *"Decertify 10 Physical Medicine and Rehabilitation Beds, Relocate 20 Physical Medicine and Rehabilitation Beds to the 3rd floor of the Augustana Building, and perform renovations to update 11 patient rooms"*.

1. The text is [split into words](../../crates/core/src/sorting/words.rs#L24), so rules match whole words.
2. **New operator?** No. If it were, [it would stop here](../../crates/core/src/sorting/decide.rs#L146).
3. **Removals.** `Decertify` is in [`removals`](../../config/shared.toml#L25). Everything from it up to the next action, `Relocate`, is [set aside](../../crates/core/src/sorting/decide.rs#L249). The 20 beds survive. Had the filing gone on to "install a new one", what was removed [would count again](../../crates/core/src/sorting/decide.rs#L278).
4. **Each type** [looks for its words](../../crates/core/src/sorting/decide.rs#L377). Beds finds `beds` and `patient rooms`.
5. **Is anything happening to them?** Beds need [building work or new beds](../../config/equipment/beds.toml#L64); a change of use is not enough. `Relocate` counts.
6. **Title:** the [first template](../../crates/core/src/sorting/title.rs#L20) the text supports: "Patient room renovation". With none, the state's own words, which claim nothing new.

Had nothing been listed, it would [go to a person](../../crates/core/src/sorting/decide.rs#L200) if it had a doubt (blank, a tower, an unnamed scanner, a removal that something unnamed may replace), and be dropped with a reason if not.

## Why rules in files, not code or an AI model

| | Rules in config | Rules in code | AI model per filing |
| --- | --- | --- | --- |
| A new type | a new file | a release | a changed prompt |
| Why this answer? | the exact word | the line of code | the model's account, which may not be the real cause |
| Same input tomorrow | same answer | same answer | may differ, and changes with the model |
| Cost and keys | none | none | per call, plus a secret to guard |
| Wording never seen | missed or sent to review | the same | usually understood |

An **AI model** would be the better choice if filings were long and free-form, if each state worded things differently enough that lists could not keep up, or if the question needed judgment ("is this a real purchase?"). It was used once here, to [label test filings](testing-the-rules.md), where a person cannot be asked thousands of times and a mistake does not reach the page. A middle design: rules decide, and a model reads only the review list.

## Precision against recall

Each rule trades one for the other. Listing on any mention of `bed` finds every bed project (recall) but also nursing homes changing owner and a "46-bed facility" mentioned in passing (precision). Requiring an action and ignoring removals buys precision, and risks dropping an unusual wording. The **review list** is the third answer: doubtful filings are not published and not forgotten. It only works while it is short enough to read. A missed purchase costs more than an extra row, so where the words cannot settle it (a removal that may be a replacement, "OR" in a description written all in capitals) the answer is review, not a guess.

The misses on filings kept aside while writing the rules show both sides: *"replace a PET/MRI unit with a PET/CT scanner"* lists MRI, which is being replaced away, and *"renovate and expand a vacant surgical suite"* is dropped because `vacant` usually marks a room that is only mentioned.

## Two Rust ideas

**Enums that carry data.** [`Decision`](../../crates/core/src/sorting/decide.rs#L15) is one of three shapes, and only `Listed` has a title. "Listed with no type" or "review with a title" cannot be written, and every `match` must handle all three.

**Check once, then trust the type.** The files are read into plain structs of strings, and [`RuleSet::new`](../../crates/core/src/sorting/config.rs#L161) turns them into parsed phrases or an error naming the file. Sorting takes only a `RuleSet`, so it cannot fail and never meets a typo halfway through a run. The [loader](../../crates/pipeline/src/config.rs#L12) does the file reading, which keeps `pp-core` free of it.

**Short answer.** "Words live in config, the engine knows only the shapes: actions, removals, mentions. Config is validated into a type up front, and every answer names the rule behind it so a wrong one can be traced."
