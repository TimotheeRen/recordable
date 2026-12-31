output "secret_arn" {
  value = aws_rds_cluster.users.master_user_secret[0].secret_arn
  type  = string
}

output "database_endpoint" {
  value = aws_rds_cluster.users.endpoint
  type  = string
}

output "database_name" {
  value = aws_rds_cluster.users.database_name
  type  = string
}

output "database_url" {
  value = "postgres://postgres:${urlencode(local.db_credentials.password)}@${aws_rds_cluster.users.endpoint}:5432/recordable?sslmode=require"
  type  = string
}

output "database_secret_version_id" {
  value = data.aws_secretsmanager_secret_version.users.version_id
}
