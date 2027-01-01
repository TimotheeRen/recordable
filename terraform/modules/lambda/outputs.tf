output "lambda_function_arn" {
  value = aws_lambda_function.function.arn
  type  = string
}

output "lambda_function_invoke_arn" {
  value = aws_lambda_function.function.invoke_arn
  type  = string
}

output "lambda_function_name" {
  value = aws_lambda_function.function.function_name
  type  = string
}
