# Hosting

Cloudflare Workers static assets: no Worker script and no server code.

| Tool | Owns | Files |
|---|---|---|
| Terraform | The Worker `planned-purchases-ny` and its settings | `terraform/` |
| Wrangler | The files the Worker serves (versions and deployments) | `wrangler.jsonc` |

The notes on why are in [../docs/learn/terraform.md](../docs/learn/terraform.md).

## Create the Worker (once)

Needs Terraform 1.17 and two environment variables:

- `TF_VAR_cloudflare_api_token`: an account API token with only the Workers
  product, role Admin (creating a Worker needs it)
- `TF_VAR_cloudflare_account_id`: the account id that `wrangler whoami` shows

A terminal that was already open when you saved them will not see them. Load one
with:

```powershell
$env:TF_VAR_cloudflare_api_token = [Environment]::GetEnvironmentVariable('TF_VAR_cloudflare_api_token', 'User')
```

The state file lives in `.local/` in the main checkout (git-ignored), so removing
a Git worktree does not delete it. In PowerShell, from `infra/terraform`:

```powershell
$state = Join-Path (git rev-parse --path-format=absolute --git-common-dir) '..\.local\terraform\terraform.tfstate'
terraform init -backend-config="path=$state"
terraform plan
terraform apply
```

Read the plan before you type `yes`. It should only ever mention
`cloudflare_worker.site`.

## Deploy the files

The daily refresh does this: [../.github/workflows/refresh.yml](../.github/workflows/refresh.yml).
Start one by hand instead of deploying from a computer:

```powershell
gh workflow run refresh.yml --ref main
```

It needs, once:

- the repository variable `SITE_URL`, the site's `https://` address
- in the GitHub environment `production`, the secrets `CLOUDFLARE_API_TOKEN` and
  `CLOUDFLARE_ACCOUNT_ID`

The first publish adds `-f first_run=true`, because the site has no
`projects.json` to compare with yet. If the number of listed projects really has
fallen by more than 20%, add `-f allow_drop=true` once.

Wrangler uploads whatever is in `web/dist`, so a deploy by hand must put
`projects.json` there first, or the site loses its data.

## Caching

Measured on the `workers.dev` address:

| File | `ETag` | Unchanged file on a return visit |
|---|---|---|
| `.json`, `.css` | yes (weak `W/` when compressed) | `304`, no body |
| `.html` | no | `200`, downloaded again |

All send `Cache-Control: public, max-age=0, must-revalidate`, Cloudflare's
default. Adding `no-transform` restores the HTML `ETag`, but we have not: the
page is about 2 KB compressed.

## Security headers

[`web/public/_headers`](../web/public/_headers) is copied into the build, and
Cloudflare adds its lines to every reply. The browser tests run under the same
file. To see Cloudflare's own code apply it, without an account:

```sh
cd web && npm ci && npm run build
cd ../infra && npm ci && npx wrangler dev --local
```

## A narrower token

The token in use can change every Worker in the account. Deploying a Worker can
also attach the account's databases to it, so a stolen token reaches further than
this site. Cloudflare can limit a token to one Worker, and `wrangler deploy` to a
Worker that already exists needs only the role **Editor** on it
([Cloudflare's table](https://developers.cloudflare.com/workers/authorization/workers/#wrangler)).

1. In the Cloudflare dashboard, open **Manage account**, **Settings**, **Access
   management**, **Account API tokens**, and select **Create token**
   ([Cloudflare's steps](https://developers.cloudflare.com/fundamentals/api/get-started/account-owned-tokens/)).
2. Start from scratch. For the scope choose **Specified Workers** and only
   `planned-purchases-ny`; for **Individual Workers** choose **Editor**. Add
   nothing else.
3. In GitHub, open **Settings**, **Environments**, **production**, and replace
   the value of `CLOUDFLARE_API_TOKEN`. The account id stays the same.
4. Start one refresh by hand and check that it passes.
5. Then take the old token out of use. Terraform still needs one with **Admin**
   on all Workers if it must create or delete the Worker; keep that off GitHub.

## Cost and limits

Checked on 2026-12-22 in each service's own documentation.

| What | Limit | Our use |
|---|---|---|
| [Static file requests](https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/) | Free and unlimited; storage is free | Every request |
| [Files per version](https://developers.cloudflare.com/workers/platform/limits/) | 20,000, up to 25 MiB each | 8 files, each under 0.1 MB |
| [Workers per account](https://developers.cloudflare.com/workers/platform/limits/) | 100 on the free plan | 1 |
| [GitHub runner minutes](https://docs.github.com/en/billing/concepts/product-billing/github-actions) | Standard runners are free for public repositories | One run a day |
| GitHub artifacts | 500 MB on the free plan, shared by the account | About 0.1 MB a day, kept 7 days |
| GitHub caches | 10 GB a repository, then old ones are deleted | About 2 GB |
| [The state's API](https://dev.socrata.com/docs/app-tokens.html) | Free; without a key, busy addresses may be slowed | 6 requests a day |

A very popular day changes nothing. There is no script to run, so no request
counts against the account's 100,000 a day, and other Workers in the account keep
that whole allowance.

What would change this: adding a `main` script or `run_worker_first`, turning on
Workers Caching, making the repository private, using larger runners, or raising
GitHub's cache limit.

## One rule

`workers_dev`, `preview_urls`, `logpush` and `observability` in `wrangler.jsonc`
repeat settings in `terraform/main.tf`. Change both together, or each tool will
undo the other.
