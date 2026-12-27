terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 6.75.0"
    }
    archive = {
      source  = "hashicorp/archive"
      version = "~> 2.8.1"
    }
    atlas = {
      source  = "ariga/atlas"
      version = "0.10.3"
    }
    tls = {
      source  = "hashicorp/tls"
      version = "4.4.2"
    }
  }
  required_version = ">= 1.16.6"
}

provider "aws" {
  region = "eu-west-3"
}

provider "atlas" {
  dev_url = "docker://postgres/18/dev"
}
