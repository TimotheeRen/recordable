variable "delete_users" {
  type = object({
    lambda_function_invoke_arn = string
    lambda_function_name       = string
  })
}
