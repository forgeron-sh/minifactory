//! MIS-0077: `minifactory note` writes the six note types and moves their status
//! (DEC-0046), from an agent session or as the human, under the store lock.

use std::path::Path;

use minifactory_model::alert::{Alert, AlertEvent};
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::note::{NoteLink, NoteScope};
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{AlertId, EntityId, MissionId, Role, SessionId};
use minifactory_store::{Record, Store};

use crate::common::*;
use crate::questions::{now, session};

const SESSION_VAR: &str = "MINIFACTORY_SESSION";

/// The five actors of a move: the human, then the four agent roles.
const ACTORS: [(&str, Option<Role>); 5] = [
    ("human", None),
    ("author", Some(Role::Author)),
    ("coder", Some(Role::Coder)),
    ("reviewer", Some(Role::Reviewer)),
    ("fixer", Some(Role::Fixer)),
];

const AGENTS: [(&str, Role); 4] = [
    ("author", Role::Author),
    ("coder", Role::Coder),
    ("reviewer", Role::Reviewer),
    ("fixer", Role::Fixer),
];

/// One of the six types: its word, its prefix, its first status, the property options
/// it requires, and the subcommands that move it.
struct Type {
    word: &'static str,
    prefix: &'static str,
    first: &'static str,
    props: &'static [&'static str],
    moves: &'static [&'static str],
}

const TYPES: [Type; 6] = [
    Type {
        word: "debt",
        prefix: "DBT",
        first: "open",
        props: &["--priority", "high", "--effort", "S"],
        moves: &["claim", "fix", "obsolete", "move-to-project"],
    },
    Type {
        word: "defect",
        prefix: "DEF",
        first: "open",
        props: &[
            "--severity",
            "high",
            "--effort",
            "M",
            "--evidence",
            "reproduced",
            "--actor",
            "normal use",
        ],
        moves: &["claim", "fix", "obsolete", "move-to-project"],
    },
    Type {
        word: "risk",
        prefix: "RSK",
        first: "open",
        props: &["--severity", "medium", "--actor", "crafted"],
        moves: &["mitigate", "accept", "obsolete", "move-to-project"],
    },
    Type {
        word: "note",
        prefix: "NTE",
        first: "open",
        props: &[],
        moves: &["archive", "move-to-project"],
    },
    Type {
        word: "trap",
        prefix: "TRP",
        first: "active",
        props: &[],
        moves: &["obsolete", "move-to-project"],
    },
    Type {
        word: "alert",
        prefix: "ALR",
        first: "raised",
        props: &["--level", "warning"],
        moves: &["acknowledge", "close", "move-to-project"],
    },
];

/// Every property option, to find the foreign ones of a type.
const PROPERTY_OPTIONS: [(&str, &str); 6] = [
    ("--priority", "high"),
    ("--effort", "S"),
    ("--severity", "high"),
    ("--evidence", "reproduced"),
    ("--actor", "normal use"),
    ("--level", "warning"),
];

const MOVES: [&str; 9] = [
    "claim",
    "fix",
    "mitigate",
    "obsolete",
    "archive",
    "move-to-project",
    "accept",
    "acknowledge",
    "close",
];

/// The binary with an optional role marker and session: neither is inherited.
fn with(dir: &Path, role: Option<&str>, session: Option<&str>, args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    command.env_remove(SESSION_VAR);
    if let Some(role) = role {
        command.env("MINIFACTORY_ROLE", role);
    }
    if let Some(session) = session {
        command.env(SESSION_VAR, session);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// MIS-0001 with MIL-0001, MIS-0002, and the drive DRV-0001 the links name.
fn seeded() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    mission(&store, "First", 1);
    mission(&store, "Second", 1);
    step(
        &repo.path,
        &[
            "drive",
            "create",
            "--name",
            "notes",
            "--scope",
            "shared",
            "--lifetime",
            "permanent",
            "--layout",
            "free",
        ],
    );
    repo
}

/// The arguments of `note write` for `kind` at `scope`, with its own properties.
fn write_args<'a>(kind: &'a Type, scope: &'a str, title: &'a str) -> Vec<&'a str> {
    let mut args = vec![
        "note", "write", kind.word, "--title", title, "--scope", scope,
    ];
    args.extend_from_slice(kind.props);
    if kind.word == "alert" {
        args.extend(["--link", "MIS-0001"]);
    }
    args
}

/// A note of `kind` written by the human at MIS-0001, which must succeed. Its identifier.
fn fresh(repo: &Repo, kind: &Type) -> String {
    let run = with(
        &repo.path,
        None,
        None,
        &write_args(kind, "MIS-0001", "A note"),
    );
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

/// What a note's JSON holds and the store reads, for any type: its status word.
fn status_of(repo: &Repo, id: &str) -> String {
    let store = repo.store();
    let entity: EntityId = id.parse().unwrap();
    match entity {
        EntityId::Debt(id) => store
            .read::<Debt>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        EntityId::Defect(id) => store
            .read::<Defect>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        EntityId::Risk(id) => store
            .read::<Risk>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        EntityId::Note(id) => store
            .read::<Note>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        EntityId::Trap(id) => store
            .read::<Trap>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        EntityId::Alert(id) => store
            .read::<Alert>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .status
            .to_string(),
        other => panic!("{other} is no note"),
    }
}

fn scope_of(repo: &Repo, id: &str) -> NoteScope {
    let store = repo.store();
    match id.parse::<EntityId>().unwrap() {
        EntityId::Debt(id) => store.read::<Debt>(id).unwrap().unwrap().snapshot.base.scope,
        EntityId::Defect(id) => {
            store
                .read::<Defect>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .scope
        }
        EntityId::Risk(id) => store.read::<Risk>(id).unwrap().unwrap().snapshot.base.scope,
        EntityId::Note(id) => store.read::<Note>(id).unwrap().unwrap().snapshot.base.scope,
        EntityId::Trap(id) => store.read::<Trap>(id).unwrap().unwrap().snapshot.base.scope,
        EntityId::Alert(id) => {
            store
                .read::<Alert>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .scope
        }
        other => panic!("{other} is no note"),
    }
}

fn author_of(repo: &Repo, id: &str) -> (Role, Option<SessionId>) {
    let store = repo.store();
    let author = match id.parse::<EntityId>().unwrap() {
        EntityId::Debt(id) => {
            store
                .read::<Debt>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        EntityId::Defect(id) => {
            store
                .read::<Defect>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        EntityId::Risk(id) => {
            store
                .read::<Risk>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        EntityId::Note(id) => {
            store
                .read::<Note>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        EntityId::Trap(id) => {
            store
                .read::<Trap>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        EntityId::Alert(id) => {
            store
                .read::<Alert>(id)
                .unwrap()
                .unwrap()
                .snapshot
                .base
                .author
        }
        other => panic!("{other} is no note"),
    };
    (author.role, author.session)
}

fn links_of(repo: &Repo, id: &str) -> Vec<NoteLink> {
    let store = repo.store();
    match id.parse::<EntityId>().unwrap() {
        EntityId::Debt(id) => store.read::<Debt>(id).unwrap().unwrap().snapshot.base.links,
        other => panic!("{other} is not read for its links here"),
    }
}

/// A command that must exit with `code` with one line, writing nothing.
fn fails(
    repo: &Repo,
    code: i32,
    role: Option<&str>,
    session: Option<&str>,
    args: &[&str],
) -> String {
    let before = state_of(&repo.path);
    let run = with(&repo.path, role, session, args);
    let line = run.assert_one_line_with_code(code).to_owned();
    assert_eq!(state_of(&repo.path), before, "{role:?} {args:?} wrote");
    line
}

// Milestone 2: writing.

#[test]
fn the_human_writes_each_type_at_the_project_and_at_a_mission() {
    let repo = seeded();
    for kind in &TYPES {
        for (number, scope) in [(1, "project"), (2, "MIS-0002")] {
            let mut args = write_args(kind, scope, "Keep the lock short");
            args.extend(["--body", "Held for the whole command."]);
            // A link of each of the three forms.
            args.extend([
                "--link",
                "MIL-0001",
                "--link",
                "DRV-0001:findings/a.md",
                "--link",
                "src/lib.rs@abcdef1",
            ]);
            let run = with(&repo.path, None, None, &args);
            assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
            let id = format!("{}-{number:04}", kind.prefix);
            assert_eq!(
                run.stdout.trim_end(),
                format!(
                    "{} {id} {} {scope} Keep the lock short",
                    kind.word, kind.first
                )
            );
            assert_eq!(status_of(&repo, &id), kind.first);
            assert_eq!(
                author_of(&repo, &id),
                (Role::Human(minifactory_model::HumanForm::Terminal), None)
            );
        }
    }
    // The links of a debt, as given.
    let links = links_of(&repo, "DBT-0001");
    assert_eq!(links.len(), 3, "{links:?}");
    assert!(matches!(links[0], NoteLink::Entity(EntityId::Milestone(_))));
    assert!(matches!(links[1], NoteLink::Drive { .. }));
    assert!(
        matches!(&links[2], NoteLink::Code { path, commit } if path == "src/lib.rs" && commit == "abcdef1")
    );
    // The project scope and the mission scope are kept.
    assert_eq!(scope_of(&repo, "DBT-0001"), NoteScope::Project);
    assert_eq!(
        scope_of(&repo, "DBT-0002"),
        NoteScope::Mission(MissionId::new(2))
    );
}

#[test]
fn json_holds_the_six_fields_and_the_next_write_gets_the_next_identifier() {
    let repo = seeded();
    for kind in &TYPES {
        let mut args = write_args(kind, "MIS-0001", "One");
        args.push("--json");
        let first = with(&repo.path, None, None, &args);
        assert_eq!(first.code, 0, "{}", first.stderr);
        let value = first.json();
        assert_eq!(value["id"], format!("{}-0001", kind.prefix));
        assert_eq!(value["type"], kind.word);
        assert_eq!(value["status"], kind.first);
        assert_eq!(value["scope"], "MIS-0001");
        assert_eq!(value["author"], "human");
        assert!(value["session"].is_null(), "{value}");
        assert_eq!(value.as_object().unwrap().len(), 6, "{value}");
        let second = with(&repo.path, None, None, &write_args(kind, "project", "Two"));
        assert_eq!(second.code, 0, "{}", second.stderr);
        assert!(
            second
                .stdout
                .starts_with(&format!("{} {}-0002 ", kind.word, kind.prefix)),
            "{}",
            second.stdout
        );
    }
}

#[test]
fn an_agent_writes_from_its_session_at_its_mission() {
    let repo = seeded();
    let store = repo.store();
    for (marker, role) in AGENTS {
        let id = session(&store, MissionId::new(2), role, &[]);
        for kind in &TYPES {
            let args = write_args(kind, "MIS-0002", "From a session");
            let run = with(&repo.path, Some(marker), Some(&id.to_string()), &args);
            assert_eq!(run.code, 0, "{marker} {args:?}: {}", run.stderr);
            let note = run.stdout.split_whitespace().nth(1).unwrap().to_owned();
            assert_eq!(author_of(&repo, &note), (role, Some(id)), "{note}");
            assert_eq!(
                scope_of(&repo, &note),
                NoteScope::Mission(MissionId::new(2))
            );
        }
    }
    // The JSON names the role and the session.
    let id = session(&store, MissionId::new(2), Role::Coder, &[]);
    let mut args = write_args(&TYPES[3], "MIS-0002", "Json");
    args.push("--json");
    let run = with(&repo.path, Some("coder"), Some(&id.to_string()), &args);
    let value = run.json();
    assert_eq!(value["author"], "coder");
    assert_eq!(value["session"], id.to_string());
}

#[test]
fn an_agent_is_refused_another_mission_and_the_project_unless_a_reviewer() {
    let repo = seeded();
    let store = repo.store();
    for (marker, role) in AGENTS {
        let id = session(&store, MissionId::new(2), role, &[]).to_string();
        for kind in &TYPES {
            let other = write_args(kind, "MIS-0001", "Elsewhere");
            let line = fails(&repo, 3, Some(marker), Some(&id), &other);
            assert!(line.contains("MIS-0001"), "{line}");
            let project = write_args(kind, "project", "Everywhere");
            if role == Role::Reviewer {
                let run = with(&repo.path, Some(marker), Some(&id), &project);
                assert_eq!(run.code, 0, "{}", run.stderr);
            } else {
                let line = fails(&repo, 3, Some(marker), Some(&id), &project);
                assert!(line.contains("project"), "{line}");
            }
        }
    }
}

#[test]
fn an_agent_without_a_live_session_of_its_role_is_refused_as_question_ask_is() {
    let repo = seeded();
    let store = repo.store();
    let ended = session(
        &store,
        MissionId::new(2),
        Role::Coder,
        &[minifactory_model::SessionEvent::Ended {
            at: at(now()),
            how: minifactory_model::Ending::Exited { code: 0 },
        }],
    );
    let coder = session(&store, MissionId::new(2), Role::Coder, &[]);
    let args = write_args(&TYPES[3], "MIS-0002", "Nobody");
    let line = fails(&repo, 1, Some("coder"), None, &args);
    assert!(
        line.contains(SESSION_VAR) && line.contains("not set"),
        "{line}"
    );
    for malformed in ["SES-1", "MIS-0001", "", "ses-0001"] {
        let line = fails(&repo, 1, Some("coder"), Some(malformed), &args);
        assert!(line.contains(SESSION_VAR), "{malformed:?}: {line}");
    }
    let line = fails(&repo, 1, Some("coder"), Some("SES-0099"), &args);
    assert!(line.contains("does not exist"), "{line}");
    let line = fails(&repo, 1, Some("coder"), Some(&ended.to_string()), &args);
    assert!(line.contains("has ended"), "{line}");
    let line = fails(&repo, 3, Some("reviewer"), Some(&coder.to_string()), &args);
    assert!(line.contains("coder"), "{line}");
    // The words are those of a note, not of a question.
    let line = fails(&repo, 1, Some("coder"), None, &args);
    assert!(!line.contains("question"), "{line}");
}

#[test]
fn a_command_line_that_makes_no_sense_is_a_usage_error() {
    let repo = seeded();
    let usage = |args: &[&str]| {
        let before = state_of(&repo.path);
        let run = with(&repo.path, None, None, args);
        run.assert_usage_error();
        assert_eq!(state_of(&repo.path), before, "{args:?} wrote");
    };
    for word in ["question", "Debt", "notes"] {
        usage(&["note", "write", word, "--title", "T", "--scope", "project"]);
    }
    for kind in &TYPES {
        // Each required property missing.
        for pair in kind.props.chunks(2) {
            let mut args = write_args(kind, "project", "T");
            let position = args.iter().position(|arg| *arg == pair[0]).unwrap();
            args.drain(position..position + 2);
            usage(&args);
        }
        // Each property option the type does not have.
        for (option, value) in PROPERTY_OPTIONS {
            if !kind.props.contains(&option) {
                let mut args = write_args(kind, "project", "T");
                args.extend([option, value]);
                usage(&args);
            }
        }
        // An unknown value for each property it has.
        for pair in kind.props.chunks(2) {
            let mut args = write_args(kind, "project", "T");
            let position = args.iter().position(|arg| *arg == pair[0]).unwrap();
            args[position + 1] = "huge";
            usage(&args);
        }
        // A link of none of the three forms, and a scope of none.
        for link in ["nonsense", "a:b", ""] {
            let mut args = write_args(kind, "project", "T");
            args.extend(["--link", link]);
            usage(&args);
        }
        usage(&write_args(kind, "elsewhere", "T"));
    }
    let mut args = write_args(&TYPES[0], "project", "T");
    args.extend(["--priority", "huge"]);
    // A duplicate option is clap's own refusal, still a usage error.
    usage(&args);
    let mut args = write_args(&TYPES[1], "project", "T");
    let position = args.iter().position(|arg| *arg == "reproduced").unwrap();
    args[position] = "read-only";
    usage(&args);
}

#[test]
fn a_write_the_model_or_the_clone_refuses_fails_and_moves_no_counter() {
    let repo = seeded();
    let cases: [(Vec<&str>, &str); 5] = [
        (vec!["--title", " "], "blank"),
        (vec!["--link", "MIS-0099"], "MIS-0099"),
        (vec!["--link", "DRV-0099:a.md"], "DRV-0099"),
        (vec!["--scope", "MIS-0099"], "MIS-0099"),
        (vec!["--scope", "initiative"], "DEC-0048"),
    ];
    for kind in &TYPES {
        for (extra, expected) in &cases {
            let mut args = write_args(kind, "project", "T");
            // Later options win: replace the title and the scope, or add the link.
            if extra[0] == "--title" || extra[0] == "--scope" {
                let position = args.iter().position(|arg| *arg == extra[0]).unwrap();
                args[position + 1] = extra[1];
            } else {
                args.extend(extra.iter().copied());
            }
            let line = fails(&repo, 1, None, None, &args);
            assert!(line.contains(expected), "{args:?}: {line}");
        }
    }
    // An alert with no entity link.
    let line = fails(
        &repo,
        1,
        None,
        None,
        &[
            "note", "write", "alert", "--title", "T", "--scope", "project", "--level", "warning",
        ],
    );
    assert!(line.contains("link"), "{line}");
    // Nothing was allocated by any of them: the first note is still number 1.
    let run = with(
        &repo.path,
        None,
        None,
        &write_args(&TYPES[0], "project", "T"),
    );
    assert!(run.stdout.contains("DBT-0001"), "{}", run.stdout);
}

// Milestones 3 and 4: the moves.

/// The arguments of the subcommand `name` on `id`.
fn move_args(name: &str, id: &str) -> Vec<String> {
    let mut args = vec!["note".to_owned(), name.to_owned(), id.to_owned()];
    match name {
        "claim" => args.extend(["--link".to_owned(), "MIL-0001".to_owned()]),
        "obsolete" => args.push("not needed".to_owned()),
        _ => {}
    }
    args
}

fn refs_of(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// The roles of the model that may run `name`: `None` is the human.
fn allowed(name: &str, actor: &str) -> bool {
    match name {
        "claim" => matches!(actor, "coder" | "fixer"),
        "accept" | "acknowledge" | "close" => actor == "human",
        _ => matches!(actor, "human" | "reviewer"),
    }
}

/// The status a successful `name` leaves, for the types that have it.
fn after(name: &str) -> Option<&'static str> {
    match name {
        "claim" | "move-to-project" => None,
        "fix" => Some("fixed"),
        "mitigate" => Some("mitigated"),
        "obsolete" => Some("obsolete"),
        "archive" => Some("archived"),
        "accept" => Some("accepted"),
        "acknowledge" => Some("acknowledged"),
        "close" => Some("closed"),
        other => panic!("{other}"),
    }
}

/// A note of `kind` in the state `name` needs: an alert is acknowledged first for `close`.
fn ready(repo: &Repo, kind: &Type, name: &str) -> String {
    let id = fresh(repo, kind);
    if name == "close" {
        step(&repo.path, &["note", "acknowledge", &id]);
    }
    id
}

#[test]
fn each_move_is_accepted_on_each_type_that_has_it_and_follows_the_roles() {
    let repo = seeded();
    for kind in &TYPES {
        for name in kind.moves {
            for (actor, _) in ACTORS {
                let id = ready(&repo, kind, name);
                let args = move_args(name, &id);
                let args = refs_of(&args);
                let marker = (actor != "human").then_some(actor);
                let before = state_of(&repo.path);
                let run = with(&repo.path, marker, None, &args);
                if allowed(name, actor) {
                    assert_eq!(run.code, 0, "{actor} {args:?}: {}", run.stderr);
                    let status = after(name).map_or_else(
                        || status_of(&repo, &id),
                        |status| {
                            assert_eq!(status_of(&repo, &id), status, "{actor} {args:?}");
                            status.to_owned()
                        },
                    );
                    let scope = scope_of(&repo, &id);
                    let shown = match scope {
                        NoteScope::Project => "project".to_owned(),
                        NoteScope::Mission(mission) => mission.to_string(),
                        NoteScope::Initiative => panic!("initiative"),
                    };
                    let first = run.stdout.lines().next().unwrap();
                    assert!(
                        first.starts_with(&format!("{} {id} {status} {shown} ", kind.word)),
                        "{actor} {args:?}: {first}"
                    );
                    if *name == "move-to-project" {
                        assert_eq!(scope, NoteScope::Project, "{args:?}");
                    }
                } else {
                    run.assert_one_line_refusal();
                    assert_eq!(state_of(&repo.path), before, "{actor} {args:?} wrote");
                }
            }
        }
    }
}

#[test]
fn a_move_prints_its_json() {
    let repo = seeded();
    let id = fresh(&repo, &TYPES[0]);
    let run = with(
        &repo.path,
        Some("reviewer"),
        None,
        &["note", "fix", &id, "--json"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["id"], id);
    assert_eq!(value["type"], "debt");
    assert_eq!(value["status"], "fixed");
    assert_eq!(value["scope"], "MIS-0001");
    assert_eq!(value["author"], "human");
    assert!(value["session"].is_null());
}

#[test]
fn a_move_a_type_does_not_have_is_refused_naming_what_it_takes() {
    let repo = seeded();
    for kind in &TYPES {
        let id = fresh(&repo, kind);
        for name in MOVES {
            if kind.moves.contains(&name) {
                continue;
            }
            let args = move_args(name, &id);
            let args = refs_of(&args);
            // The coder claims; every other move is tried by the human.
            let marker = (name == "claim").then_some("coder");
            let line = fails(&repo, 1, marker, None, &args);
            assert!(line.contains(&id), "{args:?}: {line}");
            for takes in kind.moves {
                assert!(line.contains(takes), "{args:?}: {line}");
            }
        }
    }
}

#[test]
fn a_move_refuses_what_is_not_a_note() {
    let repo = seeded();
    fresh(&repo, &TYPES[0]);
    for name in ["fix", "move-to-project", "mitigate", "archive"] {
        for id in [
            "MIS-0001", "MIL-0001", "DRV-0001", "QST-0001", "hello", "DBT-0099", "RSK-0001",
        ] {
            let args = move_args(name, id);
            let args = refs_of(&args);
            let line = fails(&repo, 1, Some("reviewer"), None, &args);
            assert!(!line.is_empty(), "{args:?}");
        }
    }
}

#[test]
fn claim_refuses_a_link_the_model_refuses() {
    let repo = seeded();
    for kind in [&TYPES[0], &TYPES[1]] {
        let id = fresh(&repo, kind);
        for link in ["DRV-0001:findings/a.md", "DEC-0001"] {
            let line = fails(
                &repo,
                1,
                Some("coder"),
                None,
                &["note", "claim", &id, "--link", link],
            );
            assert!(line.contains(link) || line.contains("claim"), "{line}");
        }
        // A link of none of the three forms is a usage error.
        let before = state_of(&repo.path);
        with(
            &repo.path,
            Some("coder"),
            None,
            &["note", "claim", &id, "--link", "nonsense"],
        )
        .assert_usage_error();
        assert_eq!(state_of(&repo.path), before);
        // A code link and a milestone are claims.
        step_as(
            &repo.path,
            "coder",
            &["note", "claim", &id, "--link", "src/lib.rs@abcdef1"],
        );
        step_as(
            &repo.path,
            "fixer",
            &["note", "claim", &id, "--link", "MIL-0001"],
        );
        assert_eq!(status_of(&repo, &id), "open");
    }
    // A link that names nothing in this clone.
    let id = fresh(&repo, &TYPES[0]);
    fails(
        &repo,
        1,
        Some("coder"),
        None,
        &["note", "claim", &id, "--link", "MIL-0099"],
    );
}

#[test]
fn a_move_on_a_note_already_past_it_is_refused() {
    let repo = seeded();
    for kind in [&TYPES[0], &TYPES[1]] {
        let id = fresh(&repo, kind);
        step_as(&repo.path, "reviewer", &["note", "fix", &id]);
        for (marker, name) in [
            ("reviewer", "fix"),
            ("reviewer", "obsolete"),
            ("coder", "claim"),
        ] {
            let args = move_args(name, &id);
            fails(&repo, 1, Some(marker), None, &refs_of(&args));
        }
    }
    let risk = fresh(&repo, &TYPES[2]);
    step_as(&repo.path, "reviewer", &["note", "mitigate", &risk]);
    fails(
        &repo,
        1,
        Some("reviewer"),
        None,
        &["note", "mitigate", &risk],
    );
    fails(&repo, 1, None, None, &["note", "accept", &risk]);
    let note = fresh(&repo, &TYPES[3]);
    // Not `step_as`: a line that starts with "note " is one `assert_one_line` skips.
    let run = with(
        &repo.path,
        Some("reviewer"),
        None,
        &["note", "archive", &note],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    fails(
        &repo,
        1,
        Some("reviewer"),
        None,
        &["note", "archive", &note],
    );
    let trap = fresh(&repo, &TYPES[4]);
    step_as(&repo.path, "reviewer", &["note", "obsolete", &trap, "gone"]);
    fails(
        &repo,
        1,
        Some("reviewer"),
        None,
        &["note", "obsolete", &trap, "gone"],
    );
    // The project scope: a note written there, and one moved there.
    for kind in &TYPES {
        let id = fresh(&repo, kind);
        let run = with(
            &repo.path,
            Some("reviewer"),
            None,
            &["note", "move-to-project", &id],
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        fails(
            &repo,
            1,
            Some("reviewer"),
            None,
            &["note", "move-to-project", &id],
        );
    }
    let project = with(
        &repo.path,
        None,
        None,
        &write_args(&TYPES[3], "project", "Here"),
    );
    let id = project.stdout.split_whitespace().nth(1).unwrap().to_owned();
    fails(&repo, 1, None, None, &["note", "move-to-project", &id]);
}

#[test]
fn a_blank_reason_is_refused_and_writes_nothing() {
    let repo = seeded();
    let id = fresh(&repo, &TYPES[4]);
    fails(
        &repo,
        1,
        Some("reviewer"),
        None,
        &["note", "obsolete", &id, " "],
    );
    assert_eq!(status_of(&repo, &id), "active");
}

#[test]
fn a_gate_is_refused_to_each_agent_role_before_the_store_is_read() {
    let repo = seeded();
    let risk = fresh(&repo, &TYPES[2]);
    let alert = fresh(&repo, &TYPES[5]);
    for (gate, existing) in [
        ("accept", &risk),
        ("acknowledge", &alert),
        ("close", &alert),
    ] {
        for (marker, _) in AGENTS {
            for id in [existing.as_str(), "RSK-0099", "nothing", "MIS-0001"] {
                let line = fails(&repo, 3, Some(marker), None, &["note", gate, id]);
                assert!(line.contains(&format!("note {gate}")), "{line}");
                assert!(line.contains("DEC-0010"), "{line}");
            }
        }
    }
    // Outside a repository there is no store to open: the refusal comes first.
    let outside = repo.outside();
    let run = with(
        &outside,
        Some("coder"),
        None,
        &["note", "accept", "RSK-0001"],
    );
    run.assert_one_line_refusal();
}

#[test]
fn the_human_passes_each_gate() {
    let repo = seeded();
    let risk = fresh(&repo, &TYPES[2]);
    let run = step(&repo.path, &["note", "accept", &risk]);
    assert!(
        run.stdout
            .starts_with(&format!("risk {risk} accepted MIS-0001 ")),
        "{}",
        run.stdout
    );
    assert_eq!(status_of(&repo, &risk), "accepted");
    let alert = fresh(&repo, &TYPES[5]);
    // A raised alert cannot be closed.
    fails(&repo, 1, None, None, &["note", "close", &alert]);
    assert_eq!(status_of(&repo, &alert), "raised");
    step(&repo.path, &["note", "acknowledge", &alert]);
    assert_eq!(status_of(&repo, &alert), "acknowledged");
    step(&repo.path, &["note", "close", &alert]);
    assert_eq!(status_of(&repo, &alert), "closed");
    fails(&repo, 1, None, None, &["note", "close", &alert]);
    fails(&repo, 1, None, None, &["note", "acknowledge", &alert]);
}

#[test]
fn a_close_dated_before_the_acknowledgment_is_refused() {
    let repo = seeded();
    let id = fresh(&repo, &TYPES[5]);
    let store = repo.store();
    let alert_id: AlertId = id.parse().unwrap();
    let head = store.head(alert_id).unwrap();
    store
        .append::<Alert>(
            alert_id,
            head,
            &Record::Event(AlertEvent::Acknowledged {
                by: Role::Human(minifactory_model::HumanForm::Terminal),
                at: at(now() + 10_000),
            }),
            HUMAN_ACTOR,
        )
        .unwrap();
    let line = fails(&repo, 1, None, None, &["note", "close", &id]);
    assert!(line.contains("before"), "{line}");
}

#[test]
fn a_gate_with_an_authority_ends_with_what_sends_it() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    let store = Store::open(&pair.a).unwrap();
    mission(&store, "First", 1);
    let risk = with(
        &pair.a,
        None,
        None,
        &[
            "note",
            "write",
            "risk",
            "--title",
            "R",
            "--scope",
            "project",
            "--severity",
            "low",
            "--actor",
            "crafted",
        ],
    );
    assert_eq!(risk.code, 0, "{}", risk.stderr);
    let run = step(&pair.a, &["note", "accept", "RSK-0001"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{}", run.stdout);
    assert_eq!(lines[1], "unsent origin");
    assert_eq!(lines[2], "next minifactory sync");
    let json = with(
        &pair.a,
        None,
        None,
        &[
            "note", "write", "alert", "--title", "A", "--scope", "project", "--level", "critical",
            "--link", "MIS-0001",
        ],
    );
    assert_eq!(json.code, 0, "{}", json.stderr);
    let run = step(&pair.a, &["note", "acknowledge", "ALR-0001", "--json"]);
    assert_eq!(run.json()["sent"], false);
}

#[test]
fn a_move_waits_for_no_session_and_reads_no_session_variable() {
    let repo = seeded();
    let id = fresh(&repo, &TYPES[0]);
    // A malformed session variable is ignored by a move: only a write reads it.
    let run = with(
        &repo.path,
        Some("reviewer"),
        Some("garbage"),
        &["note", "fix", &id],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
}
