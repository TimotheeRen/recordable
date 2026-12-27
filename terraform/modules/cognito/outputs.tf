output "user_pool_arn" {
  value = aws_cognito_user_pool.user_pool.arn
  type  = string
}

output "user_pool_client_id" {
  value = aws_cognito_user_pool_client.client.id
  type  = string
}

output "user_pool_endpoint" {
  value = aws_cognito_user_pool.user_pool.endpoint
  type  = string
}

output "identity_pool_id" {
  value = aws_cognito_identity_pool.identity_pool.id
  type  = string
}
