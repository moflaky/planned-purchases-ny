# System design

Parts marked *planned* are not built yet.

## Requirements

- Show which New York hospitals and care facilities have filed plans to add or replace equipment, by equipment type, place and stage.
- Be honest about the data: the state's description, the whole-project cost and the refresh date.
- Refresh daily, run at no cost, need no login and collect no personal information.
- A bad refresh must never replace a good site.
- A new equipment type should be a new config file. A second state should be a new adapter.

## Data flow

```
state open data  ->  daily job on GitHub Actions  ->  projects.json  ->  Cloudflare  ->  browser
                     fetch, normalize, sort,
                     check, write (planned)
```

Visitors never start any work on a server. The browser downloads files and filters them itself.

The check step (*planned*) refuses to publish when the fetch is incomplete, open matches drop sharply, a labeled filing sorts wrongly or the file breaks the contract. The last good site stays up.

## The file

Described by [projects.schema.json](../../contract/projects.schema.json), [contract.rs](../../crates/core/src/contract.rs) and [contract.ts](../../web/src/contract.ts). There is a made-up [sample](../../fixtures/projects.sample.json).

| Field | Why it exists |
| --- | --- |
| `schema_version` | Lets a page notice a file it does not understand, for example one cached from before a change. |
| `generated_at` | When our job ran. Shows that the refresh is alive. |
| `source_updated_at` | When the state last changed its data. The job can run fine while the source is stale. |
| `equipment_types` | `id` and `label` for each filter, so the page has no hard-coded equipment list. |
| `projects` | The open filings that sorted into at least one type. |
| `closed_ids` | Every filing in the window that has closed, whatever its equipment. A saved project found here is closed. One found in neither list is "No longer listed". |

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

The schema requires text fields to hold at least one non-space character, and forbids a repeated id in `closed_ids` or in one project's `types`. It cannot say that each type id exists, that equipment type ids and project ids are unique, that no id is both open and closed, or that a label belongs to its stage. [`validate`](../../crates/core/src/contract.rs#L125) checks those, and repeats the schema's text and duplicate rules.

## Decisions

| Decision | Rejected | What it costs us |
| --- | --- | --- |
| One prepared file | A database and an API | Every visitor downloads everything, even to see one county. No server-side search, and the file grows with the data. |
| Daily batch | Querying the state on each visit | Data can be a day old. A failed run is noticed only if someone looks or is alerted. |
| Static hosting and browser caching | Server code | No accounts and no syncing; saved leads stay on one device. A cached file can be behind, so the page shows the refresh date. |
| Plain TypeScript | React or another framework | We write the DOM updates ourselves. This gets harder as the page gains state. |
| A config file per equipment type | Equipment words in Rust code | The config format is one more thing to design and test (*planned*). |
| Rules | A language model | Rules miss wording nobody anticipated and need upkeep. In return each result has a reason that can be traced, the same input gives the same output, and there is no per-call bill. |
| A contract tested from both sides | Trusting two hand-written type files | The shape is written three times. [Shared broken cases](../../fixtures/contract-cases.json) and a [TypeScript test](../../web/test/contract.test.ts) catch drift in names, nulls and stage values, but not every change of field type. |
| Stage wording lives in [`pp-source-ny`](../../crates/source-ny/src/status.rs#L10) | In `pp-core` | A second state writes its own table. The shared part is only the [result](../../crates/core/src/filing.rs#L9). |

## What would change at 50 states or 1M users

These are different pressures.

**50 states** is mostly a data problem. Each source has its own fields, wording and failures, so each needs an adapter, fixtures and labels. One state failing must not block the others, so each would be fetched and published separately. One file would be too much to download, so split it by state and load only what is shown. Ids would need a state prefix. Past a point, searching across states would justify a database and an API.

**1M users** changes much less, because a visit runs no code of ours. What to check: the host's current limits for static files, compression and cache headers, and the size of the download on a phone. Error reporting would start to matter, since a broken page would affect many people before anyone said so. Accounts or syncing, if added, would be the first real server and the first personal data.
