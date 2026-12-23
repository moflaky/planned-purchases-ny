terraform {
  required_version = "~> 1.17.0"

  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "5.30.0"
    }
  }

  # State is a file on the owner's computer. The path is left out on purpose
  # (partial configuration) and passed to `terraform init` instead, so no
  # personal folder name ends up in this public repo. See ../README.md.
  backend "local" {}
}

provider "cloudflare" {
  api_token = var.cloudflare_api_token
}
