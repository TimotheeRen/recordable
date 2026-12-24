schema "public" {}

enum "grade" {
  schema = schema.public
  values = ["visitor", "starter", "premium", "max"]
}

table "users" {
  schema = schema.public

  column "username" {
    type = text
    null = false
  }

  column "grade" {
    type = enum.grade
    null = false
  }

  column "consumed_credits" {
    type = int
    null = false
    default = 0
  }

  primary_key {
    columns = [column.username]
  }
}

table "conversations" {
  schema = schema.public

  column "id" {
    type = text
    null = false
  }

  column "user_username" {
    type = text
    null = false
  }

  column "title" {
    type = text
    null = false
  }

  column "date" {
    type = timestamptz
    null = false
  }

  column "language" {
    type = text
    null = false
  }

  column "content" {
    type = text
    null = false
  }

  primary_key {
    columns = [
      column.id,
      column.user_username
    ]
  }

  foreign_key "conversations_user_fk" {
    columns = [column.user_username]
    ref_columns = [table.users.column.username]
    on_delete = CASCADE
    on_update = CASCADE
  }

  index "idx_conversations_user_username" {
    columns = [column.user_username]
  }
}

table "metrics" {
  schema = schema.public

  column "day" {
    type = int
    null = false
  }

  column "total_conversations" {
    type = int
    null = false
    default = 0
  }

  column "total_errors" {
    type = int
    null = false
    default = 0
  }

  column "user_username" {
    type = text
    null = false
  }

  primary_key {
    columns = [
      column.user_username,
      column.day
    ]
  }

  foreign_key "metrics_user_fk" {
    columns = [column.user_username]
    ref_columns = [table.users.column.username]
    on_delete = CASCADE
    on_update = CASCADE
  }
}
