# Rust, as used here

Only the fundamentals this code leans on. Line links point at real code.

## Crates and workspaces

**What it is.** A crate is one unit the compiler builds: a library or a program. A workspace is a set of crates that share one lockfile and one `target/` folder.

**Here.** [Cargo.toml](../../Cargo.toml#L1) lists three crates: `pp-core` (types and rules), `pp-source-ny` (New York) and `pp-pipeline` (the command). Dependency versions are written once under `[workspace.dependencies]`. The folder is `crates/core`, but the crate is `pp-core` because `core` is already a built-in Rust library.

**Trade-off.** The compiler enforces the boundary: `pp-core` cannot call into the New York code, and it has no networking dependency. The price is more manifest files than one crate would need.

**Short answer.** "I split the project into crates so the dependency direction is enforced by the build. The core has no I/O dependencies, so I test it with plain values, and a second state is a new crate."

## Structs and enums

**What it is.** A struct holds several values at once. An enum is exactly one of several variants, and a variant can carry data.

**Here.** [`Filing`](../../crates/core/src/filing.rs#L33) is a struct. [`Status`](../../crates/core/src/filing.rs#L9) is an enum: `Open` carries a label and `Unrecognized` carries the state's wording. [`StageLabel::stage`](../../crates/core/src/stage.rs#L31) uses `match`, which must cover every variant.

**Trade-off.** Adding a label will not compile until every `match` handles it, which is the point. It also means a small change can touch several places.

**Short answer.** "I use enums for closed sets like stages, so an invalid value cannot exist and the compiler lists every place to update. Unknown state wording gets its own variant instead of a silent default."

## `Option` and `Result`

**What it is.** `Option<T>` is a value or nothing. `Result<T, E>` is success or an error. Rust has no null, so the compiler makes you handle the empty case.

**Here.** [`cost_usd`](../../crates/core/src/contract.rs#L54) is `Option<NonZeroU64>`: no cost, or a cost above zero. A cost of 0 cannot be stored. [`validate`](../../crates/core/src/contract.rs#L125) returns `Result<(), Vec<Violation>>`, so one run reports every broken rule.

One catch: serde lets an `Option` field be missing from the JSON. The contract requires the key, so [`present`](../../crates/core/src/contract.rs#L60) turns that off.

**Trade-off.** Handling every empty case takes more typing than ignoring it, and the mistake would otherwise show up in production.

**Short answer.** "Optional data is `Option` and fallible work returns `Result`, so the signature tells you what can go wrong. I used `NonZeroU64` for cost so that 'zero means unknown' is handled once, at the edge."

## Ownership and borrowing

**What it is.** Every value has one owner and is freed when the owner goes away. `&T` borrows a value to read it without taking it over.

**Here.** [`validate`](../../crates/core/src/contract.rs#L125) takes `&self`, so the caller keeps the file and can write it afterwards. Its [sets of ids](../../crates/core/src/contract.rs#L133) are `HashSet<&str>`: they point into the file and copy nothing. A `Violation` outlives the loop, so it [clones](../../crates/core/src/contract.rs#L166) the id. [`map_status`](../../crates/source-ny/src/status.rs#L10) borrows the text and copies it only for wording it does not know.

**Trade-off.** Borrowing avoids copies but ties lifetimes together. Cloning an id for an error message costs almost nothing and keeps the types simple.

**Short answer.** "I borrow to read and clone when a value needs to live on its own. I don't avoid every clone; in an error path, simple types matter more."

## Traits

**What it is.** A trait is a set of methods a type promises to provide.

**Here.** [`Source`](../../crates/core/src/source.rs#L47) is what a state has to offer: give me every filing since a date. It has an [associated type](../../crates/core/src/source.rs#L49) for the error, so each source chooses its own. [`NewYork`](../../crates/source-ny/src/source.rs#L237) implements it.

**Trade-off.** With one state, the trait is a guess about what a second one needs. It is kept to one method so that a wrong guess is cheap to change.

**Short answer.** "The trait is the seam between state-specific code and everything else. I kept it to one method because I only have one real implementation to learn from."

## Serde

**What it is.** A library that generates the code to turn Rust types into JSON and back.

**Here.** `#[derive(Serialize, Deserialize)]` on [`ProjectsFile`](../../crates/core/src/contract.rs#L19), with `deny_unknown_fields` so a misspelled or extra field is an error. `rename` attributes map [`StageLabel`](../../crates/core/src/stage.rs#L18) to the wording on the page. [`Date`](../../crates/core/src/time_text.rs#L14) is converted through `TryFrom`, so reading a file also checks its dates.

**Trade-off.** Very little code, but the behavior lives in attributes and has surprises, such as the `Option` default above.

**Short answer.** "Serde derives the JSON code from the types, and I make it strict: unknown fields fail and dates are validated while parsing. A test runs broken files through it to prove that."

## `?` and the error enum

**What it is.** `?` after a `Result` means: give me the value, or return the error from this function now. It is like a C++ exception that shows at every place it can leave.

**Here.** [`Error`](../../crates/source-ny/src/source.rs#L42) lists every way a fetch fails. The [`From`](../../crates/source-ny/src/source.rs#L97) impls let `?` convert an HTTP or JSON error into it. Because it is an enum, [`may_be_mid_update`](../../crates/source-ny/src/source.rs#L62) can pick the failures worth one more full read. A bad date is not an `Error`: it leaves out one filing, so it is data in the [`Batch`](../../crates/core/src/source.rs#L11).

**Short answer.** "One error enum per layer (transport and fetch), `From` for the causes, and `?` to pass them up. A bad record is reported in the result; a bad fetch is an error."

## Iterators

**What it is.** A chain such as `filter`, `map`, `collect` over a sequence. Nothing runs until something consumes it, and it compiles to about the same code as a loop.

**Here.** [`letters`](../../crates/source-ny/src/county.rs#L75) keeps the letters and digits and lowercases them. [`find_county`](../../crates/source-ny/src/county.rs#L70) uses `find`, which stops at the first match. Where the body pushes to two lists, [a plain `for`](../../crates/source-ny/src/source.rs#L226) reads better.

**Short answer.** "I use iterator chains to transform and search, and a loop when there are side effects."

## A seam for HTTP

**What it is.** [`Http`](../../crates/source-ny/src/http.rs#L12) is a one-method trait. `NewYork<H = UreqHttp>` is generic over it, like a C++ template with a default argument, except the trait states what `H` must do.

**Here.** Tests plug in a [scripted client](../../crates/source-ny/src/source.rs#L265), so paging, retries and a wrong count run offline. Retrying sits above the seam, so the tests cover it too.

**Trade-off.** A generic costs nothing at run time, but `<H: Http>` spreads through the type. `Box<dyn Http>` would read simpler for a virtual call that no one would notice next to a network request.

**Short answer.** "The network is behind a trait, so the failure cases are ordinary unit tests."

## One trade-off: repairing text

Descriptions arrive with `andRadiology` glued together. Splitting before every capital would also break `HealthAlliance` and `McKinley`, so [`unglue`](../../crates/source-ny/src/text.rs#L102) only splits around a short list of words seen in real filings. New damage gets through until someone adds it; a name is never broken by a guess, and the original text is kept.

**Short answer.** "I chose missed repairs over wrong ones, and kept the raw text so either can be checked."

## Is Rust more than this job needs?

Yes, somewhat. The job reads a little over a thousand filings once a day and writes one file. A script in Python or TypeScript would be fast enough and shorter, and TypeScript would let the page and the job share one set of types. Rust is a deliberate choice for this project. What it gives back is strict types at the point where messy public data comes in, and a single program with nothing to install at run time. What it costs is compile time, a steeper start, and a contract that has to be written twice and tested from both sides.
