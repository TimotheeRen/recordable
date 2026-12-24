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

