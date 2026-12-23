variable "cloudflare_account_id" {
  description = "Cloudflare account that owns the Worker. Set TF_VAR_cloudflare_account_id."
  type        = string

  validation {
    condition     = can(regex("^[0-9a-f]{32}$", var.cloudflare_account_id))
    error_message = "The account id is 32 lowercase hexadecimal characters."
  }
}

variable "cloudflare_api_token" {
  description = "API token used by the provider. Set TF_VAR_cloudflare_api_token."
  type        = string
  sensitive   = true
}
