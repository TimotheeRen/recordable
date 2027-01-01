resource "aws_s3_bucket" "deployment_bucket" {
  bucket = "deployment-bucket-recordable"
}

resource "aws_s3_bucket_versioning" "versioning" {
  bucket = aws_s3_bucket.deployment_bucket.bucket
  versioning_configuration {
    status = "Enabled"
  }
}
