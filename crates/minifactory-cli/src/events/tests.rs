use std::ffi::OsStr;
use std::path::PathBuf;

use super::*;

#[test]
fn the_data_directory_follows_xdg_then_home() {
    let xdg = Some(OsStr::new("/xdg"));
    let home = Some(OsStr::new("/home/me"));
    assert_eq!(
        data_location(Platform::Unix, xdg, home, None),
        Some(PathBuf::from("/xdg/minifactory"))
    );
    assert_eq!(
        data_location(Platform::Unix, Some(OsStr::new("relative")), home, None),
        Some(PathBuf::from("/home/me/.local/share/minifactory"))
    );
    assert_eq!(data_location(Platform::Unix, None, None, None), None);
    assert_eq!(data_location(Platform::Windows, None, None, None), None);
}

#[test]
fn every_builtin_view_answers_on_an_empty_warehouse() {
    let dir = tempfile::tempdir().expect("a directory");
    let warehouse = Warehouse::new(dir.path().join("events"));
    for (name, sql) in BUILTIN_VIEWS {
        warehouse
            .query(sql)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

#[test]
fn ingest_without_sources_names_the_file_to_write() {
    let dir = tempfile::tempdir().expect("a directory");
    let places = Places {
        config: dir.path().join("config"),
        data: dir.path().join("data"),
    };
    let failure = declared_sources(&places).expect_err("no sources.toml");
    let text = failure.plain();
    assert!(text.contains("sources.toml"), "{text}");
    assert!(text.contains("kind = \"cli\""), "{text}");
}
