output "version_id" {
  value = aws_s3_object.archive.version_id
  type  = string
}

output "archive_key" {
  value = aws_s3_object.archive.key
  type  = string
}
