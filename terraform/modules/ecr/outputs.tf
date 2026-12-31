output "repository_url" {
  value = aws_ecr_repository.images.repository_url
  type  = string
}

output "repository_arn" {
  value = aws_ecr_repository.images.arn
  type  = string
}
