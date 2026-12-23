# The daily refresh

## One run, start to finish

1. At 15:17 UTC GitHub starts [refresh.yml](../../.github/workflows/refresh.yml#L14).
2. The job [reads the live `projects.json`](../../crates/pipeline/src/job.rs#L102): that is the last good run.
3. It [re-sorts every labeled filing](../../crates/pipeline/src/job.rs#L152) in fixtures A, B and C.
4. It [fetches the state's filings](../../crates/pipeline/src/job.rs#L115), sorts them, [compares the count](../../crates/pipeline/src/job.rs#L134) with last time, [checks the contract](../../crates/pipeline/src/job.rs#L139) and writes the file.
5. The workflow builds the page, puts the file beside it and runs the page's own check on it.
6. A second job [deploys](../../.github/workflows/refresh.yml#L122) those files, then [downloads the live file](../../.github/workflows/refresh.yml#L131) and compares it byte for byte. It also looks for the security headers.

A report of counts and doubtful filings lands in the run's summary. The filings are untrusted text, so it shows them only [in code blocks](../../crates/pipeline/src/report.rs#L131).

## Why the last good site stays up

Publishing is the last step, and it replaces the whole site at once. Every check comes before it, and a failed step stops the ones after. So nothing needs undoing: a bad day means the live site is not touched. [Every refusal](../../crates/pipeline/src/job.rs#L38) also removes the output file, so there is nothing to deploy by accident.

One way around this was closed later: "Re-run failed jobs" on an old run would publish that day's files again. A deploy now refuses to replace a live file newer than its own.

The cost: a failed refresh leaves old data up. After three days [the page says so](../../web/src/logic/format.ts#L47). The one thing after publishing, the byte-for-byte check, can only raise the alarm, not undo.

## Why compare with the live file, not a database

The only question is "how many projects did we publish last time?", and the site already holds the answer. A database or a committed file would be a second copy that can drift from what visitors see, after a failed deploy for example.

The risk is skipping the check when the file cannot be read. So [only a definite 404](../../crates/pipeline/src/last_good.rs#L28) means "no file", and even that needs `first_run`, set by hand. A timeout, a server error or a damaged file refuses. A real drop of more than 20% needs `allow_drop`, also by hand. The comparison is with the last run only, so a slow shrink over many days passes.

If `schema_version` is ever raised, go forward, not back. Older code refuses to read a newer live file, and neither switch overrides that.

## How the token is kept away

The job that reads state data, compiles code and runs npm builds [has no secrets](../../.github/workflows/refresh.yml#L36). It hands finished files to a [second job](../../.github/workflows/refresh.yml#L91), which alone may use the `production` environment (`main` only). There, packages are installed [without their install scripts](../../.github/workflows/refresh.yml#L120), and the token is given to [one step](../../.github/workflows/refresh.yml#L122). What remains trusted: Wrangler itself and the pinned actions in that job.

## Not being switched off

GitHub disables schedules in a public repository after 60 days without activity. A [small job](../../.github/workflows/refresh.yml#L149) re-enables the workflow on every run. GitHub does not document that this restarts the count, so treat it as likely, not proven: look at the Actions tab about 60 days after the last commit. If it fails, the page's old-data warning is the alarm.

## Two Rust ideas

- **Three answers, not two.** [Reading the last file](../../crates/pipeline/src/last_good.rs#L25) returns `Result<Option<usize>, String>`: a count, definitely none, or don't know. The compiler makes the caller handle all three, so "don't know" cannot pass as "none".
- **Swapping the network for a trait.** The source reads through the `Http` trait, so [`Replay`](../../crates/pipeline/src/replay.rs) feeds made-up rows through the real fetching code. Tests and pull requests never call the state.

## For an interview

"A scheduled GitHub Action rebuilds a static site once a day. It treats the site it already serves as the last known good state, refuses to publish anything incomplete or suspiciously smaller, and only then deploys, in a separate job that alone holds the token. There is no server and no database, and the failure mode is stale data with a visible warning, not wrong data."
