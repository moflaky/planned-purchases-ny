# The data contract

`projects.json` is the only thing the daily job and the page share. Its shape is written three times: [projects.schema.json](projects.schema.json), [contract.rs](../crates/core/src/contract.rs) and [contract.ts](../web/src/contract.ts). [Shared broken cases](../fixtures/contract-cases.json) and a [TypeScript test](../web/test/contract.test.ts) catch drift in names, nulls and stage values, but not every change of field type. There is a made-up [sample](../fixtures/projects.sample.json).

| Field | Why it exists |
| --- | --- |
| `schema_version` | Lets a page notice a file it does not understand, for example one cached from before a change. |
| `generated_at` | When our job ran. Shows that the refresh is alive. |
| `source_updated_at` | When the state last changed its data. The job can run fine while the source is stale. |
| `equipment_types` | `id` and `label` for each filter, so the page has no hard-coded equipment list. |
| `projects` | The open filings that sorted into at least one type. |
| `closed_ids` | Closed filings in the window that the rules would list, because only those can have been saved. A saved project found here is closed. One found in neither list is "No longer listed". |

Each project:

| Field | Why it exists |
| --- | --- |
| `id` | The state's project number. Saved leads are keyed on it, and a reader can look it up. |
| `title` | A short line for the list. |
| `types` | One or more, because one filing can cover two kinds of equipment. |
| `facility` | Who filed. |
| `city` | Where, for the reader. Can be null. |
| `county` | Places the project on the county map. Null means it is listed but not mapped. |
| `stage` | A small fixed set to filter on. |
| `stage_label` | The finer wording to show. A conditional approval is still in the `review` stage. |
| `cost_usd` | For sorting and display. Null covers both a missing cost and zero, so the page has one case to handle. |
| `received_on` | The default sort, newest first. |
| `status_on` | How long the filing has been at this status. |
| `description` | The state's own words, cleaned for display, so the reader can judge the title and type. |

There is no `region` field: the county already says where a project is.

The schema requires text fields to hold at least one non-space character, and forbids a repeated id in `closed_ids` or in one project's `types`. It cannot say that each type id exists, that equipment type ids and project ids are unique, that no id is both open and closed, or that a label belongs to its stage. [`validate`](../crates/core/src/contract.rs#L125) checks those, and repeats the schema's text and duplicate rules.
