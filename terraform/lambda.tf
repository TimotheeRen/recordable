resource "aws_lambda_function" "register_user" {
  function_name     = "registerUser"
  role              = aws_iam_role.registerUser.arn
  s3_bucket         = aws_s3_bucket.deployment_bucket.bucket
  s3_key            = aws_s3_object.register_users.key
  s3_object_version = aws_s3_object.register_users.version_id

  runtime = "provided.al2023"
  handler = "bootstrap"

  depends_on = [aws_s3_bucket.deployment_bucket, aws_iam_role_policy_attachment.register_user_vpc, aws_iam_role_policy.register_users_secret_manager]

  vpc_config {
    subnet_ids         = [aws_subnet.compute.id]
    security_group_ids = [aws_security_group.lambda.id]
  }
  environment {
    variables = {
      DB_HOST       = aws_rds_cluster.users.endpoint
      DB_PORT       = 5432
      DB_NAME       = aws_rds_cluster.users.database_name
      DB_SECRET_ARN = aws_rds_cluster.users.master_user_secret[0].secret_arn
    }
  }
}

resource "aws_iam_role" "registerUser" {
  assume_role_policy = data.aws_iam_policy_document.registerUser_assume_role.json
}

data "aws_iam_policy_document" "registerUser_assume_role" {
  statement {
    effect = "Allow"
    actions = [
      "sts:AssumeRole",
    ]
    principals {
      identifiers = ["lambda.amazonaws.com"]
      type        = "Service"
    }
  }
}

resource "aws_lambda_permission" "register_users" {
  action        = "lambda:InvokeFunction"
  function_name = aws_lambda_function.register_user.function_name
  principal     = "cognito-idp.amazonaws.com"
  source_arn    = aws_cognito_user_pool.user_pool.arn
}

resource "aws_iam_role_policy_attachment" "register_user_vpc" {
  role       = aws_iam_role.registerUser.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AWSLambdaVPCAccessExecutionRole"
}

resource "aws_iam_role_policy" "register_users_secret_manager" {
  policy = data.aws_iam_policy_document.register_users_secret_manager.json
  role   = aws_iam_role.registerUser.name
}

data "aws_iam_policy_document" "register_users_secret_manager" {
  statement {
    effect = "Allow"
    actions = [
      "secretsmanager:GetSecretValue",
    ]
    resources = [
      aws_rds_cluster.users.master_user_secret[0].secret_arn
    ]
  }
}

