//! Milestone 4: the binary's commands, end to end.

use std::io::Read;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const BINARY: &str = env!("CARGO_BIN_EXE_minifactory-server");

fn run(args: &[&str]) -> Output {
    Command::new(BINARY)
        .args(args)
        .env_remove("RUST_BACKTRACE")
        .output()
        .unwrap()
}

fn data_arg(data: &Path) -> String {
    data.to_str().unwrap().to_owned()
}

/// A child killed when the test ends, passed or not.
struct Serving(Child);

impl Drop for Serving {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

#[test]
fn init_on_a_directory_that_is_not_empty_writes_nothing_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("mine.txt"), "kept").unwrap();
    let output = run(&["init", dir.path().to_str().unwrap()]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("is not empty"), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn the_token_init_prints_reads_a_project_created_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let output = run(&["init", &data_arg(&data)]);
    assert!(output.status.success(), "{output:?}");
    let token = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    assert!(token.starts_with("mf_"), "{token}");

    let created = run(&["--data", &data_arg(&data), "project", "create", "demo"]);
    assert!(created.status.success(), "{created:?}");

    // A port free a moment ago: the server binds it next.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(
        data.join("server.toml"),
        format!("listen = \"127.0.0.1:{port}\"\n"),
    )
    .unwrap();
    let _serving = Serving(
        Command::new(BINARY)
            .args(["--data", &data_arg(&data), "serve"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let url = format!("http://127.0.0.1:{port}");
    let started = Instant::now();
    while agent.get(format!("{url}/health")).call().is_err() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the server did not start"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut response = agent
        .get(format!("{url}/p/demo/sync_id"))
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    let mut body = String::new();
    response
        .body_mut()
        .as_reader()
        .read_to_string(&mut body)
        .unwrap();
    assert_eq!(body, r#"{"sync_id":0}"#);
}

#[test]
fn serve_off_loopback_in_plain_http_refuses_with_one_line_naming_the_address() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    assert!(run(&["init", &data_arg(&data)]).status.success());
    std::fs::write(data.join("server.toml"), "listen = \"0.0.0.0:8080\"\n").unwrap();
    let output = run(&["--data", &data_arg(&data), "serve"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("0.0.0.0:8080"), "{stderr}");
}

#[test]
fn tokens_are_minted_revoked_and_the_owner_reset_from_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let data = data_arg(&data);
    assert!(run(&["init", &data]).status.success());
    assert!(
        run(&["--data", &data, "project", "create", "demo"])
            .status
            .success()
    );
    let minted = run(&[
        "--data",
        &data,
        "token",
        "mint",
        "--kind",
        "runner",
        "--name",
        "laptop",
        "--project",
        "demo",
    ]);
    assert!(minted.status.success(), "{minted:?}");
    let stderr = String::from_utf8(minted.stderr).unwrap();
    let id = stderr
        .split_whitespace()
        .find(|word| word.starts_with("tok_"))
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    assert!(
        run(&["--data", &data, "token", "revoke", &id])
            .status
            .success()
    );
    assert!(
        !run(&["--data", &data, "token", "revoke", &id])
            .status
            .success()
    );
    let reset = run(&["--data", &data, "owner", "reset"]);
    assert!(reset.status.success());
    assert!(String::from_utf8(reset.stdout).unwrap().starts_with("mf_"));
}
