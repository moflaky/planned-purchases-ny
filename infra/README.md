# Hosting

Cloudflare Workers static assets: no Worker script and no server code.

| Tool | Owns | Files |
|---|---|---|
| Terraform | The Worker `planned-purchases-ny` and its settings | `terraform/` |
| Wrangler | The files the Worker serves (versions and deployments) | `wrangler.jsonc`, `placeholder/` |

The notes on why are in [../docs/learn/terraform.md](../docs/learn/terraform.md).

## Create the Worker (once)

Needs Terraform 1.17 and two environment variables:

- `TF_VAR_cloudflare_api_token`: an account API token limited to Workers
- `TF_VAR_cloudflare_account_id`: the account id that `wrangler whoami` shows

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

Needs Node 22.19 or newer. From `infra/`:

```powershell
npm ci
npm run deploy
```

Wrangler uses your `wrangler login`, or `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` if they are set.

## One rule

`workers_dev`, `preview_urls`, `logpush` and `observability` in `wrangler.jsonc`
repeat settings in `terraform/main.tf`. Change both together, or each tool will
undo the other.
