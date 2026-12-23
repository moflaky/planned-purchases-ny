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

All send `Cache-Control: public, max-age=0, must-revalidate`. A `_headers` file
that adds `no-transform` restores the HTML `ETag`, but we have not added one.

## One rule

`workers_dev`, `preview_urls`, `logpush` and `observability` in `wrangler.jsonc`
repeat settings in `terraform/main.tf`. Change both together, or each tool will
undo the other.
