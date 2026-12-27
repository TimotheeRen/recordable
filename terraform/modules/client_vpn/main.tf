resource "aws_ec2_client_vpn_endpoint" "client_vpn" {
  client_cidr_block      = "10.1.0.0/22"
  server_certificate_arn = var.server_certificate_arn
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
