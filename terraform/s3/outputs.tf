output "deployment_bucket" {
  value = aws_s3_bucket.deployment_bucket.bucket
  type  = string
}

output "register_users_version_id" {
  value = aws_s3_object.register_users.version_id
  type  = string
}

output "register_users_key" {
  value = aws_s3_object.register_users.key
  type  = string
}

