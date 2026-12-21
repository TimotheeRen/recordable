data "aws_iam_policy_document" "transcribe_assume_role" {
  statement {
    effect = "Allow"
    actions = [
      "sts:AssumeRoleWithWebIdentity",
    ]
    principals {
      type        = "Federated"
      identifiers = ["cognito-identity.amazonaws.com"]
    }
    condition {
      test     = "StringEquals"
      variable = "cognito-identity.amazonaws.com:aud"
      values   = [aws_cognito_identity_pool.identity_pool.id]
    }

    condition {
      test     = "ForAnyValue:StringLike"
      variable = "cognito-identity.amazonaws.com:amr"
      values   = ["authenticated"]
    }

  }
}

resource "aws_iam_role" "transcribe_role" {
  name               = "transcribe_role"
  assume_role_policy = data.aws_iam_policy_document.transcribe_assume_role.json
}

data "aws_iam_policy_document" "transcribe_permissions" {
  statement {
    effect = "Allow"
    actions = [
      "transcribe:StartStreamTranscription",
    ]
    resources = ["*"]
  }
}

resource "aws_iam_policy" "transcribe" {
  name   = "transcribe_policy"
  policy = data.aws_iam_policy_document.transcribe_permissions.json
}

resource "aws_cognito_identity_pool_roles_attachment" "transcribe_attachement" {
  identity_pool_id = aws_cognito_identity_pool.identity_pool.id

  roles = {
    authenticated = aws_iam_role.transcribe_role.arn
  }
}

resource "aws_iam_role_policy_attachment" "transcribe" {
  role       = aws_iam_role.transcribe_role.name
  policy_arn = aws_iam_policy.transcribe.arn
}
