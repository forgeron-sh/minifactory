//! MIS-0043 milestone 1: the location of `projects.toml` and its list of projects.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::projects::{Project, location, parse};
use crate::run::{ConfigVars, Platform};

fn vars<'a>(
    xdg: Option<&'a str>,
    home: Option<&'a str>,
    appdata: Option<&'a str>,
) -> ConfigVars<'a> {
    ConfigVars {
        xdg_config_home: xdg.map(OsStr::new),
        home: home.map(OsStr::new),
        appdata: appdata.map(OsStr::new),
    }
}

#[test]
fn on_unix_the_file_is_in_xdg_config_home_when_it_is_absolute() {
    let got = location(Platform::Unix, &vars(Some("/xdg"), Some("/home/me"), None));
    assert_eq!(got, Ok(PathBuf::from("/xdg/minifactory/projects.toml")));
}

#[test]
fn on_unix_with_home_only_the_file_is_in_dot_config() {
    let got = location(Platform::Unix, &vars(None, Some("/home/me"), None));
    assert_eq!(
        got,
        Ok(PathBuf::from("/home/me/.config/minifactory/projects.toml"))
    );
    // A relative XDG_CONFIG_HOME is ignored, as for agent.toml.
    let got = location(Platform::Unix, &vars(Some("rel"), Some("/home/me"), None));
    assert_eq!(
        got,
        Ok(PathBuf::from("/home/me/.config/minifactory/projects.toml"))
    );
}

#[test]
fn on_unix_with_neither_variable_the_location_is_refused() {
    let why = location(Platform::Unix, &vars(None, None, None)).expect_err("refused");
    assert!(why.contains("HOME"), "{why}");
}

#[test]
fn on_windows_the_file_is_in_appdata_with_backslashes_on_any_host() {
    let got = location(
        Platform::Windows,
        &vars(
            Some("/xdg"),
            Some("/home/me"),
            Some(r"C:\Users\me\AppData\Roaming"),
        ),
    )
    .expect("located");
    assert_eq!(
        got.to_str(),
        Some(r"C:\Users\me\AppData\Roaming\minifactory\projects.toml")
    );
    let got =
        location(Platform::Windows, &vars(None, None, Some(r"C:\Roaming\"))).expect("located");
    assert_eq!(got.to_str(), Some(r"C:\Roaming\minifactory\projects.toml"));
    assert!(location(Platform::Windows, &vars(None, None, None)).is_err());
}

const FILE: &str = "/cfg/minifactory/projects.toml";

fn refused(text: &str) -> String {
    let err = parse(text, Path::new(FILE)).expect_err("refused");
    let line = err.to_string();
    assert!(!line.contains('\n'), "one line: {line:?}");
    assert!(line.contains(FILE), "names the file: {line}");
    line
}

#[test]
fn two_projects_one_named_and_one_named_by_its_last_component_in_file_order() {
    let text = r#"
[[projects]]
path = "/home/me/src/app"
name = "the-app"

[[projects]]
path = "/home/me/src/tools/"
"#;
    let got = parse(text, Path::new(FILE)).expect("parsed");
    assert_eq!(
        got,
        vec![
            Project {
                name: "the-app".to_owned(),
                path: PathBuf::from("/home/me/src/app"),
            },
            Project {
                name: "tools".to_owned(),
                path: PathBuf::from("/home/me/src/tools/"),
            },
        ]
    );
}

#[test]
fn a_missing_file_is_one_line_with_the_path_and_a_one_entry_example() {
    let err = super::projects::missing(Path::new(FILE)).to_string();
    assert!(!err.contains('\n'), "{err:?}");
    assert!(err.contains(FILE), "{err}");
    assert!(err.contains("[[projects]]"), "{err}");
    assert!(err.contains("path = \"/"), "{err}");
}

#[test]
fn a_file_with_no_project_is_refused_with_the_format() {
    for text in ["", "# nothing\n", "projects = []\n"] {
        let line = refused(text);
        assert!(line.contains("no project"), "{line}");
        assert!(line.contains("[[projects]]"), "{line}");
    }
}

#[test]
fn a_relative_path_is_refused_naming_the_entry() {
    let line = refused("[[projects]]\npath = \"src/app\"\n");
    assert!(line.contains("src/app"), "{line}");
    assert!(line.contains("absolute"), "{line}");
    let line = refused("[[projects]]\npath = \"\"\n");
    assert!(line.contains("absolute"), "{line}");
}

#[test]
fn an_entry_without_a_path_is_refused() {
    let line = refused("[[projects]]\nname = \"app\"\n");
    assert!(line.contains("path"), "{line}");
}

#[test]
fn a_key_other_than_path_and_name_is_refused_naming_the_key() {
    let line = refused("[[projects]]\npath = \"/a\"\nbranch = \"main\"\n");
    assert!(line.contains("branch"), "{line}");
    let line = refused("[[projects]]\npath = \"/a\"\n\n[other]\nx = 1\n");
    assert!(line.contains("other"), "{line}");
}

#[test]
fn two_projects_with_the_same_name_are_refused_naming_both_paths() {
    let line = refused("[[projects]]\npath = \"/a/app\"\n\n[[projects]]\npath = \"/b/app\"\n");
    assert!(line.contains("/a/app") && line.contains("/b/app"), "{line}");
    assert!(line.contains("app"), "{line}");
    // A given name counts as much as a default one.
    let line = refused(
        "[[projects]]\npath = \"/a/x\"\nname = \"app\"\n\n[[projects]]\npath = \"/b/app\"\n",
    );
    assert!(line.contains("/a/x") && line.contains("/b/app"), "{line}");
}

#[test]
fn toml_that_does_not_parse_is_refused() {
    let line = refused("[[projects\npath = ");
    assert!(line.contains("is not valid TOML"), "{line}");
}

#[test]
fn a_value_of_the_wrong_type_is_refused() {
    assert!(refused("[[projects]]\npath = 3\n").contains("path must be a string"));
    assert!(refused("[[projects]]\npath = \"/a\"\nname = 3\n").contains("name must be a string"));
    assert!(refused("projects = \"/a\"\n").contains("projects must be an array"));
}
