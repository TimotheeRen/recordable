terraform {
  backend "s3" {
    bucket       = "recordable-terraform-state"
    key          = "atlas/terraform.tfstate"
    region       = "eu-west-3"
    encrypt      = true
    use_lockfile = true

    skip_credentials_validation = true
    skip_requesting_account_id  = true
  }
}
