//! The scrubber.

use minifactory_events::scrub::{MASK, Scrubber};
use serde_json::{Value, json};

const KEY: &[u8] = b"a key of the warehouse, for tests";

fn scrubber(env: &[(&str, &str)]) -> Scrubber {
    Scrubber::new(env.iter().copied(), KEY).expect("a scrubber")
}

#[test]
fn an_aws_secret_in_an_assignment_is_masked() {
    let mut data = json!({"output": "export AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY done"});
    let count = scrubber(&[]).scrub(&mut data);
    let text = data["output"].as_str().expect("text");
    assert!(!text.contains("wJalrXUtnFEMI"), "{text}");
    assert!(text.starts_with("export AWS_SECRET_ACCESS_KEY="), "{text}");
    assert!(text.ends_with(" done"), "{text}");
    assert_eq!(count, 1);
}

#[test]
fn a_credential_key_is_masked_and_counted() {
    let mut data = json!({"env": {"AWS_SECRET_ACCESS_KEY": "wJalrXUtnFEMI", "input_tokens": 12, "author": "Ely"}});
    let count = scrubber(&[]).scrub(&mut data);
    assert_eq!(data["env"]["AWS_SECRET_ACCESS_KEY"], json!(MASK));
    assert_eq!(data["env"]["input_tokens"], json!(12));
    assert_eq!(data["env"]["author"], json!("Ely"));
    assert_eq!(count, 1);
}

#[test]
fn a_github_token_is_masked_wherever_it_is() {
    let token = format!("ghp_{}", "a1B2c3D4e5".repeat(4).get(..36).expect("36"));
    let mut data =
        json!({"lines": [format!("remote: {token}"), "nothing"], "nested": {"x": token}});
    let count = scrubber(&[]).scrub(&mut data);
    let text = data.to_string();
    assert!(!text.contains(&token), "{text}");
    assert!(text.contains("[masked:github-pat]"), "{text}");
    assert_eq!(count, 2);
}

#[test]
fn an_environment_value_of_nine_characters_is_masked() {
    let mut data = json!({"cwd": "/srv/x9y8z7w6v/work", "short": "abcdefgh"});
    let count = scrubber(&[("MY_TEST_VALUE", "x9y8z7w6v"), ("SHORT", "abcdefgh")]).scrub(&mut data);
    assert_eq!(data["cwd"], json!("/srv/[masked:env]/work"));
    // Eight characters are left: too many words would go.
    assert_eq!(data["short"], json!("abcdefgh"));
    assert_eq!(count, 1);
}

#[test]
fn a_joinable_identifier_becomes_a_stable_hmac() {
    let scrubber = scrubber(&[]);
    let mut first = json!({"email": "someone@example.com"});
    let mut second = json!({"user": {"email": "someone@example.com"}});
    assert_eq!(scrubber.scrub(&mut first), 1);
    assert_eq!(scrubber.scrub(&mut second), 1);
    let hashed = first["email"].as_str().expect("text");
    assert!(hashed.starts_with("hmac:"), "{hashed}");
    assert_eq!(second["user"]["email"], json!(hashed));
    let other = Scrubber::new(Vec::<(&str, &str)>::new(), b"another key").expect("a scrubber");
    assert_ne!(other.hmac("someone@example.com"), hashed);
}

#[test]
fn numbers_and_plain_text_are_kept() {
    let mut data = json!({"minutes": 12.5, "verdict": "valid", "ok": true, "none": null});
    let before: Value = data.clone();
    assert_eq!(scrubber(&[]).scrub(&mut data), 0);
    assert_eq!(data, before);
}

#[test]
fn the_key_is_made_once_and_kept() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("events").join("key");
    let first = minifactory_events::scrub::load_key(&path).expect("made");
    let second = minifactory_events::scrub::load_key(&path).expect("read");
    assert_eq!(first.len(), 32);
    assert_eq!(first, second);
}
