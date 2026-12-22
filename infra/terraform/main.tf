# Terraform owns the Worker itself and its settings. It does not own the files
# the Worker serves: Wrangler uploads those (see ../wrangler.jsonc).
resource "cloudflare_worker" "site" {
  account_id = var.cloudflare_account_id
  name       = "planned-purchases-ny" # must match "name" in ../wrangler.jsonc

  # These settings also appear in wrangler.jsonc. Keep the two files equal, or
  # each tool will undo the other on its next run.
  subdomain = {
    enabled          = true  # wrangler: workers_dev
    previews_enabled = false # wrangler: preview_urls
  }

  # Nothing about visitors is collected.
  logpush = false
  observability = {
    enabled = false
  }
}
