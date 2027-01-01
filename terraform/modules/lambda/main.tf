resource "aws_lambda_function" "function" {
  function_name     = var.function_name
  role              = aws_iam_role.execution_role.arn
  s3_bucket         = var.deployment_bucket
  s3_key            = var.register_users_key
  s3_object_version = var.register_users_version_id
  timeout           = 5

  runtime = "provided.al2023"
  handler = "bootstrap"

  depends_on = [var.deployment_bucket, aws_iam_role_policy_attachment.vpn_access, aws_iam_role_policy.secrets_manager_read]

  dynamic "vpc_config" {
    for_each = var.vpc_integration ? [1] : []
    content {
      subnet_ids         = [var.subnet_compute_id]
      security_group_ids = [var.security_group_lambda_id]
    }
  }

  environment {
    variables = {
      DB_HOST       = var.database_endpoint
      DB_PORT       = 5432
      DB_NAME       = var.database_name
      DB_SECRET_ARN = var.secret_arn
    }
  }
}

resource "aws_iam_role" "execution_role" {
  assume_role_policy = data.aws_iam_policy_document.assume_role.json
}

data "aws_iam_policy_document" "assume_role" {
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

resource "aws_lambda_permission" "cognito_invoke" {
  action        = "lambda:InvokeFunction"
  function_name = aws_lambda_function.function.function_name
  principal     = "cognito-idp.amazonaws.com"
  source_arn    = var.secret_pool_arn
}

resource "aws_iam_role_policy_attachment" "vpn_access" {
  role       = aws_iam_role.execution_role.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AWSLambdaVPCAccessExecutionRole"
}

resource "aws_iam_role_policy" "secrets_manager_read" {
  policy = data.aws_iam_policy_document.secret_manager_read.json
  role   = aws_iam_role.execution_role.name
}

data "aws_iam_policy_document" "secret_manager_read" {
  statement {
    effect = "Allow"
    actions = [
      "secretsmanager:GetSecretValue",
    ]
    resources = [
      var.secret_arn
    ]
  }
}
