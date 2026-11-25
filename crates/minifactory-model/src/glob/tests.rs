use super::matches;

#[test]
fn an_exact_path() {
    assert!(matches("crates/a/src/lib.rs", "crates/a/src/lib.rs"));
    assert!(matches("README.md", "README.md"));
    assert!(!matches("crates/a/src/lib.rs", "crates/a/src/lib.rs.bak"));
    assert!(!matches("crates/a/src/lib.rs", "crates/a/src/lib.r"));
    assert!(!matches("crates/a/src/lib.rs", "other/crates/a/src/lib.rs"));
}

#[test]
fn a_star_within_a_segment() {
    assert!(matches("src/*.rs", "src/main.rs"));
    assert!(matches("src/*", "src/main.rs"));
    assert!(matches("src/ma*.rs", "src/main.rs"));
    assert!(matches("src/m*n.rs", "src/main.rs"));
    // A star may stand for nothing.
    assert!(matches("src/main*.rs", "src/main.rs"));
    assert!(!matches("src/*.rs", "src/main.toml"));
    assert!(!matches("src/*.rs", "lib/main.rs"));
}

#[test]
fn a_star_does_not_cross_a_slash() {
    assert!(!matches("src/*", "src/a/b.rs"));
    assert!(!matches("*.rs", "src/main.rs"));
    assert!(!matches("src/*.rs", "src/a/main.rs"));
    assert!(!matches("crates/*/lib.rs", "crates/a/src/lib.rs"));
    assert!(matches("crates/*/lib.rs", "crates/a/lib.rs"));
}

#[test]
fn a_double_star_at_the_start() {
    assert!(matches("**/lib.rs", "crates/a/src/lib.rs"));
    assert!(matches("**/lib.rs", "src/lib.rs"));
    assert!(matches("**.rs", "crates/a/src/lib.rs"));
    assert!(!matches("**/lib.rs", "crates/a/src/main.rs"));
    assert!(!matches("**/lib.rs", "crates/a/src/mylib.rs"));
}

#[test]
fn a_double_star_in_the_middle() {
    assert!(matches("crates/**/lib.rs", "crates/a/src/lib.rs"));
    assert!(matches("crates/**/lib.rs", "crates/a/lib.rs"));
    assert!(!matches("crates/**/lib.rs", "other/a/lib.rs"));
    assert!(!matches("crates/**/lib.rs", "crates/a/src/main.rs"));
}

#[test]
fn a_double_star_at_the_end() {
    assert!(matches("crates/model/**", "crates/model/src/lib.rs"));
    assert!(matches("crates/model/**", "crates/model/Cargo.toml"));
    assert!(matches("**", "any/path/at/all.rs"));
    assert!(!matches("crates/model/**", "crates/cli/src/main.rs"));
    assert!(!matches("crates/model/**", "crates/modelling/lib.rs"));
}

#[test]
fn a_double_star_slash_matches_zero_segments() {
    assert!(matches("**/lib.rs", "lib.rs"));
    assert!(matches("crates/**/lib.rs", "crates/lib.rs"));
    assert!(matches("a/**/b/**/c.rs", "a/b/c.rs"));
    assert!(!matches("crates/**/lib.rs", "crateslib.rs"));
}

#[test]
fn no_match() {
    assert!(!matches("src/main.rs", ""));
    assert!(!matches("", "src/main.rs"));
    assert!(!matches("src/*.rs", "src/"));
    assert!(!matches("docs/**", "src/docs/a.md"));
    assert!(matches("", ""));
}
