resource "aws_cognito_user_pool" "user_pool" {
  name = "user_pool"

  auto_verified_attributes = ["email"]

  verification_message_template {
    default_email_option = "CONFIRM_WITH_LINK"

    email_subject_by_link = "Verify your email address for Recordable"

    email_message_by_link = <<-EOT
      Welcome to Recordable!

      Click the link below to verify your email address:

      {##Verify my email##}
    EOT
  }

  lambda_config {
    post_confirmation = aws_lambda_function.register_user.arn
  }
}

resource "aws_cognito_user_pool_domain" "domain" {
  domain       = "recordable-auth-unique"
  user_pool_id = aws_cognito_user_pool.user_pool.id
}

resource "aws_cognito_user_pool_client" "client" {
  name         = "client"
  user_pool_id = aws_cognito_user_pool.user_pool.id

  explicit_auth_flows = [
    "ALLOW_USER_PASSWORD_AUTH"
  ]
}

resource "aws_cognito_identity_pool" "identity_pool" {
  identity_pool_name               = "identity_pool"
  allow_unauthenticated_identities = false
  cognito_identity_providers {
    client_id     = aws_cognito_user_pool_client.client.id
    provider_name = aws_cognito_user_pool.user_pool.endpoint
  }
}
