# Planned Purchases NY

**Live site: <https://planned-purchases-ny.salamackm.workers.dev>**

Hospitals in New York must file with the state before many large projects. The filings are public, but purchases are mixed in with changes of ownership and other paperwork. This site picks out the ones likely to lead to buying equipment, for medical equipment sales reps, who mostly look on a phone.

A rep can filter by equipment, stage and county, read the state's own description, and save leads on the device. There is no login and nothing to pay.

On 2026-12-22 the state had 1,070 filings received since January 2025. Of those, 532 were open and 115 were listed.

This project is independent and not affiliated with New York State.

## How it works

```mermaid
flowchart LR
  state[(State open data)] --> job
  subgraph actions [GitHub Actions, once a day]
    job[Rust job<br>fetch, sort, check] --> build[Build page<br>add projects.json]
    build --> deploy[Deploy<br>only step with the token]
  end
  rules[Word rules<br>config/] --> job
  live -. last good file .-> job
  deploy --> live[Cloudflare<br>static files]
  live --> browser[Browser<br>filters, map, saved leads]
```

1. The job reads every filing in the window and compares the number with the state's own count.
2. It repairs the text, then sorts each filing with word rules: **listed**, **not relevant**, or **for a person to review**.
3. It checks the result and writes one file, `projects.json`. Its shape is a [contract](contract/README.md) that the Rust code and the page both test.
4. The page is built, the file is put beside it, and both are published together.
5. The browser downloads the file (about 10 KB compressed) and does the filtering itself. No visit runs any code of ours on a server.

## Main decisions

| Decision | What was given up |
| --- | --- |
| **One prepared file**, no server or database | Data can be a day old. Leads stay on one device. Everyone downloads the whole list. |
| **Word rules in config files**, not an AI model | Wording nobody expected is missed until someone adds it. In return, every answer names its rule, repeats exactly and costs nothing. |
| **A new equipment type is a new file**, not new code | The rule format had to be designed, checked and explained. |
| **Rust for the job** | More than the job needs: a script would be shorter. Chosen to learn it. It pays back in strict types where messy data comes in. |
| **TypeScript without a framework** | We update the page and look after keyboard focus by hand. |
| **The live file is the memory of the last run** | If it cannot be read, the job refuses to publish. |
| **Terraform for the Worker, Wrangler for its files** | Two tools and four settings written twice. One tool would do; Terraform is here to learn it. |

## How the sorting was tested

The rules were scored on 100 filings from 2023 and 2024 that their author had not seen. Their fingerprint was published before the rules were written, and the filings afterwards.

| Set | Precision (of what was listed, how much belongs) | Recall (of what belongs, how much was listed) |
| --- | --- | --- |
| 100 held-out filings, pass mark 90% | 93.7% (59 of 63) | 96.7% (59 of 61) |

**The answers were made by AI, not by a person.** Two Claude models labeled the filings from a written guide, and a third argued both sides of the hard ones. A pass means the rules agree with that guide as Claude reads it, not that a sales rep would agree. With 100 filings the true figures could be several points lower. The set is public now, so a later score on it proves less. Details: [testing the rules](docs/learn/testing-the-rules.md) and [the labels](fixtures/labels/README.md).

## How it fails

Publishing is the last step, so a failed check leaves yesterday's site up. The job refuses when:

- the fetch is incomplete, or the state's data changed while it was being read;
- the number of listed projects falls by more than 20%;
- any of 129 labeled filings is sorted wrongly;
- the file breaks the contract; or
- the live file cannot be read, so there is nothing to compare with.

After more than three days without a refresh, the page itself warns that the list may be out of date. More: [the daily refresh](docs/learn/daily-refresh.md).

## Security and privacy

- Text from the state is never treated as HTML, and a [strict content policy](web/public/_headers) backs that up.
- The Cloudflare token reaches one step of one job, which handles only finished files.
- The site sets no cookies and has no analytics. Leads stay in the browser. Cloudflare serves the page, so it sees requests, and some browsers may report failed connections to it.

## Cost

$0 a month. Cloudflare does not charge for static files or limit how often they are requested, and GitHub's standard runners are free for public repositories (both checked on 2026-12-22). The limits are in [infra/README.md](infra/README.md#cost-and-limits).

## Run it

Needs the Rust version in `rust-toolchain.toml` (installed by `rustup`) and Node 22.19 or later.

```sh
# The page, with made-up projects
cd web && npm ci && npm run dev
```

```sh
# The job, on made-up filings and without the network
cargo run -p pp-pipeline -- --replay fixtures/replay/filings.json \
  --last-good target/projects.json --out target/projects.json --first-run
```

```sh
# The checks
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd web && npm run typecheck && npm run lint && npm test && npm run test:e2e
```

## Where things are

| Folder | Holds |
| --- | --- |
| `crates/core` | Types, stages, the sorting engine and the contract. No network or files. |
| `crates/source-ny` | Reading New York's filings. A second state would be a crate like this. |
| `crates/pipeline` | The daily job. |
| `config` | The sorting rules, one file per equipment type. |
| `fixtures` | Labeled filings, and made-up data for tests. |
| `web` | The page. |
| `infra` | Hosting: Terraform and Wrangler. |
| `docs/learn` | Notes on the choices, starting with [system design](docs/learn/system-design.md). |

## Not covered

- Other states, accounts, and leads shared between devices.
- Who to call: filings name the facility, not the buyer.
- What the equipment costs: the state gives the cost of the whole project.
- Projects at several sites: the state lists one site per filing.
- A test with a real screen reader on a real phone.

## Licence

The code is under the [MIT licence](LICENSE). The font has [its own](web/public/licences/overpass-OFL.txt), and the filings belong to New York State, whose [terms](https://data.ny.gov/download/77gx-ii52/application/pdf) allow reuse.
