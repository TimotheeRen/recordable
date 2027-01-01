output "lambda_function_arn" {
  value = aws_lambda_function.function.arn
  type  = string
}
