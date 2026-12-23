# Walking through this project in a system design interview

In the order an interviewer usually asks. Quoted lines are short answers to say aloud.

## 1. What must it do?

Show sales reps which New York hospitals plan to buy equipment, by type, place and stage. It must be free to run, need no login, refresh daily, and never replace a good list with a bad one. It need not be live, hold accounts, or cover other states.

"The state updates once a day, so anything fresher than daily is wasted work."

## 2. How big is it?

About 1,070 filings in the window, 532 open, 115 listed. The file is 51 KB, about 10 KB compressed. There is one write a day and any number of reads. **Tiny data, rare writes, all reads:** that decides the design.

## 3. The design

```
state data -> daily job (fetch, sort, check) -> one file -> Cloudflare -> browser filters it
```

"I do the work once, when the data changes, instead of on every visit." The job and the page share only the [contract](../../contract/README.md) for that file, so each can change and be tested alone.

## 4. What did you trade away?

| Choice | Instead of | Price |
| --- | --- | --- |
| One prepared file | A database and an API | Up to a day old; everyone downloads everything |
| Static hosting | A server | No accounts, no syncing |
| Word rules | An AI model per filing | Unexpected wording is missed |
| Refuse when unsure | Publish what we have | Sometimes old data, with a warning |

## 5. What if it fails?

- **The state is down, or sends half the rows.** The count does not match, so nothing is published and yesterday's site stays.
- **A rule change breaks sorting.** 129 labeled filings are sorted again before every publish.
- **The list suddenly shrinks.** A fall of more than 20% needs a person to say yes. A slow shrink over many days would get through.
- **The deploy stops halfway.** Files are uploaded first; the site switches to them as one version at the end.
- **Nobody notices.** GitHub marks the run as failed, and after more than three days the page says its list is old.

"It fails to old data with a warning, not to wrong data."

## 6. Follow-up questions

**Ten times the traffic?** Nothing changes. Visits are static file requests, which Cloudflare neither charges for nor caps.

**Ten times the data?** Still one file, around 100 KB compressed. Long before a few megabytes, split it by state or year and load only what is shown.

**A second state?** A new crate that implements [`Source`](../../crates/core/src/source.rs), its own table of statuses, and its own labeled filings, because each state words things differently. Each state gets its own file and checks, so one failing does not block another. The map assumes New York, so it changes too. The code is the easy part; the labels are the work.

**Logins and synced leads?** That is the first real server: an API, a database, sign-in, and personal data to protect and delete. I would keep the public list static and put the API beside it, so people can still read the list if it breaks. Passkeys with a random id would avoid storing emails.

**Why not a server now?** It would give every visitor the same answer all day. It adds cost, patching and something to wake up for, and gives the visitor nothing.

**Why not an AI model per filing?** Rules give the same answer every day, name the word that decided, need no secret and cost nothing. A model would read unusual wording better. A good middle step is to let one read only the filings the rules send to review.

**How do you know the rules work?** They were scored on 100 filings kept hidden while the rules were written: precision 93.7%, recall 96.7%. The weak point is that AI made the labels, so next I would have a person check a random sample.

**Why Rust?** Honestly, to learn it. A script would do. What it gives back: missing values and unknown statuses are types the compiler makes me handle, which suits messy public data. The price is slower builds and a contract written twice.

**Why both Terraform and Wrangler?** The Worker's settings almost never change; its files change daily. Terraform keeps the first reviewed and written down. Wrangler uploads the second without needing Terraform's state. For one Worker, Wrangler alone would be enough.

**How is the token protected?** The job that reads outside data and runs build tools has no secrets. A second job receives finished files and gives the token to one step. The next improvement is [a token that can change only this Worker](../../infra/README.md#a-narrower-token).

**What would you do next?** Ask a sales rep whether the filings arrive early enough to be useful. If they do not, no engineering will fix that.
