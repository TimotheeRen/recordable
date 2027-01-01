output "deployment_bucket" {
  value = aws_s3_bucket.deployment_bucket.bucket
  type  = string
}
