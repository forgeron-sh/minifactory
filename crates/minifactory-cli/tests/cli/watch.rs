//! MIS-0270 milestone 1: `start` loads every readable drive and `drive watch` keeps its
//! files in step with the server, through the binary and a real server (DEC-0117).

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use minifactory_cli::client::{Client, load_drive};
use minifactory_model::{DriveId, Role, SessionId};
use minifactory_protocol::{FileChange, FilesAnswer, FilesBatch};

use crate::common::*;

const DRIVE: DriveId = DriveId::new(1);
// Long: a loaded CI machine runs the server, the watcher and the test on few cores.
const LONG: Duration = Duration::from_secs(60);

/// A project with one free drive that the coder writes and everyone reads.
fn repo() -> Repo {
    let repo = Repo::new();
    mission(&repo.store(), "Watched", 1);
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
            "--writer", "coder",
        ],
    );
    repo
}

/// The server's side: a batch from another session of the same drive.
fn server_writes(
    client: &Client,
    session: u32,
    since: Option<u64>,
    changes: Vec<(&str, Option<u64>, &str)>,
) -> FilesAnswer {
    let mut link = client.files_link();
    let batch = FilesBatch {
        batch: format!("seed-{session}-{}", Instant::now().elapsed().as_nanos()),
        drive: DRIVE,
        session: SessionId::new(session),
        actor: Role::Coder,
        since,
        changes: changes
            .into_iter()
            .map(|(path, base, content)| FileChange {
                path: path.to_owned(),
                base,
                content: Some(content.as_bytes().to_vec()),
            })
            .collect(),
    };
    link.exchange(&batch).unwrap()
}

/// The content the server holds for `path`, read as a session that only loads.
fn server_has(client: &Client, path: &str) -> Option<String> {
    let mut link = client.files_link();
    let load = load_drive(&mut link, DRIVE, SessionId::new(9), Role::Coder, None).unwrap();
    load.files
        .get(path)
        .and_then(|file| file.content.clone())
        .map(|bytes| String::from_utf8(bytes).unwrap())
}

fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while started.elapsed() < LONG {
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("{what}: not within {LONG:?}");
}

/// The folder `start` made for the drive: its name is `<scope>-notes`.
fn drive_folder(dir: &Path) -> PathBuf {
    let drives = dir.join(".minifactory/drives");
    let found: Vec<PathBuf> = std::fs::read_dir(&drives)
        .unwrap_or_else(|err| panic!("{}: {err}", drives.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with("-notes"))
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

fn start(repo: &Repo) {
    let output = minifactory(&repo.path)
        .env("MINIFACTORY_SESSION", "SES-0001")
        .args(["start", "MIS-0001"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// `minifactory drive watch`, killed when dropped.
struct Watch(Child);

impl Drop for Watch {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn watch(dir: &Path, token: &str) -> Watch {
    watch_after(dir, token, 300)
}

/// A watcher that sends a changed file after `quiet_ms` without a change.
fn watch_after(dir: &Path, token: &str, quiet_ms: u32) -> Watch {
    let child = Process::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(dir)
        .env("MINIFACTORY_TOKEN", token)
        .env("MINIFACTORY_SESSION", "SES-0001")
        .env_remove("MINIFACTORY_ROLE")
        .args(["drive", "watch", "--quiet-ms", &quiet_ms.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    Watch(child)
}

#[test]
fn start_puts_each_readable_drive_under_drives_and_keeps_what_the_agent_wrote_on_a_second_start() {
    let repo = repo();
    let client = repo.store().client().unwrap().clone();
    server_writes(
        &client,
        2,
        None,
        vec![
            ("a.md", None, "from the server\n"),
            ("sub/b.md", None, "deep\n"),
        ],
    );
    start(&repo);
    let folder = drive_folder(&repo.path);
    assert_eq!(
        std::fs::read_to_string(folder.join("a.md")).unwrap(),
        "from the server\n"
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("sub/b.md")).unwrap(),
        "deep\n"
    );
    // The coder may write the drive: its files are not sealed.
    assert!(
        !std::fs::metadata(folder.join("a.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
    std::fs::write(folder.join("a.md"), "edited, not sent\n").unwrap();
    start(&repo);
    assert_eq!(
        std::fs::read_to_string(folder.join("a.md")).unwrap(),
        "edited, not sent\n"
    );
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_file_written_in_the_drive_reaches_the_server_and_a_change_there_reaches_the_disk() {
    let repo = repo();
    let client = repo.store().client().unwrap().clone();
    start(&repo);
    let _watch = watch(&repo.path, &repo.token);
    let folder = drive_folder(&repo.path);
    std::fs::write(folder.join("mine.md"), "written by the agent\n").unwrap();
    eventually("the file reaches the server", || {
        server_has(&client, "mine.md").as_deref() == Some("written by the agent\n")
    });
    server_writes(
        &client,
        2,
        None,
        vec![("theirs.md", None, "written elsewhere\n")],
    );
    eventually("the server's file reaches the disk", || {
        std::fs::read_to_string(folder.join("theirs.md"))
            .is_ok_and(|text| text == "written elsewhere\n")
    });
}

#[test]
fn a_conflict_is_told_to_the_agent_in_conflicts_md() {
    let repo = repo();
    let client = repo.store().client().unwrap().clone();
    let seeded = server_writes(
        &client,
        2,
        None,
        vec![("plan.md", None, "one\ntwo\nthree\n")],
    );
    let version = seeded.delta.files[0].version;
    start(&repo);
    let folder = drive_folder(&repo.path);
    // The server's change must land inside the quiet time of the local one, or the order
    // of the two sides, and with it which text the server keeps, depends on the load.
    let _watch = watch_after(&repo.path, &repo.token, 5000);
    std::fs::write(folder.join("plan.md"), "one\nmine\nthree\n").unwrap();
    server_writes(
        &client,
        2,
        None,
        vec![("plan.md", Some(version), "one\ntheirs\nthree\n")],
    );
    eventually("the conflict is told", || {
        std::fs::read_to_string(repo.path.join(".minifactory/conflicts.md"))
            .is_ok_and(|text| text.contains("plan.md"))
    });
    assert_eq!(
        server_has(&client, "plan.md").as_deref(),
        Some("one\ntheirs\nthree\n")
    );
}

/// A TCP proxy in front of the server that a test cuts and restores.
struct Proxy {
    address: SocketAddr,
    down: Arc<AtomicBool>,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Proxy {
    fn start(upstream: &str) -> Self {
        let upstream = upstream.trim_start_matches("http://").to_owned();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy = Self {
            address: listener.local_addr().unwrap(),
            down: Arc::new(AtomicBool::new(false)),
            open: Arc::new(Mutex::new(Vec::new())),
        };
        let (down, open) = (Arc::clone(&proxy.down), Arc::clone(&proxy.open));
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                if down.load(Ordering::SeqCst) {
                    client.shutdown(Shutdown::Both).ok();
                    continue;
                }
                let Ok(server) = TcpStream::connect(&upstream) else {
                    continue;
                };
                open.lock().unwrap().push(client.try_clone().unwrap());
                open.lock().unwrap().push(server.try_clone().unwrap());
                let (mut a, mut b) = (client.try_clone().unwrap(), server.try_clone().unwrap());
                std::thread::spawn(move || copy(&mut a, &mut b));
                let (mut c, mut d) = (server, client);
                std::thread::spawn(move || copy(&mut c, &mut d));
            }
        });
        proxy
    }

    fn set_down(&self, down: bool) {
        self.down.store(down, Ordering::SeqCst);
        if down {
            for stream in self.open.lock().unwrap().drain(..) {
                stream.shutdown(Shutdown::Both).ok();
            }
        }
    }
}

fn copy(from: &mut TcpStream, to: &mut TcpStream) {
    let mut buffer = [0_u8; 8192];
    while let Ok(read) = from.read(&mut buffer) {
        if read == 0 || to.write_all(&buffer[..read]).is_err() {
            break;
        }
    }
    to.shutdown(Shutdown::Both).ok();
    from.shutdown(Shutdown::Both).ok();
}

#[test]
fn with_the_server_cut_the_write_succeeds_and_goes_in_order_when_it_returns() {
    let repo = repo();
    let client = repo.store().client().unwrap().clone();
    start(&repo);
    let proxy = Proxy::start(&repo.server_url());
    repo.git(&[
        "config",
        "minifactory.server",
        &format!("http://{}/p/{PROJECT}", proxy.address),
    ]);
    let _watch = watch(&repo.path, &repo.token);
    let folder = drive_folder(&repo.path);
    std::fs::write(folder.join("first.md"), "1\n").unwrap();
    eventually("the first file goes through the proxy", || {
        server_has(&client, "first.md").is_some()
    });
    proxy.set_down(true);
    std::fs::write(folder.join("second.md"), "2\n").unwrap();
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(
        std::fs::read_to_string(folder.join("second.md")).unwrap(),
        "2\n"
    );
    assert_eq!(server_has(&client, "second.md"), None);
    std::fs::write(folder.join("third.md"), "3\n").unwrap();
    proxy.set_down(false);
    eventually("the writes made while it was cut go", || {
        server_has(&client, "second.md").is_some() && server_has(&client, "third.md").is_some()
    });
}

#[test]
fn a_file_larger_than_a_message_goes_to_the_server_in_chunks_and_comes_back_whole() {
    let repo = repo();
    let client = repo.store().client().unwrap().clone();
    start(&repo);
    let _watch = watch(&repo.path, &repo.token);
    let folder = drive_folder(&repo.path);
    let big: String = (0..2_000_000_u32)
        .map(|n| char::from(b'a' + u8::try_from(n % 26).unwrap()))
        .collect();
    std::fs::write(folder.join("big.txt"), &big).unwrap();
    std::fs::write(folder.join("small.md"), "small\n").unwrap();
    eventually("the large file and the small one reach the server", || {
        server_has(&client, "big.txt").as_deref() == Some(big.as_str())
            && server_has(&client, "small.md").is_some()
    });
    // Another session's large file comes down in chunks, as a load does.
    let other: String = big.chars().rev().collect();
    server_writes(&client, 2, None, vec![("other.txt", None, &other)]);
    eventually("the large file of another session reaches the disk", || {
        std::fs::read_to_string(folder.join("other.txt")).is_ok_and(|text| text == other)
    });
}
