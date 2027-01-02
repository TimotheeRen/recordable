variable "delete_users" {
  type = object({
    lambda_function_invoke_arn = string
    lambda_function_name       = string
  })
}

variable "cognito_client_id" {
  type = string
}

variable "cognito_issuer" {
  type = string
}
