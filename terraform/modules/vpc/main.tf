resource "aws_vpc" "recordable" {
  cidr_block                       = "10.0.0.0/16"
  enable_dns_support               = true
  enable_dns_hostnames             = true
  assign_generated_ipv6_cidr_block = true
}

resource "aws_subnet" "compute" {
  vpc_id            = aws_vpc.recordable.id
  cidr_block        = "10.0.1.0/24"
  availability_zone = "eu-west-3a"
  ipv6_cidr_block = cidrsubnet(
    aws_vpc.recordable.ipv6_cidr_block,
    8,
    0
  )
  assign_ipv6_address_on_creation = true
}

resource "aws_subnet" "storage_A" {
  vpc_id            = aws_vpc.recordable.id
  cidr_block        = "10.0.2.0/24"
  availability_zone = "eu-west-3a"
}

resource "aws_subnet" "storage_B" {
  vpc_id            = aws_vpc.recordable.id
  cidr_block        = "10.0.3.0/24"
  availability_zone = "eu-west-3b"
}

resource "aws_subnet" "cd" {
  vpc_id            = aws_vpc.recordable.id
  cidr_block        = "10.0.4.0/24"
  availability_zone = "eu-west-3a"
}


resource "aws_network_acl" "compute" {
  vpc_id = aws_vpc.recordable.id

  subnet_ids = [
    aws_subnet.compute.id
  ]

  ingress {
    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = "10.0.2.0/23"
    from_port  = 1024
    to_port    = 65535
  }

  egress {
    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = "10.0.2.0/23"
    from_port  = 5432
    to_port    = 5432
  }

  ingress {
    protocol        = "tcp"
    rule_no         = 120
    action          = "allow"
    ipv6_cidr_block = "::/0"
    from_port       = 1024
    to_port         = 65535
  }

  egress {
    protocol        = "tcp"
    rule_no         = 120
    action          = "allow"
    ipv6_cidr_block = "::/0"
    from_port       = 443
    to_port         = 443
  }
}

resource "aws_network_acl" "db" {
  vpc_id = aws_vpc.recordable.id

  subnet_ids = [
    aws_subnet.storage_A.id,
    aws_subnet.storage_B.id,
  ]

  ingress {
    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = aws_subnet.compute.cidr_block
    from_port  = 5432
    to_port    = 5432
  }

  egress {
    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = aws_subnet.compute.cidr_block
    from_port  = 1024
    to_port    = 65535
  }

  ingress {
    protocol   = "tcp"
    rule_no    = 110
    action     = "allow"
    cidr_block = aws_subnet.cd.cidr_block
    from_port  = 5432
    to_port    = 5432
  }

  egress {
    protocol   = "tcp"
    rule_no    = 110
    action     = "allow"
    cidr_block = aws_subnet.cd.cidr_block
    from_port  = 1024
    to_port    = 65535
  }

}

resource "aws_network_acl" "cd" {
  vpc_id = aws_vpc.recordable.id

  subnet_ids = [
    aws_subnet.cd.id
  ]
  ingress {

    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = "10.0.2.0/23"
    from_port  = 1024
    to_port    = 65535
  }

  egress {
    protocol   = "tcp"
    rule_no    = 100
    action     = "allow"
    cidr_block = "10.0.2.0/23"
    from_port  = 5432
    to_port    = 5432
  }

  ingress {
    protocol   = "tcp"
    rule_no    = 200
    action     = "allow"
    cidr_block = "0.0.0.0/0"
    from_port  = 1024
    to_port    = 65535
  }

  egress {
    protocol   = "tcp"
    rule_no    = 200
    action     = "allow"
    cidr_block = "0.0.0.0/0"
    from_port  = 443
    to_port    = 443
  }
}

resource "aws_security_group" "lambda" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_security_group" "secretsmanager" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_security_group" "db" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_security_group" "codebuild" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_vpc_security_group_egress_rule" "lambda" {
  security_group_id            = aws_security_group.lambda.id
  referenced_security_group_id = aws_security_group.db.id
  ip_protocol                  = "tcp"

  from_port = 5432
  to_port   = 5432
}

resource "aws_vpc_security_group_ingress_rule" "db" {
  security_group_id            = aws_security_group.db.id
  referenced_security_group_id = aws_security_group.lambda.id

  ip_protocol = "tcp"
  from_port   = 5432
  to_port     = 5432
}

resource "aws_vpc_security_group_ingress_rule" "db_from_codebuild" {
  security_group_id            = aws_security_group.db.id
  referenced_security_group_id = aws_security_group.codebuild.id

  ip_protocol = "tcp"
  from_port   = 5432
  to_port     = 5432
}

resource "aws_vpc_security_group_ingress_rule" "secretsmanager_to_lambda" {
  security_group_id            = aws_security_group.secretsmanager.id
  referenced_security_group_id = aws_security_group.lambda.id

  ip_protocol = "tcp"
  from_port   = 443
  to_port     = 443
}


resource "aws_vpc_security_group_egress_rule" "lambda_to_secretsmanager" {
  security_group_id            = aws_security_group.lambda.id
  referenced_security_group_id = aws_security_group.secretsmanager.id

  ip_protocol = "tcp"
  from_port   = 443
  to_port     = 443
}

resource "aws_vpc_security_group_egress_rule" "codebuild_to_db" {
  security_group_id            = aws_security_group.codebuild.id
  referenced_security_group_id = aws_security_group.db.id

  ip_protocol = "tcp"

  from_port = 5432
  to_port   = 5432
}

resource "aws_egress_only_internet_gateway" "internet_gateway" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_vpc_endpoint" "secretmanager" {
  vpc_id            = aws_vpc.recordable.id
  service_name      = "com.amazonaws.eu-west-3.secretsmanager"
  vpc_endpoint_type = "Interface"

  subnet_ids = [
    aws_subnet.compute.id
  ]

  security_group_ids = [
    aws_security_group.secretsmanager.id
  ]

  private_dns_enabled = true
}

data "aws_prefix_list" "s3" {
  name = "com.amazonaws.eu-west-3.s3"
}

resource "aws_vpc_security_group_egress_rule" "codebuild_to_s3" {
  security_group_id = aws_security_group.codebuild.id
  prefix_list_id    = data.aws_prefix_list.s3.id

  ip_protocol = "tcp"
  from_port   = 443
  to_port     = 443
}

resource "aws_vpc_endpoint" "s3" {
  vpc_id            = aws_vpc.recordable.id
  service_name      = "com.amazonaws.eu-west-3.s3"
  vpc_endpoint_type = "Gateway"

  route_table_ids = [aws_route_table.cd.id]
}

resource "aws_route_table" "cd" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_route_table_association" "cd" {
  subnet_id      = aws_subnet.cd.id
  route_table_id = aws_route_table.cd.id
}

resource "aws_route_table" "compute" {
  vpc_id = aws_vpc.recordable.id
}

resource "aws_route_table_association" "compute" {
  route_table_id = aws_route_table.compute.id
  subnet_id      = aws_subnet.compute.id
}

resource "aws_route" "compute_egress_gateway" {
  route_table_id              = aws_route_table.compute.id
  destination_ipv6_cidr_block = "::/0"
  egress_only_gateway_id      = aws_egress_only_internet_gateway.internet_gateway.id
}

resource "aws_vpc_security_group_egress_rule" "lambda_https_ipv6" {
  security_group_id = aws_security_group.lambda.id

  cidr_ipv6   = "::/0"
  ip_protocol = "tcp"

  from_port = 443
  to_port   = 443
}
