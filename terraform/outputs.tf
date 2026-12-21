output "identity_pool_id" {
  value = aws_cognito_identity_pool.identity_pool.id
}

output "user_pool_provider" {
  value = aws_cognito_user_pool.user_pool.endpoint
}

output "user_pool_client_id" {
  value = aws_cognito_user_pool_client.client.id
}

output "transcribe_role_arn" {
  value = aws_iam_role.transcribe_role.arn
}

output "deployment_bucket_name" {
  value = aws_s3_bucket.deployment_bucket.bucket
}
