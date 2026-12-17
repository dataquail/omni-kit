#![cfg(feature = "testing")]

use pretty_assertions::assert_eq;

use crate::fixtures::FIXTURE_MIGRATIONS;
use crate::migrator::{
    DEFAULT_HISTORY_TABLE, Migration, MigrationSet, reset_and_migrate, run_migrations,
};
use crate::testing::{migrate_test_database, test_database, test_database_config, truncate};
use crate::{Database, text_array};

async fn schemas_of_the_set(database: &Database) -> Vec<String> {
    let rows: Vec<(String,)> = database
        .rows(
            "SELECT schema_name::text FROM information_schema.schemata
             WHERE schema_name = ANY($1::text[]) ORDER BY schema_name",
            &[&text_array(FIXTURE_MIGRATIONS.schemas.iter().copied())],
        )
        .await
        .unwrap();

    rows.into_iter().map(|(name,)| name).collect()
}

#[tokio::test]
async fn migrates_every_schema_of_the_set_onto_an_emptied_database() {
    let database = test_database(&FIXTURE_MIGRATIONS).await;
    truncate(&database, &["user.users"]).await;

    let schemas = schemas_of_the_set(&database).await;
    assert!(schemas.contains(&"platform".to_owned()), "{schemas:?}");
    assert!(schemas.contains(&"user".to_owned()), "{schemas:?}");

    let (count,): (i64,) = database
        .row(r#"SELECT count(*) FROM "user".users"#, &[])
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn records_every_migration_and_applies_nothing_twice() {
    migrate_test_database(&FIXTURE_MIGRATIONS).await;
    let database = Database::connect(&test_database_config()).unwrap();

    let history: Vec<(i32, String)> = database
        .rows(
            &format!(
                "SELECT migration_id, name FROM {} ORDER BY migration_id",
                FIXTURE_MIGRATIONS.history_table
            ),
            &[],
        )
        .await
        .unwrap();
    let expected: Vec<(i32, String)> = FIXTURE_MIGRATIONS
        .migrations
        .iter()
        .map(|m| (m.id, m.name.to_owned()))
        .collect();
    assert_eq!(history, expected);

    assert!(
        run_migrations(&database, &FIXTURE_MIGRATIONS)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn applies_only_the_migrations_above_the_recorded_high_water_mark() {
    static SCRATCH: &[Migration] = &[
        Migration {
            id: 1,
            name: "create_schema_scratch",
            sql: "CREATE SCHEMA scratch_migrator;",
        },
        Migration {
            id: 2,
            name: "create_table_scratch_notes",
            sql: "CREATE TABLE scratch_migrator.notes (id integer);",
        },
    ];
    static FIRST: MigrationSet = MigrationSet::new(
        match SCRATCH.split_first() {
            Some((first, _)) => std::slice::from_ref(first),
            None => &[],
        },
        &["scratch_migrator"],
    )
    .with_history_table("scratch_migrator_history");
    static BOTH: MigrationSet = MigrationSet::new(SCRATCH, &["scratch_migrator"])
        .with_history_table("scratch_migrator_history");

    let database = test_database(&FIXTURE_MIGRATIONS).await;
    reset_and_migrate(&database, &FIRST).await.unwrap();

    let applied = run_migrations(&database, &BOTH).await.unwrap();
    assert_eq!(applied, vec![(2, "create_table_scratch_notes")]);

    let failed = run_migrations(
        &database,
        &MigrationSet::new(
            &[Migration {
                id: 3,
                name: "broken",
                sql: "THIS IS NOT SQL;",
            }],
            &[],
        )
        .with_history_table("scratch_migrator_history"),
    )
    .await
    .unwrap_err();
    assert!(failed.to_string().contains("0003_broken"));

    reset_and_migrate(
        &database,
        &MigrationSet::new(&[], &["scratch_migrator"])
            .with_history_table("scratch_migrator_history"),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn reset_drops_every_schema_of_the_set_and_reapplies_everything() {
    let database = test_database(&FIXTURE_MIGRATIONS).await;
    database
        .exec(
            r#"INSERT INTO "user".users (email) VALUES ('stale@example.com')"#,
            &[],
        )
        .await
        .unwrap();

    let applied = reset_and_migrate(&database, &FIXTURE_MIGRATIONS)
        .await
        .unwrap();

    assert_eq!(applied.len(), FIXTURE_MIGRATIONS.migrations.len());
    let (count,): (i64,) = database
        .row(r#"SELECT count(*) FROM "user".users"#, &[])
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn a_set_records_itself_in_the_default_history_table_unless_it_names_one() {
    let set = MigrationSet::new(&[], &[]);
    assert_eq!(set.history_table, DEFAULT_HISTORY_TABLE);
    assert_eq!(
        set.with_history_table("elsewhere").history_table,
        "elsewhere"
    );
}
