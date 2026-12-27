data "archive_file" "register_users" {
  type        = "zip"
  source_file = "${path.module}/../../../register-users/target/lambda/register-users/bootstrap"
  output_path = "${path.module}/bootstraps/register-users.zip"
}

resource "aws_s3_object" "register_users" {
  bucket = aws_s3_bucket.deployment_bucket.bucket
  key    = "bootstraps/register-users.zip"
  source = data.archive_file.register_users.output_path
}

resource "aws_s3_bucket" "deployment_bucket" {
  bucket = "deployment-bucket-recordable"
}

resource "aws_s3_bucket_versioning" "deployment_bucket" {
  bucket = aws_s3_bucket.deployment_bucket.bucket
  versioning_configuration {
    status = "Enabled"
  }
}
