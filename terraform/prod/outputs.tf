output "identity_pool_id" {
  value = module.cognito.identity_pool_id
}

output "user_pool_provider" {
  value = module.cognito.user_pool_endpoint
}

output "user_pool_client_id" {
  value = module.cognito.user_pool_client_id
}

output "transcribe_role_arn" {
  value = module.transcribe.transcribe_role_arn
}

output "client_certificate" {
  value     = module.acm.client_certificate
  sensitive = true
}

output "client_private_key" {
  value     = module.acm.client_private_key
  sensitive = true
}

output "database_secret_arn" {
  value = module.aurora.secret_arn
}

output "database_url" {
  value     = module.aurora.database_url
  sensitive = true
}

output "database_secret_version_id" {
  value = module.aurora.database_secret_version_id
}

output "aws_apigateway_stage" {
  value = module.api_gateway.aws_apigatewayv2_stage
}
