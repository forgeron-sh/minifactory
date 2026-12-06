//! The watcher against a small stand-in for the server and a clock the tests move
//! (MIS-0270, milestone 1). The real server is in `tests/cli/watch.rs`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use minifactory_model::{DriveId, HumanForm, Role, SessionId};
use minifactory_protocol::{
    FileConflict, FileOutcome, FileResult, FileState, FilesAnswer, FilesBatch, FilesDelta,
};
use tempfile::TempDir;

use super::*;
use minifactory_cli::client::{ClientError, Load, LoadError, Loaded};

const DRIVE: DriveId = DriveId::new(2);
const SESSION: SessionId = SessionId::new(1);
const ROLE: Role = Role::Human(HumanForm::Terminal);
const QUIET: Duration = Duration::from_secs(3);

/// What the server does with each file, as far as the watcher can tell.
#[derive(Default)]
struct Server {
    files: BTreeMap<String, (u64, Vec<u8>)>,
    sync: u64,
    sent: Vec<FilesBatch>,
    down: bool,
    refuse: Vec<String>,
    conflict: Vec<String>,
    conflicts: Vec<FileConflict>,
    answers: BTreeMap<String, FilesAnswer>,
    announced: Vec<FilesDelta>,
    /// The next batch is written and its answer lost on the way.
    lose_answer: bool,
    /// The server refuses whole batches.
    refuse_batches: bool,
    /// The id of every batch that reached `exchange`, applied or not.
    calls: Vec<String>,
}

impl Server {
    fn put(&mut self, path: &str, content: &str) {
        self.sync += 1;
        self.files
            .insert(path.to_owned(), (self.sync, content.as_bytes().to_vec()));
    }

    fn delta(&self, since: Option<u64>) -> FilesDelta {
        let floor = since.unwrap_or(0);
        FilesDelta {
            sync_id: self.sync,
            drive: DRIVE,
            files: self
                .files
                .iter()
                .filter(|(_, (version, _))| *version > floor)
                .map(|(path, (version, content))| FileState {
                    path: path.clone(),
                    version: *version,
                    content: Some(content.clone()),
                    large: false,
                })
                .collect(),
            conflicts: self
                .conflicts
                .iter()
                .filter(|conflict| conflict.sync_id > floor)
                .cloned()
                .collect(),
        }
    }
}

impl Link for Server {
    fn exchange(&mut self, batch: &FilesBatch) -> Result<FilesAnswer, ClientError> {
        if self.down {
            return Err(unreachable());
        }
        if self.refuse_batches && !batch.changes.is_empty() {
            return Err(ClientError::Refused(
                minifactory_protocol::Refusal::bad_request("a batch it will not take"),
            ));
        }
        // A batch with no change only holds the drive: not what the tests count.
        if !batch.changes.is_empty() {
            self.calls.push(batch.batch.clone());
        }
        if let Some(answer) = self.answers.get(&batch.batch) {
            return Ok(answer.clone());
        }
        if !batch.changes.is_empty() {
            self.sent.push(batch.clone());
        }
        let mut results = Vec::new();
        for change in &batch.changes {
            let result = if self.refuse.contains(&change.path) {
                FileResult::Refused {
                    reason: "it looks like a secret".to_owned(),
                }
            } else if self.conflict.contains(&change.path) {
                let copy = format!("{}.conflict-SES-0001", change.path);
                let kept = self
                    .files
                    .get(&change.path)
                    .map_or(0, |(version, _)| *version);
                self.put(
                    &copy,
                    &String::from_utf8_lossy(change.content.as_deref().unwrap_or(&[])),
                );
                self.conflicts.push(FileConflict {
                    sync_id: self.sync,
                    path: change.path.clone(),
                    copy: Some(copy.clone()),
                    session: SESSION,
                    version: kept,
                });
                FileResult::Conflict {
                    version: kept,
                    copy: Some(copy),
                }
            } else if let Some(content) = &change.content {
                self.sync += 1;
                self.files
                    .insert(change.path.clone(), (self.sync, content.clone()));
                FileResult::Applied { version: self.sync }
            } else {
                self.files.remove(&change.path);
                self.sync += 1;
                FileResult::Applied { version: self.sync }
            };
            results.push(FileOutcome {
                path: change.path.clone(),
                result,
            });
        }
        let answer = FilesAnswer {
            batch: batch.batch.clone(),
            sync_id: self.sync,
            results,
            delta: self.delta(batch.since),
        };
        self.answers.insert(batch.batch.clone(), answer.clone());
        if std::mem::take(&mut self.lose_answer) {
            return Err(unreachable());
        }
        Ok(answer)
    }

    fn load(
        &mut self,
        _drive: DriveId,
        _session: SessionId,
        _actor: Role,
        since: Option<u64>,
    ) -> Result<Load, LoadError> {
        if self.down {
            return Err(LoadError::Page {
                drive: DRIVE,
                cause: unreachable(),
            });
        }
        let delta = self.delta(since);
        Ok(Load {
            sync_id: delta.sync_id,
            files: delta
                .files
                .into_iter()
                .map(|file| {
                    (
                        file.path,
                        Loaded {
                            version: file.version,
                            content: file.content,
                        },
                    )
                })
                .collect(),
            conflicts: delta.conflicts,
            pages: 1,
        })
    }

    fn announced(&mut self) -> Result<Vec<FilesDelta>, ClientError> {
        Ok(std::mem::take(&mut self.announced))
    }
}

fn unreachable() -> ClientError {
    ClientError::Unreachable {
        url: "http://test".to_owned(),
        cause: "down".to_owned(),
    }
}

struct Fixture {
    dir: TempDir,
    watcher: Watcher<Server>,
    start: Instant,
    log: Vec<String>,
}

fn held(writable: bool) -> Held {
    Held {
        drive: DRIVE,
        dir: "mission-notes".to_owned(),
        writable,
    }
}

impl Fixture {
    fn new(server: Server) -> Self {
        Self::with(server, true)
    }

    fn with(server: Server, writable: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let watcher = Watcher::new(
            server,
            &dir.path().join(".minifactory"),
            SESSION,
            ROLE,
            vec![held(writable)],
            QUIET,
        )
        .unwrap();
        Self {
            dir,
            watcher,
            start: Instant::now(),
            log: Vec::new(),
        }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join(".minifactory")
    }

    fn drive(&self) -> PathBuf {
        self.root().join("drives/mission-notes")
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.drive().join(path)).unwrap()
    }

    fn write(&self, path: &str, content: &str) {
        let file = self.drive().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    /// One pass of the watcher, `seconds` after the start of the test.
    fn step(&mut self, seconds: u64) {
        let log = &mut self.log;
        self.watcher
            .step(self.start + Duration::from_secs(seconds), &mut |line| {
                log.push(line.to_owned());
            })
            .unwrap();
    }

    fn server(&mut self) -> &mut Server {
        self.watcher.link_mut()
    }

    fn conflicts_file(&self) -> String {
        std::fs::read_to_string(self.root().join("conflicts.md")).unwrap_or_default()
    }
}

fn exists(dir: &Path, path: &str) -> bool {
    dir.join(path).exists()
}

#[test]
fn a_file_goes_once_after_the_quiet_time_and_a_second_write_restarts_it() {
    let mut fixture = Fixture::new(Server::default());
    fixture.step(0);
    fixture.write("a.md", "one");
    fixture.step(1);
    fixture.step(3);
    assert!(
        fixture.server().sent.is_empty(),
        "sent before the quiet time"
    );
    // A second write at 3 s restarts the three seconds.
    fixture.write("a.md", "one and two");
    fixture.step(4);
    fixture.step(6);
    assert!(
        fixture.server().sent.is_empty(),
        "sent 2 s after the last write"
    );
    fixture.step(7);
    assert_eq!(fixture.server().sent.len(), 1);
    assert_eq!(
        fixture.server().sent[0].changes[0].content.as_deref(),
        Some(b"one and two".as_slice())
    );
    // Nothing changed since: nothing goes again.
    fixture.step(20);
    assert_eq!(fixture.server().sent.len(), 1);
}

#[test]
fn a_file_rewritten_between_two_passes_is_not_sent_half_written() {
    let mut fixture = Fixture::new(Server::default());
    fixture.step(0);
    fixture.write("a.md", "first half");
    fixture.step(1);
    // The agent is still writing: no pass saw this content.
    fixture.write("a.md", "first half, second half");
    fixture.step(4);
    assert!(fixture.server().sent.is_empty());
    fixture.step(7);
    assert_eq!(fixture.server().sent.len(), 1);
    assert_eq!(
        fixture.server().sent[0].changes[0].content.as_deref(),
        Some(b"first half, second half".as_slice())
    );
}

#[test]
fn a_server_change_to_a_clean_file_arrives_and_to_a_file_with_unsent_changes_does_not_overwrite_it()
{
    let mut server = Server::default();
    server.put("clean.md", "v1");
    server.put("dirty.md", "v1");
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    assert_eq!(fixture.read("clean.md"), "v1");
    assert_eq!(fixture.read("dirty.md"), "v1");
    fixture.write("dirty.md", "mine, not sent yet");
    fixture.step(1);
    let mut changes = Vec::new();
    for (path, content) in [("clean.md", "v2"), ("dirty.md", "theirs")] {
        fixture.server().put(path, content);
        changes.push(FileState {
            path: path.to_owned(),
            version: fixture.server().sync,
            content: Some(content.as_bytes().to_vec()),
            large: false,
        });
    }
    let delta = FilesDelta {
        sync_id: fixture.server().sync,
        drive: DRIVE,
        files: changes,
        conflicts: Vec::new(),
    };
    fixture.server().announced.push(delta);
    fixture.step(2);
    assert_eq!(fixture.read("clean.md"), "v2");
    assert_eq!(fixture.read("dirty.md"), "mine, not sent yet");
    // The change goes with the version it started from: the merge is the server's.
    fixture.step(5);
    let sent = &fixture.server().sent;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].changes[0].path, "dirty.md");
    assert_eq!(sent[0].changes[0].base, Some(2));
}

#[test]
fn a_conflict_is_written_to_the_conflicts_file_and_to_one_log_line() {
    let mut server = Server::default();
    server.put("plan.md", "v1");
    server.conflict.push("plan.md".to_owned());
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write("plan.md", "my plan");
    fixture.step(1);
    fixture.step(5);
    let conflicts = fixture.conflicts_file();
    assert!(conflicts.contains("plan.md"), "{conflicts}");
    assert!(
        conflicts.contains("plan.md.conflict-SES-0001"),
        "the copy is named: {conflicts}"
    );
    let lines: Vec<_> = fixture
        .log
        .iter()
        .filter(|line| line.contains("conflict"))
        .collect();
    assert_eq!(lines.len(), 1, "{:?}", fixture.log);
    // The server's file is what the agent now has under the name, the copy has its text.
    assert_eq!(fixture.read("plan.md"), "v1");
    assert_eq!(fixture.read("plan.md.conflict-SES-0001"), "my plan");
    // A later pass does not say it again.
    fixture.step(10);
    assert_eq!(
        fixture
            .log
            .iter()
            .filter(|line| line.contains("conflict"))
            .count(),
        1
    );
}

#[test]
fn a_refused_file_is_listed_with_its_reason_and_the_rest_of_the_batch_goes() {
    let mut server = Server::default();
    server.refuse.push(".env".to_owned());
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write(".env", "TOKEN=1");
    fixture.write("ok.md", "fine");
    fixture.step(1);
    fixture.step(5);
    assert_eq!(
        fixture.server().files.get("ok.md").map(|f| f.1.clone()),
        Some(b"fine".to_vec())
    );
    let conflicts = fixture.conflicts_file();
    assert!(
        conflicts.contains(".env") && conflicts.contains("it looks like a secret"),
        "{conflicts}"
    );
    // It is not sent again while it stays as it is.
    fixture.step(20);
    assert_eq!(fixture.server().sent.len(), 1);
}

#[test]
fn with_the_server_away_a_write_waits_and_goes_in_one_batch_on_return() {
    let server = Server {
        down: true,
        ..Server::default()
    };
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write("a.md", "first");
    fixture.step(1);
    fixture.step(5);
    fixture.write("b.md", "second");
    fixture.step(6);
    fixture.step(10);
    assert!(fixture.server().sent.is_empty());
    assert_eq!(fixture.read("a.md"), "first");
    fixture.server().down = false;
    fixture.step(11);
    let sent = &fixture.server().sent;
    assert_eq!(sent.len(), 1, "{sent:?}");
    let paths: Vec<_> = sent[0].changes.iter().map(|c| c.path.as_str()).collect();
    assert_eq!(paths, ["a.md", "b.md"]);
}

#[test]
fn a_batch_whose_answer_was_lost_is_sent_again_with_the_same_id_and_written_once() {
    let mut fixture = Fixture::new(Server::default());
    fixture.step(0);
    fixture.write("a.md", "first");
    fixture.step(1);
    fixture.server().lose_answer = true;
    fixture.step(5);
    fixture.step(6);
    let server = fixture.server();
    assert_eq!(server.calls.len(), 2, "{:?}", server.calls);
    assert_eq!(server.calls[0], server.calls[1]);
    assert_eq!(server.sent.len(), 1);
    // The file is in sync: nothing goes again.
    fixture.step(30);
    assert_eq!(fixture.server().calls.len(), 2);
}

#[test]
fn a_restart_keeps_the_changes_not_sent_and_does_not_overwrite_them() {
    let mut server = Server::default();
    server.put("a.md", "v1");
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write("a.md", "edited offline");
    drop(fixture.watcher);
    let mut server = Server::default();
    server.put("a.md", "v1");
    server.put("a.md", "v2 from someone else");
    let watcher = Watcher::new(
        server,
        &fixture.dir.path().join(".minifactory"),
        SESSION,
        ROLE,
        vec![held(true)],
        QUIET,
    )
    .unwrap();
    fixture.watcher = watcher;
    fixture.step(0);
    assert_eq!(fixture.read("a.md"), "edited offline");
}

#[test]
fn a_drive_the_role_cannot_write_is_read_only_and_its_files_are_never_sent() {
    let mut server = Server::default();
    server.put("a.md", "v1");
    let mut fixture = Fixture::with(server, false);
    fixture.step(0);
    assert!(
        std::fs::metadata(fixture.drive().join("a.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
    fixture.server().put("a.md", "v2");
    let delta = fixture.server().delta(Some(1));
    fixture.server().announced.push(delta);
    fixture.step(1);
    assert_eq!(fixture.read("a.md"), "v2");
    assert!(!exists(&fixture.drive(), "b.md"));
    assert!(
        fixture
            .server()
            .sent
            .iter()
            .all(|batch| batch.changes.is_empty())
    );
}

#[test]
fn a_batch_the_server_refuses_whole_is_listed_and_does_not_hold_back_the_drive() {
    let mut fixture = Fixture::new(Server::default());
    fixture.step(0);
    fixture.server().refuse_batches = true;
    fixture.write("a.md", "one");
    fixture.step(1);
    fixture.step(5);
    assert!(fixture.conflicts_file().contains("a.md"));
    let before = fixture.log.len();
    fixture.step(6);
    fixture.step(7);
    // Not sent again while it stays as it is; the next file goes.
    assert_eq!(fixture.log.len(), before);
    fixture.server().refuse_batches = false;
    fixture.write("b.md", "two");
    fixture.step(8);
    fixture.step(12);
    assert!(fixture.server().files.contains_key("b.md"));
    assert!(!fixture.server().files.contains_key("a.md"));
}

impl Fixture {
    fn at(&self, seconds: u64) -> Instant {
        self.start + Duration::from_secs(seconds)
    }
}

#[test]
fn a_changed_file_is_unsynced_until_it_has_gone_and_a_refused_one_stays() {
    let mut server = Server::default();
    server.refuse.push(".env".to_owned());
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    assert!(fixture.watcher.unsynced(fixture.at(0)).is_empty());
    fixture.write("a.md", "one");
    fixture.write(".env", "TOKEN=1");
    assert_eq!(
        fixture.watcher.unsynced(fixture.at(1)),
        ["drives/mission-notes/.env", "drives/mission-notes/a.md"]
    );
    fixture.step(5);
    assert_eq!(
        fixture.watcher.unsynced(fixture.at(6)),
        ["drives/mission-notes/.env"]
    );
}

#[test]
fn a_file_waiting_for_the_server_is_unsynced() {
    let server = Server {
        down: true,
        ..Server::default()
    };
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write("a.md", "one");
    fixture.step(5);
    assert_eq!(
        fixture.watcher.unsynced(fixture.at(6)),
        ["drives/mission-notes/a.md"]
    );
}

#[test]
fn a_drive_the_role_cannot_write_holds_nothing_unsynced() {
    let mut fixture = Fixture::with(Server::default(), false);
    fixture.step(0);
    fixture.write("a.md", "one");
    assert!(fixture.watcher.unsynced(fixture.at(1)).is_empty());
}

#[test]
fn a_conflict_copy_is_listed_until_it_is_removed_and_the_removal_is_synced() {
    let mut server = Server::default();
    server.put("plan.md", "v1");
    server.conflict.push("plan.md".to_owned());
    let mut fixture = Fixture::new(server);
    fixture.step(0);
    fixture.write("plan.md", "my plan");
    fixture.step(1);
    fixture.step(5);
    let copy = "drives/mission-notes/plan.md.conflict-SES-0001";
    assert_eq!(fixture.watcher.conflicts(fixture.at(6)), [copy]);
    std::fs::remove_file(fixture.drive().join("plan.md.conflict-SES-0001")).unwrap();
    assert!(fixture.watcher.conflicts(fixture.at(7)).is_empty());
    fixture.step(8);
    fixture.step(12);
    assert!(fixture.watcher.unsynced(fixture.at(13)).is_empty());
}

fn drive(id: u32, scope: minifactory_model::drive::Scope) -> Drive {
    Drive::new(
        DriveId::new(id),
        format!("d{id}"),
        scope,
        minifactory_model::drive::Layout::Imposed,
    )
}

#[test]
fn a_job_holds_only_the_drives_of_its_mission() {
    use minifactory_model::drive::Scope;
    let drives = vec![
        drive(1, Scope::Project),
        drive(2, Scope::Mission),
        drive(3, Scope::Mission),
    ];
    let mut mission = minifactory_model::Mission::new(minifactory_model::MissionId::new(7), "m");
    mission.drive = Some(DriveId::new(2));
    let kept: Vec<DriveId> = within(drives.clone(), Some(&mission))
        .iter()
        .map(|drive| drive.id)
        .collect();
    assert_eq!(kept, vec![DriveId::new(2)]);
    // Without a mission, as for a human at a terminal, every drive stays.
    assert_eq!(within(drives, None).len(), 3);
}
