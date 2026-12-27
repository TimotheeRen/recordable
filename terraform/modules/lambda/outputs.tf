output "lambda_function_arn" {
  value = aws_lambda_function.register_user.arn
  type  = string
}
