resource "aws_s3_bucket" "recordable_terraform_state" {
  bucket = "recordable-terraform-state"
}

resource "aws_s3_bucket_versioning" "state_bucket" {
  bucket = aws_s3_bucket.recordable_terraform_state.bucket
  versioning_configuration {
    status = "Enabled"
  }
}
