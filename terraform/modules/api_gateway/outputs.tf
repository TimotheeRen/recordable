output "aws_apigatewayv2_stage" {
  value = aws_apigatewayv2_stage.default.invoke_url
  type  = string
}
