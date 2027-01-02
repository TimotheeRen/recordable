resource "aws_apigatewayv2_api" "gateway" {
  name          = "api_gateway"
  protocol_type = "HTTP"
}

resource "aws_apigatewayv2_integration" "delete_users" {
  api_id = aws_apigatewayv2_api.gateway.id

  integration_type       = "AWS_PROXY"
  integration_uri        = var.delete_users.lambda_function_invoke_arn
  integration_method     = "POST"
  payload_format_version = "2.0"
}

resource "aws_apigatewayv2_route" "delete_user" {
  api_id = aws_apigatewayv2_api.gateway.id

  route_key          = "DELETE /user"
  target             = "integrations/${aws_apigatewayv2_integration.delete_users.id}"
  authorization_type = "JWT"
  authorizer_id      = aws_apigatewayv2_authorizer.cognito.id
}

resource "aws_apigatewayv2_stage" "default" {
  api_id = aws_apigatewayv2_api.gateway.id

  name        = "$default"
  auto_deploy = true
}

resource "aws_lambda_permission" "delete_users" {
  statement_id  = "AllowAPIGatewayDeleteUsers"
  action        = "lambda:InvokeFunction"
  function_name = var.delete_users.lambda_function_name
  principal     = "apigateway.amazonaws.com"

  source_arn = "${aws_apigatewayv2_api.gateway.execution_arn}/*/DELETE/user"
}

resource "aws_apigatewayv2_authorizer" "cognito" {
  name             = "cognito_jwt"
  api_id           = aws_apigatewayv2_api.gateway.id
  authorizer_type  = "JWT"
  identity_sources = ["$request.header.Authorization"]

  jwt_configuration {
    audience = [var.cognito_client_id]
    issuer   = "https://${var.cognito_issuer}"
  }
}
