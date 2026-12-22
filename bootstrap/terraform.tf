terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 6.75.0"
    }
  }
  required_version = ">= 1.16.6"
}

provider "aws" {
  region = "eu-west-3"
}
