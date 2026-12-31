resource "atlas_schema" "users" {
  hcl = file("${path.module}/schemas/users.hcl")
  url = local.db_url
}
