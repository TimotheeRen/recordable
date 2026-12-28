resource "aws_ec2_client_vpn_endpoint" "client_vpn" {
  client_cidr_block      = "10.1.0.0/22"
  server_certificate_arn = var.server_certificate_arn
  security_group_ids     = [var.security_group]
  connection_log_options {
    enabled = false
  }
  authentication_options {
    type                       = "certificate-authentication"
    root_certificate_chain_arn = var.server_certificate_arn
  }
}

resource "aws_ec2_client_vpn_network_association" "storage" {
  client_vpn_endpoint_id = aws_ec2_client_vpn_endpoint.client_vpn.id
  subnet_id              = var.subnet_compute_id
}

resource "aws_ec2_client_vpn_authorization_rule" "vpc" {
  client_vpn_endpoint_id = aws_ec2_client_vpn_endpoint.client_vpn.id

  target_network_cidr  = var.vpc_cidr
  authorize_all_groups = true
}
