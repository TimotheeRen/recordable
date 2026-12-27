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

output "ca_certificate" {
  value     = module.acm.ca_certificate
  sensitive = true
}

output "server_certificate" {
  value     = module.acm.server_certificate
  sensitive = true
}

output "server_private_key" {
  value     = module.acm.server_private_key
  sensitive = true
}

output "client_certificate" {
  value     = module.acm.client_certificate
  sensitive = true
}

output "client_private_key" {
  value     = module.acm.client_private_key
  sensitive = true
}
