data "archive_file" "archive_file" {
  type        = "zip"
  source_file = "${path.module}/../../../${var.service_path}/target/lambda/${var.service_path}/bootstrap"
  output_path = "${path.module}/bootstraps/${var.service_path}.zip"
}

resource "aws_s3_object" "archive" {
  bucket = var.bucket
  key    = "bootstraps/${var.service_path}.zip"
  source = data.archive_file.archive_file.output_path
}
