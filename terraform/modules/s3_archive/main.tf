resource "aws_s3_object" "archive" {
  bucket = var.bucket

  key = "bootstraps/${var.service_path}.zip"

  source = "${path.module}/../../../${var.service_path}/target/lambda/${var.service_path}/bootstrap.zip"
}
