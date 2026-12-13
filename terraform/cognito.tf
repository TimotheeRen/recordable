resource "aws_cognito_user_pool" "user_pool" {
  name = "user_pool"
}

resource "aws_cognito_user_pool_client" "client" {
  name = "client"
  user_pool_id = aws_cognito_user_pool.user_pool.id
}
