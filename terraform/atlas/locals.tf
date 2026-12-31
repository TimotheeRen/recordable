data "terraform_remote_state" "prod" {
  backend = "s3"
  config = {
    bucket = "recordable-terraform-state"
    key    = "terraform.tfstate"
    region = "eu-west-3"

    skip_credentials_validation = true
    skip_requesting_account_id   = true
  }
}

locals {
  db_url        = data.terraform_remote_state.prod.outputs.database_url
  db_secret_arn = data.terraform_remote_state.prod.outputs.database_secret_arn
}
