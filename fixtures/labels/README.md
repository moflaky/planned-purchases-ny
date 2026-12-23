# Labeled filings

Real New York filings with the answer the sorting rules should give. A frozen snapshot, retrieved on the date in each file, from the state's [Certificate of Need dataset](https://health.data.ny.gov/resource/h343-jwie.json).

| File | Filings | Origin | State | What it checks |
| --- | --- | --- | --- | --- |
| `a.json` | 52 | spec | from spec | Must be included, with this type among its types |
| `b.json` | 23 | spec | from spec | Must be excluded |
| `c.json` | 54 | AI-labeled | final | Filings the draft rules skipped |
| `holdout.json` ([notes](holdout.md)) | 100 + 30 | AI-labeled | final | Was the hidden test; now a regression set |

## Who made the labels

A and B come from the spec. The labels for C and the held-out set were made by AI, not by a person. The owner accepted that method instead of labeling by hand. Claude models followed [guide.md](guide.md), which is frozen because it is what the labelers used. [holdout.md](holdout.md#how-the-labels-were-made) describes the process and its limits.

## Shape

```json
{
  "set": "a",
  "origin": "spec",
  "state": "from spec",
  "match": "includes",
  "retrieved_on": "2026-12-22",
  "filings": [
    {
      "id": "262172",
      "received_on": "2026-01-01",
      "facility": "Example Hospital",
      "status": "Under Review",
      "cost": "100000",
      "description": "Exactly as the state wrote it",
      "label": ["ct-pet"]
    }
  ]
}
```

- `label` is a list of type ids: `ct-pet`, `mri`, `procedure-rooms` (includes operating rooms), `cancer-treatment`, `beds`. `[]` means not included. `null` means not labeled yet. `"unsure"` means the labeler could not decide.
- `match` says how to compare. `includes`: the rules must give at least these types. `exact`: exactly these.
- `origin` says where the labels came from.
- `state` is `from spec`, `awaiting labels` or `final`. A final set has no `null` and no `"unsure"`.
- `cost` is the state's text, or `null` where the state gave none.
- `edited: true` marks a description where a private person's name was replaced with `[name]`.
- `blank_description: true` marks a filing the state gave no description.

A label changes only with the owner's approval. A test that fails against these files is fixed in the rules, never by editing a label or lowering the pass mark.

[label_fixtures.rs](../../crates/core/tests/label_fixtures.rs) checks the files themselves.
