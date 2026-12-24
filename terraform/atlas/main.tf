data "aws_secretsmanager_secret_version" "users" {
  secret_id = var.db_secret_arn
}

locals {
  db_credentials = jsondecode(
    data.aws_secretsmanager_secret_version.users.secret_string
  )
}

data "atlas_schema" "users" {
  src = file("${path.module}/schemas/users.hcl")
}

resource "atlas_schema" "users" {
  hcl = data.atlas_schema.users.hcl

  url = "postgres://${urlencode(local.db_credentials.username)}:${urlencode(local.db_credentials.password)}@${var.db_endpoint}:${var.db_port}/$recordable?sslmode=require"
}
