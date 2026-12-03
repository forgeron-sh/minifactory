//! MIS-0077: `minifactory note` writes the six note types and moves their status
//! (DEC-0046), from an agent session or as the human, under the store lock.

use std::path::Path;

use minifactory_model::alert::{Alert, AlertEvent};
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::note::{
    Actor as NoteActor, Effort, Evidence, Level, NoteAuthor, NoteLink, NoteScope, Priority,
    Severity,
};
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    AlertId, DebtId, DefectId, EntityId, MissionId, NoteId, RiskId, Role, SessionId,
};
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
            "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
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
    let args = write_args(&TYPES[3], "MIS-0002", "Nobody");
    for (index, (marker, role)) in AGENTS.iter().enumerate() {
        let ended = session(
            &store,
            MissionId::new(2),
            *role,
            &[minifactory_model::SessionEvent::Ended {
                at: at(now()),
                how: minifactory_model::Ending::Exited { code: 0 },
            }],
        );
        let live = session(&store, MissionId::new(2), *role, &[]);
        let line = fails(&repo, 1, Some(marker), None, &args);
        assert!(
            line.contains(SESSION_VAR) && line.contains("not set"),
            "{marker}: {line}"
        );
        for malformed in ["SES-1", "MIS-0001", "", "ses-0001"] {
            let line = fails(&repo, 1, Some(marker), Some(malformed), &args);
            assert!(line.contains(SESSION_VAR), "{marker} {malformed:?}: {line}");
        }
        let line = fails(&repo, 1, Some(marker), Some("SES-0099"), &args);
        assert!(line.contains("does not exist"), "{marker}: {line}");
        let line = fails(&repo, 1, Some(marker), Some(&ended.to_string()), &args);
        assert!(line.contains("has ended"), "{marker}: {line}");
        // A live session of another role: the next role of the list holds the marker.
        let (other, _) = AGENTS[(index + 1) % AGENTS.len()];
        let line = fails(&repo, 3, Some(other), Some(&live.to_string()), &args);
        assert!(
            line.contains(marker),
            "{marker} session, {other} marker: {line}"
        );
        // The words are those of a note, not of a question.
        let line = fails(&repo, 1, Some(marker), None, &args);
        assert!(!line.contains("question"), "{marker}: {line}");
    }
}

#[test]
fn a_title_holding_a_unicode_line_separator_is_refused_for_each_type_and_writes_nothing() {
    let repo = seeded();
    for kind in &TYPES {
        for separator in ["\u{2028}", "\u{2029}"] {
            let title = format!("first{separator}second");
            let line = fails(&repo, 1, None, None, &write_args(kind, "MIS-0001", &title));
            assert!(
                line.contains("title"),
                "{} {separator:?}: {line}",
                kind.word
            );
            assert!(
                line.contains("control character"),
                "{} {separator:?}: {line}",
                kind.word
            );
        }
    }
}

#[test]
fn a_reason_holding_a_unicode_paragraph_separator_is_refused_and_the_debt_stays_open() {
    let repo = seeded();
    let id = fresh(&repo, &TYPES[0]);
    let line = fails(
        &repo,
        1,
        None,
        None,
        &["note", "obsolete", &id, "gone\u{2029}for good"],
    );
    assert!(line.contains("reason"), "{line}");
    assert_eq!(status_of(&repo, &id), "open");
}

#[test]
fn an_alert_with_only_a_code_link_is_refused_without_an_identifier() {
    let repo = seeded();
    let line = fails(
        &repo,
        1,
        None,
        None,
        &[
            "note",
            "write",
            "alert",
            "--scope",
            "project",
            "--title",
            "t",
            "--level",
            "critical",
            "--link",
            "src/a.rs@abcdef0",
        ],
    );
    assert!(line.contains("must link at least one entity"), "{line}");
    assert!(!line.contains("ALR-"), "{line}");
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
        // The bare word and a malformed identifier name no initiative.
        usage(&write_args(kind, "initiative", "T"));
        usage(&write_args(kind, "INI-1", "T"));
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
    let cases: [(Vec<&str>, &str); 4] = [
        (vec!["--title", " "], "blank"),
        (vec!["--link", "MIS-0099"], "MIS-0099"),
        (vec!["--link", "DRV-0099:a.md"], "DRV-0099"),
        (vec!["--scope", "MIS-0099"], "MIS-0099"),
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
                        NoteScope::Initiative(initiative) => initiative.to_string(),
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
            // A malformed identifier is a usage error (DEC-0053), the rest a refusal.
            let code = if id == "hello" { 2 } else { 1 };
            let line = fails(&repo, code, Some("reviewer"), None, &args);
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

/// One identifier of each of the fourteen kinds that names nothing in `seeded`, with the
/// fix of its kind: `list` for the eight kinds it takes, `notes --type` for the six notes.
const MISSING: [(&str, &str); 14] = [
    ("MIS-0099", "minifactory list missions"),
    ("MIL-0099", "minifactory list milestones"),
    ("FIX-0099", "minifactory list fixes"),
    ("DEC-0099", "minifactory list decisions"),
    ("DRV-0099", "minifactory list drives"),
    ("SES-0099", "minifactory list sessions"),
    ("QST-0099", "minifactory list questions"),
    ("INI-0099", "minifactory list initiatives"),
    ("DBT-0099", "minifactory notes --type debt"),
    ("DEF-0099", "minifactory notes --type defect"),
    ("RSK-0099", "minifactory notes --type risk"),
    ("NTE-0099", "minifactory notes --type note"),
    ("TRP-0099", "minifactory notes --type trap"),
    ("ALR-0099", "minifactory notes --type alert"),
];

fn names_what_is_missing(line: &str, missing: &str, fix: &str, caller: &str) {
    assert!(
        line.contains(&format!("{missing} does not exist in this repository")),
        "{caller} {missing}: {line}"
    );
    assert!(
        line.ends_with(&format!("; fix: {fix}")),
        "{caller} {missing}: {line}"
    );
}

#[test]
fn a_missing_link_names_what_is_missing_and_the_fix_of_its_kind_through_each_caller() {
    let repo = seeded();
    let debt = fresh(&repo, &TYPES[0]);
    for (missing, fix) in MISSING {
        let line = fails(
            &repo,
            1,
            None,
            None,
            &[
                "note", "write", "note", "--title", "t", "--scope", "project", "--link", missing,
            ],
        );
        names_what_is_missing(&line, missing, fix, "note write");
        let line = fails(
            &repo,
            1,
            None,
            None,
            &[
                "question", "ask", "Which?", "--scope", "project", "--link", missing,
            ],
        );
        names_what_is_missing(&line, missing, fix, "question ask");
        let line = fails(
            &repo,
            1,
            Some("coder"),
            None,
            &["note", "claim", &debt, "--link", missing],
        );
        names_what_is_missing(&line, missing, fix, "note claim");
    }
}

#[test]
fn a_missing_drive_link_keeps_its_names_line_and_names_the_drives_fix() {
    let repo = seeded();
    let debt = fresh(&repo, &TYPES[0]);
    let link = "DRV-0099:a.md";
    let want = "DRV-0099:a.md names DRV-0099, which does not exist in this repository";
    for (marker, args) in [
        (
            None,
            vec![
                "note", "write", "note", "--title", "t", "--scope", "project", "--link", link,
            ],
        ),
        (
            None,
            vec![
                "question", "ask", "Which?", "--scope", "project", "--link", link,
            ],
        ),
        (Some("coder"), vec!["note", "claim", &debt, "--link", link]),
    ] {
        let line = fails(&repo, 1, marker, None, &args);
        assert!(line.contains(want), "{args:?}: {line}");
        assert!(line.ends_with("; fix: minifactory list drives"), "{line}");
    }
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
    // The plain forms of the two gates on an alert end as `accept` does.
    let json = with(
        &pair.a,
        None,
        None,
        &[
            "note", "write", "alert", "--title", "B", "--scope", "project", "--level", "critical",
            "--link", "MIS-0001",
        ],
    );
    assert_eq!(json.code, 0, "{}", json.stderr);
    for gate in ["acknowledge", "close"] {
        let run = step(&pair.a, &["note", gate, "ALR-0002"]);
        let lines: Vec<&str> = run.stdout.lines().collect();
        assert_eq!(lines.len(), 3, "{gate}: {}", run.stdout);
        assert_eq!(lines[1], "unsent origin", "{gate}");
        assert_eq!(lines[2], "next minifactory sync", "{gate}");
    }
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

// MIS-0078: `minifactory notes` reads the six note types.

/// Each type and the statuses it has, each with the moves that lead there from its first.
/// A status and the moves that lead to it.
type Route = (&'static str, &'static [&'static str]);

const PATHS: [(&str, &[Route]); 6] = [
    (
        "debt",
        &[
            ("open", &[]),
            ("fixed", &["fix"]),
            ("obsolete", &["obsolete"]),
        ],
    ),
    (
        "defect",
        &[
            ("open", &[]),
            ("fixed", &["fix"]),
            ("obsolete", &["obsolete"]),
        ],
    ),
    (
        "risk",
        &[
            ("open", &[]),
            ("mitigated", &["mitigate"]),
            ("accepted", &["accept"]),
            ("obsolete", &["obsolete"]),
        ],
    ),
    ("note", &[("open", &[]), ("archived", &["archive"])]),
    ("trap", &[("active", &[]), ("obsolete", &["obsolete"])]),
    (
        "alert",
        &[
            ("raised", &[]),
            ("acknowledged", &["acknowledge"]),
            ("closed", &["acknowledge", "close"]),
        ],
    ),
];

/// The statuses a note can still leave (DEC-0046), which `notes` lists by default.
const LIVE: [&str; 4] = ["open", "active", "raised", "acknowledged"];

const WORDS: [&str; 6] = ["debt", "defect", "risk", "note", "trap", "alert"];

fn kind_of(word: &str) -> &'static Type {
    TYPES.iter().find(|kind| kind.word == word).unwrap()
}

/// A note of `kind` written at MIS-0001 and moved to `status`: its identifier.
fn made(repo: &Repo, word: &str, status: &str, moves: &[&str]) -> String {
    let id = fresh_titled(repo, kind_of(word), &format!("{word} {status}"));
    for mv in moves {
        let args: Vec<&str> = if *mv == "obsolete" {
            vec!["note", mv, &id, "gone"]
        } else {
            vec!["note", mv, &id]
        };
        let run = with(&repo.path, None, None, &args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    }
    assert_eq!(status_of(repo, &id), status);
    id
}

fn fresh_titled(repo: &Repo, kind: &Type, title: &str) -> String {
    let run = with(&repo.path, None, None, &write_args(kind, "MIS-0001", title));
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

/// One note in each status of each type, written with `minifactory note`: `(word, status, id)`.
fn every_status() -> (Repo, Vec<(&'static str, &'static str, String)>) {
    let repo = seeded();
    let mut notes = Vec::new();
    for (word, statuses) in PATHS {
        for (status, moves) in statuses {
            notes.push((word, *status, made(&repo, word, status, moves)));
        }
    }
    (repo, notes)
}

/// `notes` with `args`, which must succeed: its stdout.
fn listing(repo: &Repo, args: &[&str]) -> Run {
    let mut all = vec!["notes"];
    all.extend_from_slice(args);
    let run = with(&repo.path, None, None, &all);
    assert_eq!(run.code, 0, "{all:?}: {}{}", run.stdout, run.stderr);
    run
}

/// The fields of each row of a plain listing: the lines that start with a type word.
fn rows(run: &Run) -> Vec<Vec<&str>> {
    run.stdout
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .filter(|fields| fields.len() > 2 && WORDS.contains(&fields[0]))
        .collect()
}

fn ids(run: &Run) -> Vec<String> {
    rows(run).iter().map(|row| row[1].to_owned()).collect()
}

fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

fn expected<'a>(
    notes: &'a [(&'static str, &'static str, String)],
    keep: impl Fn(&str, &str) -> bool + 'a,
) -> Vec<String> {
    sorted(
        notes
            .iter()
            .filter(|(word, status, _)| keep(word, status))
            .map(|(_, _, id)| id.clone())
            .collect(),
    )
}

#[test]
fn notes_lists_the_live_notes_of_the_six_types_oldest_first_and_all_lists_every_status() {
    let (repo, made) = every_status();
    assert_eq!(made.len(), 17);
    let before = state_of(&repo.path);
    let run = listing(&repo, &[]);
    assert_eq!(
        sorted(ids(&run)),
        expected(&made, |_, status| LIVE.contains(&status))
    );
    assert_eq!(ids(&run).len(), 7, "{}", run.stdout);
    // The status column is the note's own, and the written time never goes back.
    for row in rows(&run) {
        let (_, status, _) = made.iter().find(|(_, _, id)| id == row[1]).unwrap();
        assert_eq!(row[2], *status, "{row:?}");
    }
    let times: Vec<&str> = rows(&run).iter().map(|row| row[5]).collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
    // Neither fixed, obsolete, mitigated, accepted, archived nor closed.
    for gone in [
        "fixed",
        "obsolete",
        "mitigated",
        "accepted",
        "archived",
        "closed",
    ] {
        assert!(
            rows(&run).iter().all(|row| row[2] != gone),
            "{gone}: {}",
            run.stdout
        );
    }
    let all = listing(&repo, &["--all"]);
    assert_eq!(sorted(ids(&all)), expected(&made, |_, _| true));
    assert_eq!(state_of(&repo.path), before, "notes wrote");
}

#[test]
fn status_and_type_keep_what_they_name_and_a_status_a_type_lacks_is_a_usage_error() {
    let (repo, made) = every_status();
    // Each status of the six types, across the types that have it.
    for status in [
        "open",
        "active",
        "raised",
        "acknowledged",
        "fixed",
        "obsolete",
        "mitigated",
        "accepted",
        "archived",
        "closed",
    ] {
        let run = listing(&repo, &["--status", status]);
        assert_eq!(
            sorted(ids(&run)),
            expected(&made, |_, own| own == status),
            "--status {status}"
        );
        assert!(!ids(&run).is_empty(), "--status {status}");
    }
    // `open` is the status of four types only.
    let open = listing(&repo, &["--status", "open"]);
    let prefixes: Vec<String> = sorted(ids(&open).iter().map(|id| id[..3].to_owned()).collect());
    assert_eq!(prefixes, ["DBT", "DEF", "NTE", "RSK"]);
    // One type, with and without a status.
    let accepted = listing(&repo, &["--type", "risk", "--status", "accepted"]);
    assert_eq!(
        ids(&accepted),
        expected(&made, |word, status| word == "risk" && status == "accepted")
    );
    assert_eq!(ids(&accepted).len(), 1);
    for word in WORDS {
        let run = listing(&repo, &["--type", word]);
        assert_eq!(
            sorted(ids(&run)),
            expected(&made, |own, status| own == word && LIVE.contains(&status)),
            "--type {word}"
        );
        assert!(!ids(&run).is_empty(), "--type {word}");
        let all = listing(&repo, &["--type", word, "--all"]);
        assert_eq!(
            sorted(ids(&all)),
            expected(&made, |own, _| own == word),
            "--type {word} --all"
        );
    }
    // A status of no type, of another type, and the option that conflicts.
    let before = state_of(&repo.path);
    for (args, named) in [
        (&["--status", "pending"][..], "pending"),
        (&["--type", "trap", "--status", "open"], "trap"),
        (&["--type", "risk", "--status", "fixed"], "risk"),
        (&["--type", "alert", "--status", "open"], "alert"),
        (&["--type", "note", "--status", "accepted"], "note"),
        (&["--type", "debt", "--status", "raised"], "debt"),
    ] {
        let mut all = vec!["notes"];
        all.extend_from_slice(args);
        let run = with(&repo.path, None, None, &all);
        let line = run.assert_usage_error();
        assert!(line.contains(named), "{all:?}: {line}");
        assert_eq!(run.stdout, "", "{all:?}");
    }
    let run = with(
        &repo.path,
        None,
        None,
        &["notes", "--status", "fixed", "--all"],
    );
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(state_of(&repo.path), before);
}

/// A note with every property given, as `note write` takes them.
fn full(repo: &Repo, word: &str, title: &str, extra: &[&str]) -> String {
    let mut args = vec![
        "note", "write", word, "--title", title, "--scope", "MIS-0001", "--body", "A body.",
        "--link", "MIL-0001",
    ];
    args.extend_from_slice(extra);
    let run = with(&repo.path, None, None, &args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

/// Whether `text` is a time as the CLI prints one: `YYYY-MM-DDTHH:MM:SSZ`.
fn is_time(text: &str) -> bool {
    text.len() == 20
        && text.ends_with('Z')
        && text.as_bytes().get(10) == Some(&b'T')
        && text.chars().filter(char::is_ascii_digit).count() == 14
}

#[test]
fn each_row_is_type_id_status_scope_author_written_properties_then_the_title() {
    let repo = seeded();
    let title = "Keep the lock short";
    let cases: [(&str, &[&str], &[&str]); 8] = [
        (
            "debt",
            &["--priority", "urgent", "--effort", "XL"],
            &["urgent", "XL"],
        ),
        (
            "defect",
            &[
                "--severity",
                "critical",
                "--effort",
                "XS",
                "--evidence",
                "reproduced",
                "--actor",
                "crafted",
            ],
            &["critical", "XS", "reproduced", "crafted"],
        ),
        (
            "defect",
            &[
                "--severity",
                "low",
                "--effort",
                "L",
                "--evidence",
                "read only",
                "--actor",
                "plausible misuse",
            ],
            &["low", "L", "read_only", "plausible_misuse"],
        ),
        (
            "risk",
            &["--severity", "medium", "--actor", "normal use"],
            &["medium", "normal_use"],
        ),
        ("note", &[], &[]),
        ("trap", &[], &[]),
        ("alert", &["--level", "critical"], &["critical"]),
        ("alert", &["--level", "warning"], &["warning"]),
    ];
    let mut written = Vec::new();
    for (word, extra, _) in cases {
        written.push(full(&repo, word, title, extra));
    }
    let run = listing(&repo, &[]);
    assert_eq!(rows(&run).len(), 8, "{}", run.stdout);
    for ((word, _, props), id) in cases.iter().zip(&written) {
        let line = run
            .stdout
            .lines()
            .find(|line| line.split_whitespace().nth(1) == Some(id))
            .unwrap_or_else(|| panic!("{id} is not listed: {}", run.stdout));
        let fields: Vec<&str> = line.split_whitespace().collect();
        let first = if *word == "trap" {
            "active"
        } else if *word == "alert" {
            "raised"
        } else {
            "open"
        };
        assert_eq!(
            fields[..5],
            [*word, id, first, "MIS-0001", "human"],
            "{line}"
        );
        assert!(is_time(fields[5]), "{line}");
        assert_eq!(fields[6..6 + props.len()], **props, "{line}");
        assert_eq!(
            fields[6 + props.len()..].join(" "),
            title,
            "the title is last: {line}"
        );
    }
}

#[test]
fn an_agents_note_names_its_role_in_the_author_column() {
    let repo = seeded();
    let store = repo.store();
    let id = session(&store, MissionId::new(1), Role::Coder, &[]);
    let args = write_args(kind_of("trap"), "MIS-0001", "Seen by a coder");
    let run = with(&repo.path, Some("coder"), Some(&id.to_string()), &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let list = listing(&repo, &[]);
    let row = &rows(&list)[0];
    assert_eq!(
        row[..5],
        ["trap", "TRP-0001", "active", "MIS-0001", "coder"]
    );
}

/// A note whose ref is written through the store, as an import will: with the times given
/// and the properties it is made with, each to be emptied by `empty`.
fn stored_debt(store: &Store, written_at: u64, empty: bool) -> DebtId {
    let id = store.allocate::<DebtId>(HUMAN_ACTOR).unwrap();
    let mut debt = Debt::write(
        id,
        format!("Stored debt {id}"),
        "",
        NoteScope::Project,
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        Vec::new(),
        Priority::High,
        Effort::S,
        at(written_at),
    )
    .unwrap();
    if empty {
        debt.priority = None;
        debt.effort = None;
    }
    store
        .append::<Debt>(id, None, &Record::Created(debt), HUMAN_ACTOR)
        .unwrap();
    id
}

fn stored_defect(store: &Store, written_at: u64) -> DefectId {
    let id = store.allocate::<DefectId>(HUMAN_ACTOR).unwrap();
    let mut defect = Defect::write(
        id,
        format!("Stored defect {id}"),
        "",
        NoteScope::Project,
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        Vec::new(),
        Severity::High,
        Effort::M,
        Evidence::Reproduced,
        NoteActor::NormalUse,
        at(written_at),
    )
    .unwrap();
    defect.severity = None;
    defect.effort = None;
    defect.evidence = None;
    defect.actor = None;
    store
        .append::<Defect>(id, None, &Record::Created(defect), HUMAN_ACTOR)
        .unwrap();
    id
}

fn stored_risk(store: &Store, written_at: u64) -> RiskId {
    let id = store.allocate::<RiskId>(HUMAN_ACTOR).unwrap();
    let mut risk = Risk::write(
        id,
        format!("Stored risk {id}"),
        "",
        NoteScope::Project,
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        Vec::new(),
        Severity::High,
        NoteActor::Crafted,
        at(written_at),
    )
    .unwrap();
    risk.severity = None;
    risk.actor = None;
    store
        .append::<Risk>(id, None, &Record::Created(risk), HUMAN_ACTOR)
        .unwrap();
    id
}

fn stored_note(store: &Store, written_at: u64) -> NoteId {
    let id = store.allocate::<NoteId>(HUMAN_ACTOR).unwrap();
    let note = Note::write(
        id,
        format!("Stored note {id}"),
        "",
        NoteScope::Project,
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        Vec::new(),
        at(written_at),
    )
    .unwrap();
    store
        .append::<Note>(id, None, &Record::Created(note), HUMAN_ACTOR)
        .unwrap();
    id
}

fn stored_alert(store: &Store, written_at: u64) -> AlertId {
    let id = store.allocate::<AlertId>(HUMAN_ACTOR).unwrap();
    let alert = Alert::write(
        id,
        format!("Stored alert {id}"),
        "",
        NoteScope::Project,
        NoteAuthor {
            role: HUMAN_ACTOR,
            session: None,
        },
        None,
        vec![NoteLink::Entity(EntityId::Mission(MissionId::new(1)))],
        Level::Warning,
        at(written_at),
    )
    .unwrap();
    store
        .append::<Alert>(id, None, &Record::Created(alert), HUMAN_ACTOR)
        .unwrap();
    id
}

#[test]
fn an_empty_property_is_a_dash_in_the_row_and_null_in_json() {
    let repo = seeded();
    let store = repo.store();
    stored_debt(&store, 1_000, true);
    stored_defect(&store, 1_001);
    stored_risk(&store, 1_002);
    let run = listing(&repo, &[]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "debt DBT-0001 open project human 1970-01-01T00:16:40Z - - Stored debt DBT-0001",
            "defect DEF-0001 open project human 1970-01-01T00:16:41Z - - - - Stored defect DEF-0001",
            "risk RSK-0001 open project human 1970-01-01T00:16:42Z - - Stored risk RSK-0001",
        ]
    );
    let json = with(&repo.path, None, None, &["notes", "--json"]).json_lines();
    assert_eq!(json.len(), 3);
    for (value, keys) in json.iter().zip([
        &["priority", "effort"][..],
        &["severity", "effort", "evidence", "actor"],
        &["severity", "actor"],
    ]) {
        for key in keys {
            assert!(value[key].is_null(), "{key} in {value}");
        }
    }
}

#[test]
fn json_is_one_object_per_line_with_the_fields_of_the_type() {
    let repo = seeded();
    let store = repo.store();
    let coder = session(&store, MissionId::new(1), Role::Coder, &[]);
    let links = [
        "--link",
        "MIL-0001",
        "--link",
        "DRV-0001:findings/a.md",
        "--link",
        "src/lib.rs@abcdef1",
    ];
    let base = [
        "id",
        "type",
        "title",
        "status",
        "scope",
        "author",
        "session",
        "written_at",
        "links",
    ];
    let cases: [(&str, &[&str], &[&str]); 6] = [
        (
            "debt",
            &["--priority", "high", "--effort", "S"],
            &["priority", "effort"],
        ),
        (
            "defect",
            &[
                "--severity",
                "high",
                "--effort",
                "M",
                "--evidence",
                "reproduced",
                "--actor",
                "crafted",
            ],
            &["severity", "effort", "evidence", "actor"],
        ),
        (
            "risk",
            &["--severity", "low", "--actor", "normal use"],
            &["severity", "actor"],
        ),
        ("note", &[], &[]),
        ("trap", &[], &[]),
        ("alert", &["--level", "warning"], &["level"]),
    ];
    for (word, extra, _) in cases {
        let mut args = vec![
            "note", "write", word, "--title", "Json row", "--scope", "MIS-0001", "--link",
            "MIS-0001",
        ];
        args.extend_from_slice(&links);
        args.extend_from_slice(extra);
        let run = with(&repo.path, Some("coder"), Some(&coder.to_string()), &args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    }
    let run = with(&repo.path, None, None, &["notes", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines = run.json_lines();
    assert_eq!(lines.len(), 6, "{}", run.stdout);
    for (value, (word, _, props)) in lines.iter().zip(cases) {
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        let mut want: Vec<&str> = base.iter().chain(props).copied().collect();
        want.sort_unstable();
        assert_eq!(keys, want, "{value}");
        assert_eq!(value["type"], word);
        assert_eq!(value["title"], "Json row");
        assert_eq!(value["scope"], "MIS-0001");
        assert_eq!(value["author"], "coder");
        assert_eq!(value["session"], coder.to_string());
        assert!(value["written_at"].is_u64(), "{value}");
        let links: Vec<&str> = value["links"]
            .as_array()
            .unwrap()
            .iter()
            .map(|link| link.as_str().unwrap())
            .collect();
        let want_links = vec![
            "MIS-0001",
            "MIL-0001",
            "DRV-0001:findings/a.md",
            "src/lib.rs at abcdef1",
        ];
        assert_eq!(links, want_links, "{value}");
    }
    assert_eq!(lines[0]["priority"], "high");
    assert_eq!(lines[1]["evidence"], "reproduced");
    assert_eq!(lines[5]["level"], "warning");
}

#[test]
fn an_empty_listing_prints_none_notes_and_json_prints_nothing() {
    let repo = seeded();
    let run = listing(&repo, &[]);
    assert_eq!(run.stdout, "none notes\n");
    let json = with(&repo.path, None, None, &["notes", "--json"]);
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert_eq!(json.stdout, "");
    // Notes that exist but are not live are none either.
    let id = fresh(&repo, kind_of("note"));
    step(&repo.path, &["note", "archive", &id]);
    assert_eq!(listing(&repo, &[]).stdout, "none notes\n");
    assert_eq!(ids(&listing(&repo, &["--all"])), [id]);
}

#[test]
fn rows_are_in_written_order_then_type_order_then_identifier() {
    let repo = seeded();
    let store = repo.store();
    // DBT-0001 at 300, DBT-0002 and DBT-0003 at 100, DEF-0001 at 100, NTE-0001 at 200,
    // ALR-0001 at 100.
    stored_debt(&store, 300, false);
    stored_debt(&store, 100, false);
    stored_debt(&store, 100, false);
    stored_defect(&store, 100);
    stored_note(&store, 200);
    stored_alert(&store, 100);
    let run = listing(&repo, &[]);
    assert_eq!(
        ids(&run),
        [
            "DBT-0002", "DBT-0003", "DEF-0001", "ALR-0001", "NTE-0001", "DBT-0001"
        ]
    );
}

#[test]
fn a_ref_the_store_skips_is_a_stray_and_the_rest_is_listed() {
    let repo = seeded();
    let id = fresh(&repo, kind_of("note"));
    let commit = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    repo.git(&["update-ref", "refs/minifactory/debts/DBT-0009", &commit]);
    let run = listing(&repo, &[]);
    assert_eq!(ids(&run), std::slice::from_ref(&id));
    let stray: Vec<&str> = run
        .stdout
        .lines()
        .filter(|l| l.starts_with("stray "))
        .collect();
    assert_eq!(stray.len(), 1, "{}", run.stdout);
    assert!(
        stray[0].contains("refs/minifactory/debts/DBT-0009"),
        "{}",
        stray[0]
    );
    // With --json, the rows are stdout and the stray is stderr's.
    let json = with(&repo.path, None, None, &["notes", "--json"]);
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert_eq!(json.json_lines().len(), 1, "{}", json.stdout);
    assert!(json.stderr.contains("DBT-0009"), "{}", json.stderr);
}

#[test]
fn notes_writes_nothing_and_ignores_a_well_formed_role_marker() {
    let (repo, _) = every_status();
    let before = state_of(&repo.path);
    for args in [
        &["notes"][..],
        &["notes", "--all"],
        &["notes", "--all", "--json"],
    ] {
        let unmarked = with(&repo.path, None, None, args);
        assert_eq!(unmarked.code, 0, "{args:?}: {}", unmarked.stderr);
        for role in ["coder", "reviewer", "author", "fixer"] {
            let marked = with(&repo.path, Some(role), None, args);
            assert_eq!(marked.code, 0, "{role} {args:?}: {}", marked.stderr);
            assert_eq!(marked.stdout, unmarked.stdout, "{role} {args:?}");
            assert_eq!(marked.stderr, unmarked.stderr, "{role} {args:?}");
        }
    }
    assert_eq!(state_of(&repo.path), before);
}

// Milestone 2: the filters by scope, property and mission.

/// `notes` with `args`, which must be refused as a usage error before anything is read:
/// the line on stderr.
fn usage_refused(repo: &Repo, args: &[&str]) -> String {
    let mut all = vec!["notes"];
    all.extend_from_slice(args);
    let before = state_of(&repo.path);
    let run = with(&repo.path, None, None, &all);
    let line = run.assert_usage_error().to_owned();
    assert_eq!(run.stdout, "", "{all:?}");
    assert_eq!(state_of(&repo.path), before, "{all:?} wrote");
    line
}

/// A note written at `scope` with its own properties changed by `extra`.
fn written(repo: &Repo, word: &str, scope: &str, extra: &[&str]) -> String {
    let mut args = vec!["note", "write", word, "--title", "T", "--scope", scope];
    args.extend_from_slice(extra);
    if word == "alert" {
        args.extend(["--link", "MIS-0001"]);
    }
    let run = with(&repo.path, None, None, &args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

#[test]
fn scope_keeps_the_notes_at_that_scope_and_the_bare_word_initiative_is_a_usage_error() {
    let repo = seeded();
    let at_project = written(&repo, "note", "project", &[]);
    let first = written(&repo, "trap", "MIS-0001", &[]);
    let also_first = written(&repo, "alert", "MIS-0001", &["--level", "warning"]);
    let second = written(
        &repo,
        "debt",
        "MIS-0002",
        &["--priority", "low", "--effort", "S"],
    );
    for (scope, want) in [
        ("project", vec![at_project.clone()]),
        ("MIS-0001", vec![first.clone(), also_first.clone()]),
        ("MIS-0002", vec![second.clone()]),
        ("MIS-0099", Vec::new()),
    ] {
        let run = listing(&repo, &["--scope", scope]);
        assert_eq!(sorted(ids(&run)), sorted(want), "--scope {scope}");
    }
    // A scope that moved: a note moved to the project is listed there and no more at its mission.
    step(&repo.path, &["note", "move-to-project", &first]);
    assert_eq!(
        sorted(ids(&listing(&repo, &["--scope", "project"]))),
        sorted(vec![at_project, first])
    );
    assert_eq!(ids(&listing(&repo, &["--scope", "MIS-0001"])), [also_first]);
    for bare in ["initiative", "INI-1"] {
        let line = usage_refused(&repo, &["--scope", bare]);
        assert!(line.contains("INI-0001"), "{line}");
    }
    let line = usage_refused(&repo, &["--scope", "somewhere"]);
    assert!(line.contains("somewhere"), "{line}");
}

/// Notes with each property given a value, and a debt stored without any.
struct Props {
    repo: Repo,
    debt_high_s: String,
    debt_low_xl: String,
    defect: String,
    defect_low: String,
    risk: String,
    alert_warning: String,
    alert_critical: String,
    note: String,
    trap: String,
    stored: DebtId,
}

fn with_properties() -> Props {
    let repo = seeded();
    let debt_high_s = written(
        &repo,
        "debt",
        "MIS-0001",
        &["--priority", "high", "--effort", "S"],
    );
    let debt_low_xl = written(
        &repo,
        "debt",
        "MIS-0001",
        &["--priority", "low", "--effort", "XL"],
    );
    let defect = written(
        &repo,
        "defect",
        "MIS-0001",
        &[
            "--severity",
            "high",
            "--effort",
            "S",
            "--evidence",
            "reproduced",
            "--actor",
            "crafted",
        ],
    );
    let defect_low = written(
        &repo,
        "defect",
        "MIS-0001",
        &[
            "--severity",
            "low",
            "--effort",
            "M",
            "--evidence",
            "read only",
            "--actor",
            "normal use",
        ],
    );
    let risk = written(
        &repo,
        "risk",
        "MIS-0001",
        &["--severity", "high", "--actor", "crafted"],
    );
    let alert_warning = written(&repo, "alert", "MIS-0001", &["--level", "warning"]);
    let alert_critical = written(&repo, "alert", "MIS-0001", &["--level", "critical"]);
    let note = written(&repo, "note", "MIS-0001", &[]);
    let trap = written(&repo, "trap", "MIS-0001", &[]);
    let stored = stored_debt(&repo.store(), 1_000, true);
    Props {
        repo,
        debt_high_s,
        debt_low_xl,
        defect,
        defect_low,
        risk,
        alert_warning,
        alert_critical,
        note,
        trap,
        stored,
    }
}

#[test]
fn each_property_option_keeps_the_types_that_have_it_with_that_value() {
    let p = with_properties();
    let keeps = |args: &[&str]| sorted(ids(&listing(&p.repo, args)));
    assert_eq!(keeps(&["--priority", "high"]), vec![p.debt_high_s.clone()]);
    assert_eq!(keeps(&["--priority", "low"]), vec![p.debt_low_xl.clone()]);
    assert_eq!(keeps(&["--priority", "urgent"]), Vec::<String>::new());
    assert_eq!(
        keeps(&["--effort", "S"]),
        sorted(vec![p.debt_high_s.clone(), p.defect.clone()])
    );
    assert_eq!(keeps(&["--effort", "XL"]), vec![p.debt_low_xl.clone()]);
    assert_eq!(
        keeps(&["--severity", "high"]),
        sorted(vec![p.defect.clone(), p.risk.clone()])
    );
    assert_eq!(keeps(&["--severity", "low"]), vec![p.defect_low.clone()]);
    assert_eq!(keeps(&["--evidence", "reproduced"]), vec![p.defect.clone()]);
    assert_eq!(
        keeps(&["--evidence", "read only"]),
        vec![p.defect_low.clone()]
    );
    assert_eq!(
        keeps(&["--actor", "crafted"]),
        sorted(vec![p.defect.clone(), p.risk.clone()])
    );
    assert_eq!(
        keeps(&["--actor", "normal use"]),
        vec![p.defect_low.clone()]
    );
    assert_eq!(
        keeps(&["--level", "warning"]),
        vec![p.alert_warning.clone()]
    );
    assert_eq!(
        keeps(&["--level", "critical"]),
        vec![p.alert_critical.clone()]
    );
    // The options combine: severity and effort both belong to a defect only.
    assert_eq!(
        keeps(&["--severity", "high", "--effort", "S"]),
        vec![p.defect.clone()]
    );
    assert_eq!(
        keeps(&[
            "--severity",
            "high",
            "--actor",
            "crafted",
            "--evidence",
            "reproduced"
        ]),
        vec![p.defect.clone()]
    );
    assert_eq!(
        keeps(&["--priority", "high", "--severity", "high"]),
        Vec::<String>::new()
    );
    // A property with a type is a type filter too.
    assert_eq!(
        keeps(&["--type", "risk", "--severity", "high"]),
        vec![p.risk.clone()]
    );
    // Without a property option, notes without properties are listed.
    assert!(keeps(&[]).contains(&p.note) && keeps(&[]).contains(&p.trap));
}

#[test]
fn a_stored_note_whose_property_is_empty_is_never_kept_by_that_property() {
    let p = with_properties();
    let stored = p.stored.to_string();
    assert!(ids(&listing(&p.repo, &[])).contains(&stored));
    for value in ["urgent", "high", "medium", "low"] {
        let run = listing(&p.repo, &["--priority", value]);
        assert!(!ids(&run).contains(&stored), "--priority {value}");
    }
    for value in ["XS", "S", "M", "L", "XL"] {
        let run = listing(&p.repo, &["--effort", value]);
        assert!(!ids(&run).contains(&stored), "--effort {value}");
    }
    // Still listed by what does not look at the property.
    assert!(ids(&listing(&p.repo, &["--type", "debt"])).contains(&stored));
}

#[test]
fn a_property_a_type_lacks_or_a_value_that_is_none_is_a_usage_error() {
    let p = with_properties();
    let repo = &p.repo;
    for (args, named) in [
        (&["--type", "trap", "--priority", "high"][..], "trap"),
        (&["--type", "note", "--level", "warning"], "note"),
        (&["--type", "debt", "--severity", "high"], "debt"),
        (&["--type", "risk", "--effort", "S"], "risk"),
        (&["--type", "alert", "--actor", "crafted"], "alert"),
        (&["--type", "defect", "--priority", "high"], "defect"),
        (&["--type", "debt", "--evidence", "reproduced"], "debt"),
    ] {
        let line = usage_refused(repo, args);
        assert!(line.contains(named), "{args:?}: {line}");
    }
    // The message names the type's own properties.
    let line = usage_refused(repo, &["--type", "debt", "--severity", "high"]);
    assert!(
        line.contains("priority") && line.contains("effort"),
        "{line}"
    );
    let line = usage_refused(repo, &["--type", "defect", "--priority", "high"]);
    for property in ["severity", "effort", "evidence", "actor"] {
        assert!(line.contains(property), "{line}");
    }
    let line = usage_refused(repo, &["--type", "alert", "--actor", "crafted"]);
    assert!(line.contains("level"), "{line}");
    // Values none of the type's accepts, as `note write` refuses them.
    for (args, named) in [
        (&["--severity", "huge"][..], "huge"),
        (&["--priority", "huge"], "huge"),
        (&["--effort", "XXL"], "XXL"),
        (&["--evidence", "guessed"], "guessed"),
        (&["--actor", "nobody"], "nobody"),
        (&["--level", "fatal"], "fatal"),
        (&["--type", "trap", "--severity", "huge"], "huge"),
        (&["--evidence", "read-only"], "read-only"),
    ] {
        let line = usage_refused(repo, args);
        assert!(line.contains(named), "{args:?}: {line}");
    }
    // Each option once.
    let run = with(
        &repo.path,
        None,
        None,
        &["notes", "--priority", "high", "--priority", "low"],
    );
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert_eq!(run.stdout, "");
}

/// MIS-0001 touches `crates/a/**` and `docs/guide.md`, MIS-0002 touches nothing, MIS-0003
/// touches `crates/b/src/*.rs`.
struct Touched {
    repo: Repo,
    /// A debt linked to `crates/a/src/lib.rs`, at MIS-0001.
    first: String,
    /// A note linked to `README.md` and then to `docs/guide.md`: its second link matches.
    second_link: String,
    /// A trap linked to `crates/b/src/main.rs`.
    other_mission: String,
    /// A risk linked only to a drive path that looks like a match.
    drive_only: String,
    /// A defect linked only to an entity.
    entity_only: String,
    /// An alert linked to MIS-0001 and to `crates/a/other.rs`.
    alert: String,
    /// A debt with no link.
    unlinked: String,
}

fn touching(repo: &Repo, name: &str, touches: &[&str]) {
    let quoted: Vec<String> = touches.iter().map(|touch| format!("{touch:?}")).collect();
    let text = plan_text(name, &[]).replacen(
        "decided = []",
        &format!("decided = []\ntouches = [{}]", quoted.join(", ")),
        1,
    );
    let plan = plan_file(&repo.outside(), name, &text);
    step(&repo.path, &["mission", "new", "--from", &plan]);
}

fn touched() -> Touched {
    let repo = Repo::new();
    touching(&repo, "First", &["crates/a/**", "docs/guide.md"]);
    touching(&repo, "Second", &[]);
    touching(&repo, "Third", &["crates/b/src/*.rs"]);
    let drive = repo
        .store()
        .list::<minifactory_model::DriveId>()
        .unwrap()
        .ids
        .first()
        .copied()
        .unwrap();
    let debt = ["--priority", "high", "--effort", "S"];
    let with_links = |word: &str, scope: &str, extra: &[&str], links: &[&str]| {
        let mut args = vec!["note", "write", word, "--title", "T", "--scope", scope];
        args.extend_from_slice(extra);
        for link in links {
            args.extend(["--link", link]);
        }
        let run = with(&repo.path, None, None, &args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        run.stdout.split_whitespace().nth(1).unwrap().to_owned()
    };
    let drive_link = format!("{drive}:crates/a/x.md");
    let first = with_links("debt", "MIS-0001", &debt, &["crates/a/src/lib.rs@abcdef1"]);
    let second_link = with_links(
        "note",
        "project",
        &[],
        &["README.md@abcdef1", "docs/guide.md@abcdef1"],
    );
    let other_mission = with_links("trap", "MIS-0003", &[], &["crates/b/src/main.rs@abcdef1"]);
    let drive_only = with_links(
        "risk",
        "project",
        &["--severity", "low", "--actor", "crafted"],
        &[&drive_link],
    );
    let entity_only = with_links(
        "defect",
        "MIS-0001",
        &[
            "--severity",
            "low",
            "--effort",
            "S",
            "--evidence",
            "reproduced",
            "--actor",
            "crafted",
        ],
        &["MIL-0001"],
    );
    let alert = with_links(
        "alert",
        "MIS-0001",
        &["--level", "warning"],
        &["MIS-0001", "crates/a/other.rs@abcdef1"],
    );
    let unlinked = with_links("debt", "project", &debt, &[]);
    Touched {
        repo,
        first,
        second_link,
        other_mission,
        drive_only,
        entity_only,
        alert,
        unlinked,
    }
}

#[test]
fn for_keeps_the_notes_with_a_code_link_a_touch_of_the_mission_matches() {
    let t = touched();
    let keeps = |args: &[&str]| sorted(ids(&listing(&t.repo, args)));
    // The second link of a note matches when its first does not; a drive path, an entity
    // and no link never match.
    assert_eq!(
        keeps(&["--for", "MIS-0001"]),
        sorted(vec![
            t.first.clone(),
            t.second_link.clone(),
            t.alert.clone()
        ])
    );
    assert_eq!(keeps(&["--for", "MIS-0003"]), vec![t.other_mission.clone()]);
    for dropped in [&t.drive_only, &t.entity_only, &t.unlinked] {
        for mission in ["MIS-0001", "MIS-0003"] {
            assert!(
                !keeps(&["--for", mission]).contains(dropped),
                "{dropped} for {mission}"
            );
        }
    }
    // Without --for they are all listed.
    assert_eq!(keeps(&[]).len(), 7);
}

#[test]
fn for_combines_with_the_other_filters() {
    let t = touched();
    let keeps = |args: &[&str]| sorted(ids(&listing(&t.repo, args)));
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--type", "debt", "--status", "open"]),
        vec![t.first.clone()]
    );
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--type", "alert", "--status", "raised"]),
        vec![t.alert.clone()]
    );
    // A type the matching notes are not of, and a status they do not have.
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--type", "trap"]),
        Vec::<String>::new()
    );
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--status", "acknowledged"]),
        Vec::<String>::new()
    );
    step(&t.repo.path, &["note", "acknowledge", &t.alert]);
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--status", "acknowledged"]),
        vec![t.alert.clone()]
    );
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--status", "raised"]),
        Vec::<String>::new()
    );
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--all", "--type", "alert"]),
        vec![t.alert.clone()]
    );
    // Scope, property and mission together.
    assert_eq!(
        keeps(&["--for", "MIS-0001", "--scope", "project"]),
        vec![t.second_link.clone()]
    );
    assert_eq!(
        keeps(&[
            "--for",
            "MIS-0001",
            "--scope",
            "MIS-0001",
            "--priority",
            "high"
        ]),
        vec![t.first.clone()]
    );
    assert_eq!(
        keeps(&["--for", "MIS-0003", "--scope", "MIS-0001"]),
        Vec::<String>::new()
    );
}

#[test]
fn for_a_mission_without_touches_says_so_first_and_lists_what_the_others_keep() {
    let t = touched();
    let said = "MIS-0002 has no touches: every note is listed";
    let run = listing(&t.repo, &["--for", "MIS-0002"]);
    assert_eq!(run.stdout.lines().next(), Some(said), "{}", run.stdout);
    assert_eq!(ids(&run), ids(&listing(&t.repo, &[])));
    assert_eq!(ids(&run).len(), 7);
    // The other filters still apply.
    let run = listing(&t.repo, &["--for", "MIS-0002", "--type", "debt"]);
    assert_eq!(run.stdout.lines().next(), Some(said), "{}", run.stdout);
    assert_eq!(
        sorted(ids(&run)),
        sorted(vec![t.first.clone(), t.unlinked.clone()])
    );
    let run = listing(&t.repo, &["--for", "MIS-0002", "--scope", "MIS-0003"]);
    assert_eq!(ids(&run), vec![t.other_mission.clone()]);
    // With --json the rows are stdout's and the line is stderr's.
    let json = with(
        &t.repo.path,
        None,
        None,
        &["notes", "--for", "MIS-0002", "--json"],
    );
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert_eq!(json.json_lines().len(), 7, "{}", json.stdout);
    assert!(json.stderr.contains(said), "{}", json.stderr);
    // A mission with touches prints no such line.
    let run = listing(&t.repo, &["--for", "MIS-0001"]);
    assert!(!run.stdout.contains("no touches"), "{}", run.stdout);
}

#[test]
fn for_a_mission_that_does_not_exist_fails_and_a_malformed_identifier_is_a_usage_error() {
    let t = touched();
    let before = state_of(&t.repo.path);
    let run = with(&t.repo.path, None, None, &["notes", "--for", "MIS-0099"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0099"), "{line}");
    assert_eq!(run.stdout, "");
    let line = usage_refused(&t.repo, &["--for", "nowhere"]);
    assert!(line.contains("nowhere"), "{line}");
    assert_eq!(state_of(&t.repo.path), before);
}

// Milestone 3: show, log and search read notes.

/// A move: the subcommand, whether a coder makes it, and the name of the event it writes.
type Step = (&'static str, bool, &'static str);

/// A note of `word` at MIS-0001 with a two-line body and a link of each of the three forms.
fn linked(repo: &Repo, word: &str, title: &str, body: &str) -> String {
    let mut args = vec![
        "note",
        "write",
        word,
        "--title",
        title,
        "--scope",
        "MIS-0001",
        "--body",
        body,
        "--link",
        "MIL-0001",
        "--link",
        "DRV-0001:findings/a.md",
        "--link",
        "src/lib.rs@abcdef1",
        "--link",
        "MIS-0002",
    ];
    args.extend_from_slice(kind_of(word).props);
    let run = with(&repo.path, None, None, &args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

/// The property lines `show` prints for the properties `kind_of(word)` is written with.
const SHOWN_PROPS: [(&str, &[&str]); 6] = [
    ("debt", &["priority high", "effort S"]),
    (
        "defect",
        &[
            "severity high",
            "effort M",
            "evidence reproduced",
            "actor normal use",
        ],
    ),
    ("risk", &["severity medium", "actor crafted"]),
    ("note", &[]),
    ("trap", &[]),
    ("alert", &["level warning"]),
];

#[test]
fn show_of_each_note_type_prints_the_form_of_another_entity_with_its_fields_and_links() {
    let repo = seeded();
    let before = state_of(&repo.path);
    for (word, props) in SHOWN_PROPS {
        let id = linked(&repo, word, "Show me", "Line one\nLine two");
        let before_show = state_of(&repo.path);
        let run = with(&repo.path, None, None, &["show", &id]);
        assert_eq!(run.code, 0, "{word}: {}", run.stderr);
        let lines: Vec<&str> = run.stdout.lines().collect();
        let first = if word == "trap" {
            "active"
        } else if word == "alert" {
            "raised"
        } else {
            "open"
        };
        assert_eq!(lines[0], format!("{word} {id} {first}"), "{}", run.stdout);
        assert_eq!(lines[1], "title Show me", "{}", run.stdout);
        // The fields, then the body, then the links.
        for field in ["scope MIS-0001", "author role human", "author session none"] {
            assert!(lines.contains(&field), "{word}: {field} in {}", run.stdout);
        }
        assert!(
            lines.iter().any(|line| line.starts_with("written_at ")),
            "{}",
            run.stdout
        );
        for prop in props {
            assert!(lines.contains(prop), "{word}: {prop} in {}", run.stdout);
        }
        // A link to a file or a drive path is a field, an entity is a `link` line.
        assert!(
            lines.contains(&"paths src/lib.rs at abcdef1")
                && lines.contains(&"paths DRV-0001:findings/a.md"),
            "{}",
            run.stdout
        );
        let body: Vec<usize> = (0..lines.len())
            .filter(|at| lines[*at].starts_with("body "))
            .collect();
        assert_eq!(
            body.iter().map(|at| lines[*at]).collect::<Vec<_>>(),
            ["body Line one", "body Line two"]
        );
        let links: Vec<usize> = (0..lines.len())
            .filter(|at| lines[*at].starts_with("link "))
            .collect();
        assert_eq!(links.len(), 2, "{}", run.stdout);
        assert!(
            lines[links[0]].starts_with("link about MIL-0001 "),
            "{}",
            lines[links[0]]
        );
        assert!(
            lines[links[1]].starts_with("link about MIS-0002 "),
            "{}",
            lines[links[1]]
        );
        assert!(body[1] < links[0]);
        assert!(
            lines[2..body[0]]
                .iter()
                .all(|line| !line.starts_with("link "))
        );
        assert_eq!(state_of(&repo.path), before_show, "show wrote");
    }
    assert_ne!(state_of(&repo.path), before);
}

#[test]
fn show_json_holds_every_field_of_the_stored_note() {
    let repo = seeded();
    let fields: [(&str, &[&str]); 6] = [
        ("debt", &["priority", "effort", "claims", "record"]),
        (
            "defect",
            &[
                "severity", "effort", "evidence", "actor", "claims", "record",
            ],
        ),
        ("risk", &["severity", "actor", "record"]),
        ("note", &["record"]),
        ("trap", &["record"]),
        ("alert", &["level", "acknowledged", "closed"]),
    ];
    for (word, own) in fields {
        let id = linked(&repo, word, "Json me", "Line one\nLine two");
        let run = with(&repo.path, None, None, &["show", &id, "--json"]);
        assert_eq!(run.code, 0, "{word}: {}", run.stderr);
        let value = run.json();
        assert_eq!(value["id"], id);
        assert_eq!(value["kind"], word);
        assert_eq!(value["title"], "Json me");
        assert_eq!(value["body"], "Line one\nLine two");
        let snapshot = value["snapshot"].as_object().unwrap();
        for key in ["id", "base", "status"].iter().chain(own) {
            assert!(snapshot.contains_key(*key), "{word}: {key} in {value}");
        }
        let base = snapshot["base"].as_object().unwrap();
        for key in ["title", "body", "scope", "author", "links", "written_at"] {
            assert!(base.contains_key(key), "{word}: base.{key} in {value}");
        }
        assert_eq!(base["links"].as_array().unwrap().len(), 4);
        assert_eq!(snapshot["status"], value["state"]);
        // The entity links, as show prints them for a mission.
        let links = value["links"].as_array().unwrap();
        assert_eq!(links.len(), 2, "{value}");
        assert_eq!(links[0]["id"], "MIL-0001");
        assert_eq!(links[1]["id"], "MIS-0002");
    }
}

#[test]
fn show_prints_the_claims_and_the_status_records_of_a_moved_note() {
    let repo = seeded();
    let store = repo.store();
    let coder = session(&store, MissionId::new(1), Role::Coder, &[]);
    let debt = linked(&repo, "debt", "Claimed", "");
    let run = with(
        &repo.path,
        Some("coder"),
        Some(&coder.to_string()),
        &["note", "claim", &debt, "--link", "MIL-0001"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    step(&repo.path, &["note", "obsolete", &debt, "no longer true"]);
    let text = with(&repo.path, None, None, &["show", &debt]).stdout;
    assert!(
        text.starts_with(&format!("debt {debt} obsolete\n")),
        "{text}"
    );
    assert!(text.contains("claims by coder"), "{text}");
    assert!(text.contains("record reason no longer true"), "{text}");
    assert!(text.contains("record by human"), "{text}");
    let alert = linked(&repo, "alert", "Seen", "");
    step(&repo.path, &["note", "acknowledge", &alert]);
    let text = with(&repo.path, None, None, &["show", &alert]).stdout;
    assert!(
        text.starts_with(&format!("alert {alert} acknowledged\n")),
        "{text}"
    );
    assert!(text.contains("acknowledged by human"), "{text}");
    assert!(text.contains("closed none"), "{text}");
}

#[test]
fn show_prints_one_line_per_claim_in_claim_order_and_none_when_there_is_none() {
    let repo = seeded();
    let store = repo.store();
    let coder = session(&store, MissionId::new(1), Role::Coder, &[]);
    for kind in [&TYPES[0], &TYPES[1]] {
        let id = fresh(&repo, kind);
        let text = with(&repo.path, None, None, &["show", &id]).stdout;
        assert!(text.lines().any(|line| line == "claims none"), "{text}");
        for link in ["MIL-0001", "src/lib.rs@abcdef1"] {
            let run = with(
                &repo.path,
                Some("coder"),
                Some(&coder.to_string()),
                &["note", "claim", &id, "--link", link],
            );
            assert_eq!(run.code, 0, "{}", run.stderr);
        }
        let text = with(&repo.path, None, None, &["show", &id]).stdout;
        let claims: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("claims "))
            .collect();
        assert_eq!(claims.len(), 2, "{} {text}", kind.word);
        // A link reads as the model displays it, as `paths` do.
        for (line, link) in claims.iter().zip(["MIL-0001", "src/lib.rs at abcdef1"]) {
            let rest = line.strip_prefix("claims by coder at ").unwrap();
            let (seconds, found) = rest.split_once(" link ").unwrap();
            assert!(seconds.parse::<u64>().is_ok(), "{line}");
            assert_eq!(found, link, "{line}");
        }
        let json = with(&repo.path, None, None, &["show", &id, "--json"]).json();
        let claims = json["claims"].as_array().unwrap();
        assert_eq!(claims.len(), 2, "{json}");
        assert!(claims.iter().all(serde_json::Value::is_object), "{json}");
        assert_eq!(claims[0]["link"]["entity"], "MIL-0001");
        assert_eq!(claims[1]["link"]["code"]["path"], "src/lib.rs");
    }
}

#[test]
fn log_of_each_note_type_prints_its_creation_and_each_move_with_their_actor() {
    let repo = seeded();
    let store = repo.store();
    let coder = session(&store, MissionId::new(1), Role::Coder, &[]).to_string();
    // The moves of each type after its creation: the subcommand, whether a coder makes it,
    // and the name of the event it writes.
    let moves: [(&str, &[Step]); 6] = [
        (
            "debt",
            &[
                ("claim", true, "fix_claimed"),
                ("move-to-project", false, "moved_to_project"),
                ("fix", false, "fixed"),
            ],
        ),
        (
            "defect",
            &[
                ("claim", true, "fix_claimed"),
                ("move-to-project", false, "moved_to_project"),
                ("fix", false, "fixed"),
            ],
        ),
        (
            "risk",
            &[
                ("move-to-project", false, "moved_to_project"),
                ("accept", false, "accepted"),
            ],
        ),
        (
            "note",
            &[
                ("move-to-project", false, "moved_to_project"),
                ("archive", false, "archived"),
            ],
        ),
        (
            "trap",
            &[
                ("move-to-project", false, "moved_to_project"),
                ("obsolete", false, "obsoleted"),
            ],
        ),
        (
            "alert",
            &[
                ("move-to-project", false, "moved_to_project"),
                ("acknowledge", false, "acknowledged"),
                ("close", false, "closed"),
            ],
        ),
    ];
    for (word, steps) in moves {
        let id = fresh(&repo, kind_of(word));
        for (mv, by_coder, _) in steps {
            let mut args = vec!["note", mv, &id];
            match *mv {
                "claim" => args.extend(["--link", "MIL-0001"]),
                "obsolete" => args.push("gone"),
                _ => {}
            }
            let run = if *by_coder {
                with(&repo.path, Some("coder"), Some(&coder), &args)
            } else {
                with(&repo.path, None, None, &args)
            };
            assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        }
        let before = state_of(&repo.path);
        let run = with(&repo.path, None, None, &["log", &id]);
        assert_eq!(run.code, 0, "{word}: {}", run.stderr);
        let events: Vec<Vec<&str>> = run
            .stdout
            .lines()
            .map(|line| line.split_whitespace().collect())
            .collect();
        assert_eq!(events.len(), steps.len() + 1, "{}", run.stdout);
        for event in &events {
            assert_eq!(event.len(), 6, "{event:?}");
            assert_eq!(event[0], "event");
            assert_eq!(event[1], id);
            assert!(is_time(event[3]), "{event:?}");
        }
        assert_eq!(events[0][2], "created");
        assert_eq!(events[0][5], "human");
        for (event, (_, by_coder, name)) in events[1..].iter().zip(steps) {
            assert_eq!(event[2], *name, "{word}: {}", run.stdout);
            assert_eq!(
                event[5],
                if *by_coder { "agent:coder" } else { "human" },
                "{word}: {}",
                run.stdout
            );
        }
        let json = with(&repo.path, None, None, &["log", &id, "--json"]).json();
        assert_eq!(json.as_array().unwrap().len(), steps.len() + 1);
        assert_eq!(json[0]["event"], "created");
        assert_eq!(state_of(&repo.path), before, "log wrote");
    }
}

#[test]
fn log_without_an_identifier_includes_the_events_of_the_notes_in_time_order() {
    let repo = seeded();
    let note = fresh(&repo, kind_of("note"));
    next_second();
    let alert = fresh(&repo, kind_of("alert"));
    step(&repo.path, &["note", "acknowledge", &alert]);
    let run = with(&repo.path, None, None, &["log"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let events: Vec<Vec<&str>> = run
        .stdout
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    // The other entities' events are there, and so are the notes'.
    assert!(
        events.iter().any(|event| event[1] == "MIS-0001"),
        "{}",
        run.stdout
    );
    let of = |id: &str| -> Vec<&str> {
        events
            .iter()
            .filter(|event| event[1] == id)
            .map(|event| event[2])
            .collect()
    };
    assert_eq!(of(&note), ["created"]);
    assert_eq!(of(&alert), ["created", "acknowledged"]);
    let times: Vec<&str> = events.iter().map(|event| event[3]).collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
    // The note was written a second before the alert.
    let at_of = |id: &str| events.iter().position(|event| event[1] == id).unwrap();
    assert!(at_of(&note) < at_of(&alert));
}

#[test]
fn search_finds_each_note_type_by_a_word_of_its_title_and_by_a_word_of_its_body() {
    let repo = seeded();
    let mut made = Vec::new();
    for word in WORDS {
        let title = format!("Zephyr{word} in the title");
        let body = format!("first line\nthe Quasar{word} is here");
        made.push((word, linked(&repo, word, &title, &body)));
    }
    let before = state_of(&repo.path);
    for (word, id) in &made {
        let first = if *word == "trap" {
            "active"
        } else if *word == "alert" {
            "raised"
        } else {
            "open"
        };
        let by_title = with(
            &repo.path,
            None,
            None,
            &["search", &format!("zephyr{word}")],
        );
        assert_eq!(by_title.code, 0, "{}", by_title.stderr);
        let lines: Vec<&str> = by_title.stdout.lines().collect();
        assert_eq!(
            lines,
            [
                format!("{word} {id} {first} Zephyr{word} in the title"),
                format!("hit {id} title 1 Zephyr{word} in the title")
            ],
            "{}",
            by_title.stdout
        );
        let by_body = with(
            &repo.path,
            None,
            None,
            &["search", &format!("QUASAR{word}")],
        );
        assert_eq!(by_body.code, 0, "{}", by_body.stderr);
        let lines: Vec<&str> = by_body.stdout.lines().collect();
        assert_eq!(lines.len(), 2, "{}", by_body.stdout);
        assert!(
            lines[0].starts_with(&format!("{word} {id} {first} ")),
            "{}",
            lines[0]
        );
        assert_eq!(
            lines[1],
            format!("hit {id} body 2 the Quasar{word} is here")
        );
        let json = with(
            &repo.path,
            None,
            None,
            &["search", &format!("zephyr{word}"), "--json"],
        )
        .json();
        assert_eq!(json["matches"].as_array().unwrap().len(), 1, "{json}");
        assert_eq!(json["matches"][0]["id"], id.as_str());
        assert_eq!(json["matches"][0]["kind"], *word);
    }
    // A word of every note is found in all six, after the other kinds.
    let all = with(&repo.path, None, None, &["search", "is here"]);
    assert_eq!(all.code, 0, "{}", all.stderr);
    let found: Vec<&str> = all
        .stdout
        .lines()
        .filter(|line| !line.starts_with("hit "))
        .filter_map(|line| line.split_whitespace().nth(1))
        .collect();
    let want: Vec<&str> = made.iter().map(|(_, id)| id.as_str()).collect();
    assert_eq!(found, want);
    assert_eq!(state_of(&repo.path), before, "search wrote");
}

#[test]
fn search_reports_the_strays_of_the_note_types_and_a_note_type_is_not_a_search_type() {
    let repo = seeded();
    let commit = repo.git(&["rev-parse", "refs/minifactory/missions/MIS-0001"]);
    for reference in ["debts/DBT-0007", "alerts/ALR-0007"] {
        repo.git(&[
            "update-ref",
            &format!("refs/minifactory/{reference}"),
            &commit,
        ]);
    }
    let run = with(&repo.path, None, None, &["search", "nothing-matches"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    for reference in ["debts/DBT-0007", "alerts/ALR-0007"] {
        assert!(
            run.stdout
                .lines()
                .any(|line| line.starts_with(&format!("stray refs/minifactory/{reference} "))),
            "{}",
            run.stdout
        );
    }
    // The parser takes the entity types of `list` only.
    let run = with(&repo.path, None, None, &["search", "x", "--type", "debts"]);
    assert_eq!(run.code, 2);
    let run = with(&repo.path, None, None, &["list", "debts"]);
    assert_eq!(run.code, 2);
}

// MIS-0080 milestone 5: `notes` reads the question as a seventh type.

/// The questions of `fixture`: the human's QST-0001 at the project, open, linked to MIS-0001;
/// a coder's QST-0002 at MIS-0002, blocking; its QST-0003, not blocking; and the human's
/// QST-0004 at MIS-0001, answered. Also NTE-0001, a note at MIS-0001.
fn with_questions() -> Repo {
    let repo = seeded();
    let store = repo.store();
    let coder = session(&store, MissionId::new(2), Role::Coder, &[]).to_string();
    let human = |args: &[&str]| {
        let run = with(&repo.path, None, None, args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        run
    };
    human(&[
        "note", "write", "note", "--title", "A note", "--scope", "MIS-0001",
    ]);
    next_second();
    human(&[
        "question",
        "ask",
        "Which way?\nA second line.",
        "--scope",
        "project",
        "--link",
        "MIS-0001",
    ]);
    for args in [
        &["question", "ask", "Blocking one?"][..],
        &["question", "ask", "Free one?", "--blocking", "false"],
    ] {
        let run = with(&repo.path, Some("coder"), Some(&coder), args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    }
    human(&["question", "ask", "Settled?", "--scope", "MIS-0001"]);
    human(&["answer", "QST-0004", "yes"]);
    repo
}

/// The rows of a plain listing that are questions, split into words.
fn question_rows(run: &Run) -> Vec<Vec<&str>> {
    run.stdout
        .lines()
        .filter(|line| line.starts_with("question "))
        .map(|line| line.split_whitespace().collect())
        .collect()
}

fn question_ids(run: &Run) -> Vec<String> {
    question_rows(run)
        .iter()
        .map(|row| row[1].to_owned())
        .collect()
}

/// Every id of a listing, whatever the type.
fn all_ids(run: &Run) -> Vec<String> {
    run.stdout
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter(|word| word.len() == 8 && word.as_bytes().get(3) == Some(&b'-'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn notes_lists_open_questions_among_the_live_notes_and_all_lists_the_answered_too() {
    let repo = with_questions();
    let before = state_of(&repo.path);
    let run = listing(&repo, &[]);
    assert_eq!(
        all_ids(&run),
        ["NTE-0001", "QST-0001", "QST-0002", "QST-0003"],
        "{}",
        run.stdout
    );
    let all = listing(&repo, &["--all"]);
    assert_eq!(
        all_ids(&all),
        ["NTE-0001", "QST-0001", "QST-0002", "QST-0003", "QST-0004"]
    );
    let questions = listing(&repo, &["--type", "question"]);
    assert_eq!(
        question_ids(&questions),
        ["QST-0001", "QST-0002", "QST-0003"]
    );
    let answered = listing(&repo, &["--type", "question", "--status", "answered"]);
    assert_eq!(question_ids(&answered), ["QST-0004"]);
    let open = listing(&repo, &["--type", "question", "--status", "open"]);
    assert_eq!(question_ids(&open), ["QST-0001", "QST-0002", "QST-0003"]);
    // A status of no type given: `answered` is a question's, `open` is a note's too.
    let answered = listing(&repo, &["--status", "answered"]);
    assert_eq!(all_ids(&answered), ["QST-0004"]);
    let open = listing(&repo, &["--status", "open"]);
    assert_eq!(
        all_ids(&open),
        ["NTE-0001", "QST-0001", "QST-0002", "QST-0003"]
    );
    assert_eq!(state_of(&repo.path), before, "notes wrote");
}

#[test]
fn a_status_a_type_lacks_is_a_usage_error_for_the_question_and_for_the_others() {
    let repo = with_questions();
    for (args, named) in [
        (&["--type", "debt", "--status", "answered"][..], "debt"),
        (&["--type", "note", "--status", "answered"], "note"),
        (&["--type", "question", "--status", "raised"], "question"),
        (&["--type", "question", "--status", "closed"], "question"),
        (&["--type", "question", "--status", "fixed"], "question"),
    ] {
        let mut all = vec!["notes"];
        all.extend_from_slice(args);
        let run = with(&repo.path, None, None, &all);
        let line = run.assert_usage_error();
        assert!(line.contains(named), "{all:?}: {line}");
        assert_eq!(run.stdout, "");
    }
}

#[test]
fn a_question_row_is_type_id_status_scope_author_written_blocking_then_the_first_line() {
    let repo = with_questions();
    let run = listing(&repo, &["--all", "--type", "question"]);
    let rows = question_rows(&run);
    assert_eq!(rows.len(), 4, "{}", run.stdout);
    let expected = [
        (
            "QST-0001",
            "open",
            "project",
            "human",
            "false",
            "Which way?",
        ),
        (
            "QST-0002",
            "open",
            "MIS-0002",
            "coder",
            "true",
            "Blocking one?",
        ),
        (
            "QST-0003",
            "open",
            "MIS-0002",
            "coder",
            "false",
            "Free one?",
        ),
        (
            "QST-0004", "answered", "MIS-0001", "human", "false", "Settled?",
        ),
    ];
    for (row, (id, status, scope, author, blocking, title)) in rows.iter().zip(expected) {
        assert_eq!(row[0], "question");
        assert_eq!(row[1], id);
        assert_eq!(row[2], status);
        assert_eq!(row[3], scope);
        assert_eq!(row[4], author);
        assert!(is_time(row[5]), "{row:?}");
        assert_eq!(row[6], blocking, "{row:?}");
        assert_eq!(row[7..].join(" "), title, "{row:?}");
    }
    // Rows of the other types keep their shape beside it.
    let all = listing(&repo, &[]);
    let note: Vec<&str> = all
        .stdout
        .lines()
        .find(|line| line.starts_with("note "))
        .unwrap()
        .split_whitespace()
        .collect();
    assert_eq!(note[..5], ["note", "NTE-0001", "open", "MIS-0001", "human"]);
    assert_eq!(note[6..].join(" "), "A note");
}

#[test]
fn questions_come_in_written_order_among_the_notes() {
    let repo = with_questions();
    let run = listing(&repo, &["--all"]);
    let times: Vec<&str> = run
        .stdout
        .lines()
        .filter_map(|line| line.split_whitespace().find(|word| is_time(word)))
        .collect();
    assert_eq!(times.len(), 5);
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
    // The note was written a second before the first question.
    assert_eq!(all_ids(&run)[0], "NTE-0001");
}

#[test]
fn the_json_of_a_question_has_blocking_as_a_boolean() {
    let repo = with_questions();
    let run = listing(&repo, &["--json", "--all", "--type", "question"]);
    let values = run.json_lines();
    assert_eq!(values.len(), 4);
    let first = &values[0];
    assert_eq!(first["id"], "QST-0001");
    assert_eq!(first["type"], "question");
    assert_eq!(first["status"], "open");
    assert_eq!(first["title"], "Which way?");
    assert_eq!(first["scope"], "project");
    assert_eq!(first["author"], "human");
    assert_eq!(first["session"], serde_json::Value::Null);
    assert_eq!(first["blocking"], serde_json::Value::Bool(false));
    assert_eq!(first["links"], serde_json::json!(["MIS-0001"]));
    assert!(first["written_at"].is_u64(), "{first}");
    let blocking: Vec<&serde_json::Value> = values.iter().map(|value| &value["blocking"]).collect();
    assert_eq!(
        blocking,
        [
            &serde_json::Value::Bool(false),
            &serde_json::Value::Bool(true),
            &serde_json::Value::Bool(false),
            &serde_json::Value::Bool(false)
        ]
    );
    assert_eq!(values[1]["author"], "coder");
    assert!(values[1]["session"].is_string(), "{}", values[1]);
    assert_eq!(values[3]["status"], "answered");
    // The other types' objects do not gain the key.
    let notes = listing(&repo, &["--json", "--type", "note"]).json_lines();
    assert!(notes[0].get("blocking").is_none(), "{}", notes[0]);
}

#[test]
fn blocking_keeps_the_questions_with_that_value_and_drops_every_other_type() {
    let repo = with_questions();
    let run = listing(&repo, &["--blocking", "false"]);
    assert_eq!(all_ids(&run), ["QST-0001", "QST-0003"]);
    let run = listing(&repo, &["--blocking", "true"]);
    assert_eq!(all_ids(&run), ["QST-0002"]);
    let run = listing(&repo, &["--blocking", "false", "--all"]);
    assert_eq!(all_ids(&run), ["QST-0001", "QST-0003", "QST-0004"]);
    let run = listing(&repo, &["--type", "question", "--blocking", "true"]);
    assert_eq!(all_ids(&run), ["QST-0002"]);
    // It combines with the scope and the status.
    let run = listing(&repo, &["--blocking", "false", "--scope", "MIS-0002"]);
    assert_eq!(all_ids(&run), ["QST-0003"]);
    let run = listing(&repo, &["--blocking", "false", "--status", "answered"]);
    assert_eq!(all_ids(&run), ["QST-0004"]);
    // Another property option drops the questions: they have no such property.
    let run = listing(&repo, &["--level", "warning"]);
    assert_eq!(question_ids(&run), Vec::<String>::new());
}

#[test]
fn blocking_with_another_type_or_another_value_is_a_usage_error() {
    let repo = with_questions();
    let before = state_of(&repo.path);
    for (args, expected) in [
        (
            &["--type", "risk", "--blocking", "true"][..],
            "severity, actor",
        ),
        (
            &["--type", "debt", "--blocking", "false"],
            "priority, effort",
        ),
        (&["--type", "note", "--blocking", "true"], "no properties"),
        (&["--blocking", "maybe"], "maybe"),
        (&["--blocking", "TRUE"], "TRUE"),
        (&["--type", "question", "--blocking", ""], "blocking"),
        (&["--type", "question", "--severity", "high"], "blocking"),
        (&["--type", "question", "--level", "warning"], "blocking"),
    ] {
        let mut all = vec!["notes"];
        all.extend_from_slice(args);
        let run = with(&repo.path, None, None, &all);
        let line = run.assert_usage_error();
        assert!(line.contains(expected), "{all:?}: {line}");
        assert_eq!(run.stdout, "");
    }
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn scope_and_for_keep_the_questions_that_match() {
    let repo = with_questions();
    let run = listing(&repo, &["--scope", "project"]);
    assert_eq!(all_ids(&run), ["QST-0001"]);
    let run = listing(&repo, &["--scope", "MIS-0002", "--type", "question"]);
    assert_eq!(question_ids(&run), ["QST-0002", "QST-0003"]);

    let repo = Repo::new();
    touching(&repo, "First", &["crates/a/**"]);
    let ask = |text: &str, links: &[&str]| {
        let mut args = vec!["question", "ask", text, "--scope", "project"];
        for link in links {
            args.extend(["--link", link]);
        }
        let run = with(&repo.path, None, None, &args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    };
    ask("Matching?", &["crates/a/src/lib.rs@abcdef1"]);
    ask(
        "Second link matches?",
        &["README.md@abcdef1", "crates/a/x.rs@abcdef1"],
    );
    ask("Elsewhere?", &["crates/b/src/lib.rs@abcdef1"]);
    ask("Entity only?", &["MIS-0001"]);
    ask("No link?", &[]);
    let run = listing(&repo, &["--for", "MIS-0001"]);
    assert_eq!(all_ids(&run), ["QST-0001", "QST-0002"]);
    let run = listing(&repo, &["--for", "MIS-0001", "--blocking", "false"]);
    assert_eq!(all_ids(&run), ["QST-0001", "QST-0002"]);
}

#[test]
fn a_question_is_not_written_by_note_write_and_the_notes_commands_leave_it_alone() {
    let repo = with_questions();
    let before = state_of(&repo.path);
    let run = with(
        &repo.path,
        None,
        None,
        &[
            "note", "write", "question", "--title", "T", "--scope", "project",
        ],
    );
    run.assert_usage_error();
    // `note` keeps refusing a question's identifier as before.
    for mv in ["fix", "archive", "close"] {
        let run = with(&repo.path, None, None, &["note", mv, "QST-0001"]);
        assert_eq!(run.code, 1, "{mv}: {}", run.stderr);
    }
    assert_eq!(state_of(&repo.path), before);
}

// MIS-0084 milestone 2: writing at an initiative.

/// The identifier a successful `note write` printed.
fn written_id(run: &Run) -> String {
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}

#[test]
fn the_human_writes_each_type_at_an_active_initiative_and_the_line_and_json_carry_it() {
    let repo = with_initiatives();
    for kind in &TYPES {
        for (number, initiative) in [(1, "INI-0001"), (2, "INI-0002")] {
            let args = write_args(kind, initiative, "At an initiative");
            let run = with(&repo.path, None, None, &args);
            assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
            let id = format!("{}-{number:04}", kind.prefix);
            assert_eq!(
                run.stdout.trim_end(),
                format!(
                    "{} {id} {} {initiative} At an initiative",
                    kind.word, kind.first
                )
            );
            assert_eq!(
                scope_of(&repo, &id),
                NoteScope::Initiative(initiative.parse().unwrap())
            );
        }
        let mut args = write_args(kind, "INI-0001", "Json");
        args.push("--json");
        let run = with(&repo.path, None, None, &args);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(run.json()["scope"], "INI-0001", "{}", kind.word);
    }
}

#[test]
fn each_agent_role_writes_each_type_at_its_missions_initiative() {
    let repo = with_initiatives();
    let store = repo.store();
    for (marker, role) in AGENTS {
        let id = session(&store, MissionId::new(1), role, &[]);
        for kind in &TYPES {
            let mut args = write_args(kind, "INI-0001", "From a session");
            args.push("--json");
            let run = with(&repo.path, Some(marker), Some(&id.to_string()), &args);
            assert_eq!(run.code, 0, "{marker} {args:?}: {}", run.stderr);
            let value = run.json();
            assert_eq!(value["scope"], "INI-0001");
            assert_eq!(value["author"], marker);
            let note = value["id"].as_str().unwrap();
            assert_eq!(author_of(&repo, note), (role, Some(id)), "{note}");
            assert_eq!(
                scope_of(&repo, note),
                NoteScope::Initiative("INI-0001".parse().unwrap())
            );
        }
    }
}

#[test]
fn an_agent_is_refused_another_initiative_and_a_mission_that_names_none() {
    let repo = with_initiatives();
    let store = repo.store();
    // MIS-0001 names INI-0001, MIS-0003 names none, MIS-0004 names INI-0003.
    for (marker, role) in AGENTS {
        for (mission, initiative) in [(1, "INI-0002"), (3, "INI-0001"), (4, "INI-0001")] {
            let id = session(&store, MissionId::new(mission), role, &[]).to_string();
            for kind in &TYPES {
                let args = write_args(kind, initiative, "Elsewhere");
                let line = fails(&repo, 3, Some(marker), Some(&id), &args);
                assert!(line.contains(initiative), "{marker} {mission}: {line}");
            }
        }
    }
}

/// What an agent's refusal at an initiative that is not its mission's says of it (NB-0251).
const CAUSES: [(&str, &str); 4] = [
    ("INI-0099", "INI-0099 does not exist in this repository"),
    ("INI-0003", "INI-0003 is draft"),
    ("INI-0004", "INI-0004 is done"),
    ("INI-0005", "INI-0005 is abandoned"),
];

#[test]
fn an_agent_refused_an_initiative_is_told_it_is_missing_or_not_active() {
    let repo = with_initiatives();
    let store = repo.store();
    for (marker, role) in AGENTS {
        // MIS-0001 names INI-0001.
        let id = session(&store, MissionId::new(1), role, &[]).to_string();
        for kind in &TYPES {
            for (initiative, cause) in CAUSES {
                let args = write_args(kind, initiative, "Elsewhere");
                let line = fails(&repo, 3, Some(marker), Some(&id), &args);
                assert!(line.contains(cause), "{marker} {initiative}: {line}");
                if initiative == "INI-0099" {
                    assert!(line.contains("minifactory list initiatives"), "{line}");
                }
            }
            // An active initiative that is not its mission's keeps today's line.
            let args = write_args(kind, "INI-0002", "Elsewhere");
            let line = fails(&repo, 3, Some(marker), Some(&id), &args);
            assert!(line.contains("INI-0002"), "{marker}: {line}");
            assert!(!line.contains("INI-0002 is "), "{marker}: {line}");
        }
    }
}

#[test]
fn a_write_at_a_missing_or_not_active_initiative_exits_1_and_moves_no_counter() {
    let repo = with_initiatives();
    let store = repo.store();
    let cases = [
        ("INI-0099", "minifactory list initiatives"),
        ("INI-0003", "draft"),
        ("INI-0004", "done"),
        ("INI-0005", "abandoned"),
    ];
    let coder = session(&store, MissionId::new(4), Role::Coder, &[]).to_string();
    for kind in &TYPES {
        for (initiative, expected) in cases {
            let args = write_args(kind, initiative, "Refused");
            let line = fails(&repo, 1, None, None, &args);
            assert!(line.contains(expected), "{initiative}: {line}");
            assert!(line.contains(initiative), "{initiative}: {line}");
        }
        // An agent at the draft initiative its own mission names: the status refuses.
        let args = write_args(kind, "INI-0003", "Refused");
        let line = fails(&repo, 1, Some("coder"), Some(&coder), &args);
        assert!(line.contains("draft"), "{line}");
    }
    // Nothing was allocated by any of them.
    let run = with(
        &repo.path,
        None,
        None,
        &write_args(&TYPES[0], "INI-0001", "First"),
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(written_id(&run), "DBT-0001");
}

#[test]
fn a_reviewer_moves_a_debt_at_an_initiative_to_the_project() {
    let repo = with_initiatives();
    let args = write_args(&TYPES[0], "INI-0001", "Moves up");
    let run = with(&repo.path, None, None, &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let id = written_id(&run);
    let moved = with(
        &repo.path,
        Some("reviewer"),
        None,
        &["note", "move-to-project", &id],
    );
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    assert_eq!(scope_of(&repo, &id), NoteScope::Project);
    // Already at the project: the model refuses a second move.
    let again = with(
        &repo.path,
        Some("reviewer"),
        None,
        &["note", "move-to-project", &id],
    );
    assert_eq!(again.code, 1, "{}", again.stderr);
}

// MIS-0084 milestone 3: reading at an initiative.

/// The lines of `notes` with `args` whose first word is a note type or `question`.
fn note_lines(repo: &Repo, args: &[&str]) -> Vec<Vec<String>> {
    listing(repo, args)
        .stdout
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|fields| fields.len() > 2 && fields[0] != "stray")
        .collect()
}

#[test]
fn notes_scope_names_an_initiative_and_keeps_its_notes_and_questions_only() {
    let repo = with_initiatives();
    let write = |word: &str, scope: &str, extra: &[&str]| -> String {
        let kind = kind_of(word);
        let mut args = write_args(kind, scope, "T");
        args.extend_from_slice(extra);
        let run = with(&repo.path, None, None, &args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        written_id(&run)
    };
    let trap = write("trap", "INI-0001", &[]);
    let alert = write("alert", "INI-0001", &[]);
    let debt_two = write("debt", "INI-0002", &[]);
    let at_project = write("note", "project", &[]);
    let at_mission = write("debt", "MIS-0001", &[]);
    let ask = |scope: &str| {
        let run = with(
            &repo.path,
            None,
            None,
            &["question", "ask", "Which?", "--scope", scope],
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        written_id_of_question(&run)
    };
    let question = ask("INI-0001");
    let question_two = ask("INI-0002");
    let question_project = ask("project");

    let rows = note_lines(&repo, &["--scope", "INI-0001"]);
    let mut found: Vec<&str> = rows.iter().map(|row| row[1].as_str()).collect();
    found.sort_unstable();
    let mut want = vec![trap.as_str(), alert.as_str(), question.as_str()];
    want.sort_unstable();
    assert_eq!(found, want);
    for row in &rows {
        // `<type> <id> <status> <scope> ...`
        assert_eq!(row[3], "INI-0001", "{row:?}");
    }
    let json = listing(&repo, &["--scope", "INI-0001", "--json"]).json_lines();
    assert_eq!(json.len(), 3);
    assert!(
        json.iter().all(|row| row["scope"] == "INI-0001"),
        "{json:?}"
    );
    // The other scopes keep what they kept.
    let other = |scope: &str| -> Vec<String> {
        let mut ids: Vec<String> = note_lines(&repo, &["--scope", scope])
            .iter()
            .map(|row| row[1].clone())
            .collect();
        ids.sort();
        ids
    };
    assert_eq!(other("INI-0002"), sorted(vec![debt_two, question_two]));
    assert_eq!(other("project"), sorted(vec![at_project, question_project]));
    assert_eq!(other("MIS-0001"), vec![at_mission]);
    assert!(other("INI-0003").is_empty());
}

/// The identifier a successful `question ask` printed.
fn written_id_of_question(run: &Run) -> String {
    run.stdout.split_whitespace().nth(1).unwrap().to_owned()
}
