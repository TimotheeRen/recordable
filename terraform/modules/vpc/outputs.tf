output "vpc_id" {
  value = aws_vpc.recordable.id
  type  = string
}

output "vpc_cidr" {
  value = aws_vpc.recordable.cidr_block
  type  = string
}

output "subnet_compute_id" {
  value = aws_subnet.compute.id
  type  = string
}

output "subnet_storage_A_id" {
  value = aws_subnet.storage_A.id
  type  = string
}

output "subnet_storage_B_id" {
  value = aws_subnet.storage_B.id
  type  = string
}

output "subnet_storage_nat_public" {
  value = aws_subnet.nat_public.id
  type  = string
}

output "security_group_lambda_id" {
  value = aws_security_group.lambda.id
  type  = string
}

output "security_group_db_id" {
  value = aws_security_group.db.id
  type  = string
}

output "security_group_codebuild" {
  value = aws_security_group.codebuild.id
  type  = string
}
