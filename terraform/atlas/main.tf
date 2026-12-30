data "atlas_schema" "users" {
  src = file("${path.module}/schemas/users.hcl")
}

resource "atlas_schema" "users" {
  hcl = data.atlas_schema.users.hcl

  url = local.db_url
}
