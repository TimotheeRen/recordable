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

output "deployment_bucket_name" {
  value = module.s3.deployment_bucket
}
