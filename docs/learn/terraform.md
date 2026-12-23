# Terraform, as used in this project

## Infrastructure as code

You describe the cloud resources you want in text files, and a tool makes the
account match them. Here that is `infra/terraform/`.
**Trade-off:** changes are reviewable and repeatable, but there is a tool and a
state file to look after, and clicking in the dashboard now causes surprises.

## Provider

A plugin that turns Terraform resources into one service's API calls.
`versions.tf` pins `cloudflare/cloudflare` 5.30.0.
**Trade-off:** you get the whole API as configuration, but you depend on the
provider keeping up with it, and major versions can rename things.

## Resource

One thing Terraform creates and then manages. We have exactly one:
`cloudflare_worker.site` in `main.tf`.
**Trade-off:** whatever is a resource, Terraform may change or delete to match
the code. Keeping the list short keeps the damage a mistake can do small.

## Variable

An input, so values are not written into the code. `variables.tf` takes the
account id and the API token, both from `TF_VAR_...` environment variables.
**Trade-off:** `sensitive = true` hides a value in Terraform's output. It does
not encrypt it, and a saved plan file still contains it.

## Output

A value Terraform prints after applying. `outputs.tf` gives the Worker's name
and `workers.dev` address.
**Trade-off:** handy for people and scripts, but one more thing to keep accurate.

## State

Terraform's record of what it created and the ids it got back. Without it,
Terraform cannot tell that the Worker in the account is the one in `main.tf`.
**Trade-off:** it makes plans fast and exact, but it can hold sensitive data, and
losing it means importing everything again.

**Why it is a local file here:** one person, one computer, one resource, and no
new service to sign up for. `versions.tf` declares `backend "local"`, and the
path is given at `terraform init` time so it can live outside any Git worktree.
It is never committed.

**When a team would move it:** as soon as a second person or a CI job runs
`apply`. They would use a remote backend (HCP Terraform, or an object store such
as R2 or S3) so everyone reads the same state, with **locking** so two applies
cannot write at once, plus backups and access control. A local file only locks
against other runs on the same computer.

## Plan and apply

`plan` shows what would change. `apply` does it. `plan -detailed-exitcode` exits
with 0 for no changes, 2 for changes and 1 for an error, so a script can check.
**Trade-off:** reading the plan is the safety net, and it only works if you
actually read it.

## Drift

The account no longer matches the code, because someone or something else
changed it. Here the likely source is Wrangler: `wrangler.jsonc` repeats
`workers_dev`, `preview_urls`, `logpush` and `observability`, so the two files
must agree.
**Trade-off:** `ignore_changes` would silence drift, but it also means Terraform
no longer protects that setting.

## Import

Adopting an existing resource into state instead of creating it. It is not used
here yet. It is the recovery step if the state file is lost:
`terraform import cloudflare_worker.site <account_id>/<worker_id>`.
**Trade-off:** it saves you from deleting and recreating, but you must write
configuration that matches what already exists, or the next plan will change it.

## Lock file

`.terraform.lock.hcl` records the exact provider version and its checksums, so
your computer and CI run the same code. It is committed, with checksums for
Windows and Linux, and CI refuses to change it (`-lockfile=readonly`). It is not
the same thing as state locking.
**Trade-off:** upgrades become a deliberate step (`terraform init -upgrade`).

## What happened when we ran it

- **Plan:** `1 to add, 0 to change, 0 to destroy`, the one resource being
  `cloudflare_worker.site`. The plan was saved to a file, read, applied and
  deleted.
- **Drift:** none. `terraform plan -detailed-exitcode` exited 0 after the first
  deploy, after a deploy with changed text, and after many more deploys. The two
  tools shared one Worker without undoing each other. This was tested with the
  shared settings written equal in both files.
- **State:** one resource, with the Worker's id, name, timestamps and settings,
  and the account id. The API token was not in it, because provider credentials
  are not saved to state. The account id is why the file stays out of Git.
- **Read-only lookups:** a `data` block reads something without managing it. We
  used one, in a throwaway folder, to check that the account's other Worker had
  the same settings before and after.

### Caching, in interview words

"Static files are served with `max-age=0, must-revalidate` and an `ETag`, so a
returning browser asks whether its copy is current and gets an empty `304` if it
is. I tested a data file of about 320 KB: it was compressed to about 1 KB (it was
repetitive test data) and still returned `304`. HTML was the exception: on our
`workers.dev` address it arrived with no `ETag`, so it is downloaded again each
visit. Adding `no-transform` to `Cache-Control` brought the `ETag` back, which
suggests something on the way out was entitled to rewrite the HTML."

We left HTML as it is: the page is tiny, and the data file, which is the big one,
already revalidates.

## Why Terraform and Wrangler are split

The Worker changes almost never. Its files change daily. Terraform is good at
the first: a reviewed, slow-moving definition. Wrangler is good at the second:
it hashes files, uploads only new ones and deploys. It also means the daily job
needs no Terraform state.
**Trade-off:** two tools touch one Worker, so shared settings are written twice.

## Was Terraform overkill for one Worker?

Mostly, yes. `wrangler deploy` can create this Worker by itself. Terraform adds
a state file and a second tool to do one thing. It is here to learn it on
something small and safe, and to keep the Worker's settings written down and
checkable. It would earn its place with more resources (DNS, storage, several
environments) or more people.

## Interview questions

**1. What is state, and what happens if you lose it?**
It maps the code to real resources. Lose it and Terraform thinks nothing exists,
so it tries to create things again. You recover with `terraform import` or a
backup.

**2. What is drift, and how do you find it?**
It is a difference between the account and the code. `terraform plan` shows it.
Then you either apply the code over the change or update the code to accept it.

**3. How do you keep secrets safe with Terraform?**
Pass them in as environment variables or from a secret store, mark them
`sensitive`, and never commit state or plan files. Give the token only the
permissions it needs.

**4. Why not manage the deployments with Terraform too?**
The files change daily, so every refresh would need an apply and shared state.
Wrangler uploads them more simply, and Terraform keeps to what rarely changes.

**5. How would you change this for a team?**
Move state to a remote backend with locking, run `plan` on pull requests and
`apply` after review from CI, and use a separate token for each job.
