output "transcribe_role_arn" {
  value = aws_iam_role.transcribe_role.arn
  type  = string
}
