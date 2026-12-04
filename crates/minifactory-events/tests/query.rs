//! Queries and views over the warehouse.

mod common;

use minifactory_events::query::{is_view_name, view_sql};
use minifactory_events::write::Writer;
use serde_json::json;

#[test]
fn an_empty_warehouse_answers_with_no_rows() {
    let (_dir, warehouse) = common::warehouse();
    let table = warehouse
        .query("select count(*) as n from events")
        .expect("the query");
    assert_eq!(table.columns, vec!["n".to_owned()]);
    assert_eq!(table.rows, vec![vec![json!(0)]]);
}

#[test]
fn columns_come_in_the_order_of_the_query() {
    let (_dir, warehouse) = common::warehouse();
    let mut writer = Writer::new(&warehouse, "w");
    writer
        .append(
            &common::simple(1, "2026-12-04T10:00:00Z"),
            common::ms("2026-12-04T10:00:00Z"),
        )
        .expect("appended");
    let table = warehouse
        .query("select type as z, source as a, cast(time as varchar) as m from events;")
        .expect("the query");
    assert_eq!(table.columns, vec!["z", "a", "m"]);
    assert_eq!(table.rows[0][0], json!("test.event.v1"));
    assert_eq!(table.rows[0][1], json!("test://writer"));
    assert!(
        table.rows[0][2]
            .as_str()
            .expect("text")
            .starts_with("2026-12-04 10:00:00")
    );
}

#[test]
fn a_view_is_read_from_its_directory_then_from_the_built_in_ones() {
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::write(dir.path().join("mine.sql"), "select 1 as one").expect("written");
    let builtin = [
        ("per_type", "select type from events"),
        ("mine", "select 2"),
    ];
    assert_eq!(
        view_sql("mine", dir.path(), &builtin).expect("found"),
        "select 1 as one"
    );
    assert_eq!(
        view_sql("per_type", dir.path(), &builtin).expect("found"),
        "select type from events"
    );
    let err = view_sql("nope", dir.path(), &builtin).expect_err("unknown");
    let text = err.to_string();
    assert!(
        text.contains("nope") && text.contains(&dir.path().display().to_string()),
        "{text}"
    );
}

#[test]
fn a_view_name_is_one_word() {
    assert!(is_view_name("per_type"));
    assert!(is_view_name("fix-rounds"));
    assert!(!is_view_name("select count(*) from events"));
    assert!(!is_view_name("1x"));
}
