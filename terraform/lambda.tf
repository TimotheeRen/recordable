resource "aws_lambda_function" "register_user" {
  function_name     = "registerUser"
  role              = aws_iam_role.registerUser.arn
  s3_bucket         = aws_s3_bucket.deployment_bucket.bucket
  s3_key            = aws_s3_object.register_users.key
  s3_object_version = aws_s3_object.register_users.version_id

  runtime = "provided.al2023"
  handler = "bootstrap"

  depends_on = [aws_s3_bucket.deployment_bucket]

  vpc_config {
    subnet_ids         = [aws_subnet.compute.id]
    security_group_ids = [aws_security_group.lambda.id]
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
