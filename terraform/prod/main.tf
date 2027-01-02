module "aurora" {
  source = "../modules/aurora"

  subnets         = [module.vpc.subnet_storage_A_id, module.vpc.subnet_storage_B_id]
  security_groups = [module.vpc.security_group_db_id]
}

module "vpc" {
  source = "../modules/vpc"
}

module "register_users" {
  source = "../modules/lambda"

  deployment_bucket         = module.s3_bucket.deployment_bucket
  secret_pool_arn           = module.cognito.user_pool_arn
  register_users_version_id = module.register_users_archive.version_id
  register_users_key        = module.register_users_archive.archive_key
  subnet_compute_id         = module.vpc.subnet_compute_id
  secret_arn                = module.aurora.secret_arn
  security_group_lambda_id  = module.vpc.security_group_lambda_id
  database_endpoint         = module.aurora.database_endpoint
  database_name             = module.aurora.database_name
  vpc_integration           = true
  function_name             = "registerUsers"
}

module "delete_users" {
  source = "../modules/lambda"

  deployment_bucket         = module.s3_bucket.deployment_bucket
  secret_pool_arn           = module.cognito.user_pool_arn
  register_users_version_id = module.delete_users_archive.version_id
  register_users_key        = module.delete_users_archive.archive_key
  subnet_compute_id         = module.vpc.subnet_compute_id
  secret_arn                = module.aurora.secret_arn
  security_group_lambda_id  = module.vpc.security_group_lambda_id
  database_endpoint         = module.aurora.database_endpoint
  database_name             = module.aurora.database_name
  vpc_integration           = true
  function_name             = "deleteUsers"
}

module "s3_bucket" {
  source = "../modules/s3_bucket"
}

module "register_users_archive" {
  source = "../modules/s3_archive"

  service_path = "register-users"
  bucket       = module.s3_bucket.deployment_bucket
}

module "delete_users_archive" {
  source = "../modules/s3_archive"

  service_path = "delete-users"
  bucket       = module.s3_bucket.deployment_bucket
}

module "cognito" {
  source = "../modules/cognito"

  lambda_function_arn = module.register_users.lambda_function_arn
}

module "transcribe" {
  source = "../modules/transcribe"

  identity_pool_id = module.cognito.identity_pool_id
}

module "acm" {
  source = "../modules/acm"
}

module "codebuild" {
  source = "../modules/codebuild"

  vpc_id              = module.vpc.vpc_id
  subnets_ids         = [module.vpc.subnet_cd]
  security_groups_ids = [module.vpc.security_group_codebuild]
  ecr_repository_url  = module.ecr.repository_url
  ecr_repository_arn  = module.ecr.repository_arn
}

module "ecr" {
  source = "../modules/ecr"
}

module "api_gateway" {
  source = "../modules/api_gateway"

  delete_users = {
    lambda_function_invoke_arn = module.delete_users.lambda_function_invoke_arn
    lambda_function_name       = module.delete_users.lambda_function_name
  }

  cognito_client_id = module.cognito.user_pool_client_id
  cognito_issuer    = module.cognito.user_pool_endpoint
}
