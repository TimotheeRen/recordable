resource "aws_rds_cluster" "users" {
  database_name               = "recordable"
  engine                      = "aurora-postgresql"
  engine_mode                 = "provisioned"
  master_username             = "postgres"
  manage_master_user_password = true

  vpc_security_group_ids = [aws_security_group.db.id]

  db_subnet_group_name = aws_db_subnet_group.users.name

  skip_final_snapshot       = false
  final_snapshot_identifier = "recordable-final-20261223"

  serverlessv2_scaling_configuration {
    min_capacity = 0
    max_capacity = 2
  }
}

resource "aws_rds_cluster_instance" "users" {
  identifier         = "users"
  cluster_identifier = aws_rds_cluster.users.id
  instance_class     = "db.serverless"
  engine             = aws_rds_cluster.users.engine
  engine_version     = aws_rds_cluster.users.engine_version
}

resource "aws_db_subnet_group" "users" {
  subnet_ids = [aws_subnet.storage_A.id, aws_subnet.storage_B.id]
}
