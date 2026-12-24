module "aurora" {
  source = "./aurora"

  subnets         = [module.vpc.subnet_storage_A_id, module.vpc.subnet_storage_B_id]
  security_groups = [module.vpc.security_group_db_id]
}

module "vpc" {
  source = "./vpc"
}

module "lambda" {
  source = "./lambda"

  deployment_bucket         = module.s3.deployment_bucket
  secret_pool_arn           = module.cognito.user_pool_arn
  register_users_version_id = module.s3.register_users_version_id
  register_users_key        = module.s3.register_users_key
  subnet_compute_id         = module.vpc.subnet_compute_id
  secret_arn                = module.aurora.secret_arn
  security_group_lambda_id  = module.vpc.security_group_lambda_id
  database_endpoint         = module.aurora.database_endpoint
  database_name             = module.aurora.database_name
}

module "s3" {
  source = "./s3"
}

module "cognito" {
  source = "./cognito"

  lambda_function_arn = module.lambda.lambda_function_arn
}

module "transcribe" {
  source = "./transcribe"

  identity_pool_id = module.cognito.identity_pool_id
}

module "atlas" {
  source = "./atlas"

  db_endpoint   = module.aurora.database_endpoint
  db_port       = 5432
  db_secret_arn = module.aurora.secret_arn

  providers = {
    atlas = atlas
    aws   = aws
  }
}
