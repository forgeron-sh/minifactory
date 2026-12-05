//! `minifactory project add` and `login` (DEC-0109): what they check, what they write,
//! and which token a command takes.

use std::io::Write;

use crate::common::*;

fn config_of(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path.join(".git/config")).unwrap()
}

fn project_add(repo: &Repo, address: &str, xdg: &std::path::Path) -> Run {
    let output = minifactory(&repo.path)
        .args(["project", "add", address])
        .env("MINIFACTORY_TOKEN", &repo.token)
        .env("XDG_CONFIG_HOME", xdg)
        .env("HOME", xdg)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

#[test]
fn a_server_that_answers_is_recorded_in_the_git_config_and_in_projects_toml() {
    let repo = Repo::unconnected();
    let xdg = tempfile::tempdir().unwrap();
    let address = format!("{}/p/{PROJECT}", repo.server_url());
    let run = project_add(&repo, &address, xdg.path());
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(config_of(&repo).contains(&address), "{}", config_of(&repo));
    let file = std::fs::read_to_string(xdg.path().join("minifactory/projects.toml")).unwrap();
    assert!(file.contains(&repo.server_url()), "{file}");
}

#[test]
fn an_unreachable_address_fails_on_one_line_and_writes_nothing() {
    let repo = Repo::unconnected();
    let xdg = tempfile::tempdir().unwrap();
    let before = config_of(&repo);
    let run = project_add(&repo, "http://127.0.0.1:1/p/demo", xdg.path());
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();
    assert_eq!(config_of(&repo), before);
    assert!(!xdg.path().join("minifactory/projects.toml").exists());
}

#[test]
fn something_that_is_not_a_server_fails_and_writes_nothing() {
    let repo = Repo::unconnected();
    let xdg = tempfile::tempdir().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi")
                .ok();
        }
    });
    let before = config_of(&repo);
    let run = project_add(
        &repo,
        &format!("http://127.0.0.1:{port}/p/demo"),
        xdg.path(),
    );
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();
    assert_eq!(config_of(&repo), before);
    assert!(!xdg.path().join("minifactory/projects.toml").exists());
}

#[test]
fn a_command_on_a_closed_port_fails_on_one_line() {
    let repo = Repo::new();
    git(
        &repo.path,
        &["config", "minifactory.server", "http://127.0.0.1:1/p/demo"],
    );
    let output = minifactory(&repo.path)
        .args(["list", "missions"])
        .env("MINIFACTORY_TOKEN", "mf_none")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.trim_end().lines().count(), 1, "{stderr}");
}

#[test]
fn the_environment_token_wins_and_a_runner_token_cannot_accept_a_decision() {
    let repo = Repo::new();
    let id = decision(&repo.store(), "Needs a human");
    let runner = repo.runner_token();
    let output = minifactory(&repo.path)
        .args(["decision", "accept", &id.to_string()])
        .env("MINIFACTORY_TOKEN", &runner)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let ok = minifactory(&repo.path)
        .args(["decision", "accept", &id.to_string()])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0), "{:?}", ok);
}

#[test]
fn login_checks_the_token_before_it_keeps_it() {
    let repo = Repo::new();
    let output = minifactory(&repo.path)
        .args(["login", &format!("{}/p/{}", repo.server_url(), PROJECT)])
        .env_remove("MINIFACTORY_TOKEN")
        .write_stdin("mf_wrong\n")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
}

#[test]
fn a_server_of_another_protocol_is_refused_and_nothing_is_written() {
    let repo = Repo::unconnected();
    let xdg = tempfile::tempdir().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        use std::io::Read;
        for mut stream in listener.incoming().flatten() {
            let mut buffer = [0_u8; 1024];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
            let body = if request.starts_with("GET /health") {
                "ok"
            } else {
                "{\"protocol\":2}"
            };
            let status = if body == "ok" {
                "200 OK"
            } else {
                "404 Not Found"
            };
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).ok();
        }
    });
    let before = config_of(&repo);
    let run = project_add(
        &repo,
        &format!("http://127.0.0.1:{port}/p/demo"),
        xdg.path(),
    );
    assert_eq!(run.code, 1, "{}", run.stdout);
    run.assert_one_line_error();
    assert_eq!(config_of(&repo), before);
    assert!(!xdg.path().join("minifactory/projects.toml").exists());
}
