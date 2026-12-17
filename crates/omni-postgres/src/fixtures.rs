#![cfg(feature = "testing")]

//! The schema omni-postgres' own integration tests run against: a users table with a unique
//! email, a roles table keyed to it, and the outbox tables in `platform`.

use crate::migrator::{Migration, MigrationSet};
use crate::testing::OUTBOX_TABLES_SQL;

const MIGRATIONS: &[Migration] = &[
    Migration {
        id: 1,
        name: "create_schema_user",
        sql: r#"CREATE SCHEMA "user";
CREATE TABLE "user"."users" (
  "id" uuid PRIMARY KEY DEFAULT gen_random_uuid() NOT NULL,
  "email" varchar(255) NOT NULL,
  "country" varchar(50),
  "created_at" timestamp with time zone DEFAULT now() NOT NULL,
  "updated_at" timestamp with time zone DEFAULT now() NOT NULL,
  CONSTRAINT "users_email_unique" UNIQUE("email")
);"#,
    },
    Migration {
        id: 2,
        name: "create_schema_platform",
        sql: r#"CREATE SCHEMA "platform";
CREATE TABLE "platform"."roles" (
  "user_id" uuid NOT NULL,
  "role" varchar(32) NOT NULL,
  "granted_at" timestamp with time zone DEFAULT now() NOT NULL,
  CONSTRAINT "roles_pkey" PRIMARY KEY ("user_id", "role"),
  CONSTRAINT "roles_user_id_users_id_fk" FOREIGN KEY ("user_id") REFERENCES "user"."users"("id") ON DELETE CASCADE
);"#,
    },
    Migration {
        id: 3,
        name: "create_outbox_tables",
        sql: OUTBOX_TABLES_SQL,
    },
];

pub static FIXTURE_MIGRATIONS: MigrationSet =
    MigrationSet::new(MIGRATIONS, &["user", "platform", "custom_outbox"])
        .with_history_table("fixture_migrations");
