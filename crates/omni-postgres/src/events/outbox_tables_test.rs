use pretty_assertions::assert_eq;

use crate::events::{OutboxTables, TableName};

#[test]
fn the_default_tables_live_in_the_platform_schema() {
    let tables = OutboxTables::default();
    assert_eq!(tables.outbox.to_string(), r#""platform"."event_outbox""#);
    assert_eq!(
        tables.deliveries.to_string(),
        r#""platform"."event_deliveries""#
    );
    assert_eq!(tables.queue.to_string(), r#""platform"."event_queue""#);
}

#[test]
fn a_table_name_is_quoted_part_by_part() {
    let name = TableName::new("user", "odd\"name");
    assert_eq!(name.schema(), "user");
    assert_eq!(name.table(), "odd\"name");
    assert_eq!(name.to_string(), r#""user"."odd""name""#);
}

#[test]
fn the_ddl_names_the_configured_tables() {
    let sql = OutboxTables::in_schema("custom_outbox").create_tables_sql();
    assert!(sql.contains(r#"CREATE TABLE "custom_outbox"."event_outbox""#));
    assert!(sql.contains(r#"CREATE TABLE "custom_outbox"."event_deliveries""#));
    assert!(sql.contains(r#"CREATE TABLE "custom_outbox"."event_queue""#));
    assert!(sql.contains(r#""event_outbox_unrelayed_idx""#));
}

#[cfg(feature = "testing")]
#[test]
fn the_testing_ddl_is_the_default_tables_ddl() {
    assert_eq!(
        crate::testing::OUTBOX_TABLES_SQL,
        OutboxTables::default().create_tables_sql()
    );
}
