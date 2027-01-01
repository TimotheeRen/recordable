variable "deployment_bucket" {
  type = string
}

variable "register_users_key" {
  type = string
}

variable "register_users_version_id" {
  type = string
}

variable "security_group_lambda_id" {
  type = string
}

variable "subnet_compute_id" {
  type = string
}

variable "database_endpoint" {
  type = string
}

variable "database_name" {
  type = string
}

variable "secret_arn" {
  type = string
}

variable "secret_pool_arn" {
  type = string
}

variable "vpc_integration" {
  type    = bool
  default = false
}

variable "function_name" {
  type = string
}
