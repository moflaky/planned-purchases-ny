# Sorting rules

One file per equipment type in this folder, plus [../shared.toml](../shared.toml) for wording that is not about one type. To add a type, add a file here. No code changes.

What belongs on the site is decided in [the guide](../../fixtures/labels/guide.md). These files try to say the same thing in words to look for.

## A type's file

| Key | What it is |
| --- | --- |
| `id`, `label` | The type's short name and its name on the page. Ids use small letters, digits and hyphens. |
| `order` | Its place in the filter list. Each type needs its own number. |
| `terms` | Words that name this type. |
| `passing` | Wording in which a term does not count. |
| `keep` | Wording in which a term counts even inside `passing`. |
| `hints` | Words that suggest the type without naming it. The filing goes to review. |
| `actions` | If given, only these count as doing something, instead of the shared list. |
| `adding` | Also count as doing something, except when beds only move on paper. |
| `paper_moves` | Wording for a move on paper. |
| `without_action` | A term with no action: `"review"` (the default) or `"not relevant"`. |
| `[[titles]]` | A `title`, the wording (`when`) that allows it and, if needed, wording anywhere in the filing that rules it out (`unless`). The first that fits is used. A title must never claim what the filing does not say. |

## Writing a phrase

| You write | It matches |
| --- | --- |
| `linear accelerator` | These words together. Also `linear accelerators`. |
| `rooms` | Only the plural. |
| `CT` | Only in capitals, because the word is written in capitals. Not inside another word. |
| `Scanner` | Any capitals: `scanner`, `SCANNER`. |
| `renovat*` | Any word that starts so: renovate, renovation. |
| `bi-plane` | `bi-plane`, `Bi Plane`. Not `biplane`, which needs its own entry. |
| `new .. MRI` | Only small words or numbers between, at most 12: `new 3 T MRI` needs `T` in `small_words`. |
| `certify ... beds` | A few words of any kind between. |

A phrase never reaches across a comma or the end of a sentence.

A title's wording counts only if the text ends there, or a word of `name_ends` in `shared.toml` comes next. So `new operating room` is not read out of `new operating room lights`. With no title that fits, the filing's own opening words are used, less any of the `title_openings`.

A mistake in a file (a misspelled key, a stray character, two types with one id) stops the run with an error that names the file.

## Checking a change

```powershell
cargo test --locked
```

```powershell
cargo run -p pp-pipeline --example score -- fixtures/labels/c.json --details
```

The tests fail if any labeled filing is sorted differently from its label.
