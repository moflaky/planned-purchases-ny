output "worker_name" {
  description = "Name of the Worker."
  value       = cloudflare_worker.site.name
}

output "site_url" {
  description = "Public workers.dev address. It serves nothing until Wrangler deploys."
  value       = cloudflare_worker.site.subdomain.url
}
