//! MIS-0081 milestones 2 and 3: `note import`, through the binary. The human imports the
//! last save of the drive named `notebook` once, each old note file becoming one typed
//! note at the project scope; a second run writes nothing, a note left in its first
//! status is completed, and `--dry-run` writes nothing at all.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::common::*;
use crate::drive::{code_commit, folder};

const NOTEBOOK: &str = "DRV-0001";
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/notebook");
const AGENTS: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// Every fixture file, by name, in path order.
fn fixture_files() -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(FIXTURES)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_name().unwrap().to_str().unwrap().to_owned(),
                std::fs::read(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

/// The name of the fixture of old note `NB-<number>`.
fn name_of(number: &str) -> String {
    let prefix = format!("NB-{number}-");
    fixture_files()
        .into_iter()
        .map(|(name, _)| name)
        .find(|name| name.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no fixture {prefix}"))
}

/// What each fixture that is a note becomes: old number, type, status and title.
const PLANNED: [(&str, &str, &str, &str); 25] = [
    ("0001", "note", "archived", "Ids used as folder names"),
    (
        "0017",
        "note",
        "archived",
        "Each worktree needs its own target dir",
    ),
    (
        "0018",
        "note",
        "archived",
        "A new test must fail on the old code",
    ),
    (
        "0025",
        "note",
        "open",
        "Ctrl c during a push leaves the store locked",
    ),
    (
        "0035",
        "note",
        "archived",
        "A mistyped role marker is the human",
    ),
    (
        "0055",
        "trap",
        "obsolete",
        "A lone carriage return in a body is not a line break",
    ),
    ("0057", "defect", "fixed", "Help into a closed pipe panics"),
    (
        "0058",
        "risk",
        "mitigated",
        "A role marker not exactly a role is the human",
    ),
    (
        "0061",
        "question",
        "answered",
        "Commands without an actor ignore a malformed marker",
    ),
    (
        "0069",
        "question",
        "answered",
        "Milestone 1 says each section is the heading a bla",
    ),
    (
        "0079",
        "trap",
        "obsolete",
        "A mission that adds an entitykind variant in its m",
    ),
    (
        "0095",
        "debt",
        "open",
        "Save warnings are shown only when run ends",
    ),
    (
        "0109",
        "debt",
        "fixed",
        "Worktree repeats the restore of drive restore",
    ),
    (
        "0125",
        "debt",
        "obsolete",
        "The fake agent writes two log formats",
    ),
    ("0134", "debt", "fixed", "The run end test has no drive"),
    (
        "0138",
        "debt",
        "fixed",
        "The view tests cwd guard is not restored on panic",
    ),
    (
        "0144",
        "risk",
        "obsolete",
        "The ref guard reads arguments passed by a variable",
    ),
    (
        "0146",
        "question",
        "open",
        "Four signal tests failed once under load",
    ),
    (
        "0151",
        "trap",
        "active",
        "An opened project footer says q quit",
    ),
    (
        "0185",
        "question",
        "answered",
        "View shows running with no live session",
    ),
    (
        "0209",
        "debt",
        "fixed",
        "Release refusal on a mission not held",
    ),
    ("0211", "debt", "fixed", "A coder is never resumed"),
    (
        "0212",
        "note",
        "open",
        "Mission touches and unbuildable commits",
    ),
    ("0221", "defect", "open", "Run prints a mission title twice"),
    ("0226", "risk", "open", "Waiting missions told by id prefix"),
];

/// The count line a run of the fixtures ends with.
const FIXTURES_DONE: &str = "import DRV-0001 done imported 25 completed 0 already 0 skipped 2";

/// The human creates the notebook, written by the reviewer.
fn create_notebook(dir: &Path) {
    step(
        dir,
        &[
            "drive",
            "create",
            "--name",
            "notebook",
            "--scope",
            "shared",
            "--lifetime",
            "permanent",
            "--layout",
            "free",
            "--writer",
            "reviewer",
        ],
    );
}

/// Puts `files` in the notebook's folder and saves it.
fn save(dir: &Path, files: &[(String, Vec<u8>)]) {
    let here = folder(dir, NOTEBOOK);
    std::fs::create_dir_all(&here).unwrap();
    for (name, bytes) in files {
        std::fs::write(here.join(name), bytes).unwrap();
    }
    step(dir, &["drive", "save", NOTEBOOK]);
}

/// A repository whose notebook, DRV-0001, holds `files` in its last save.
fn notebook_with(files: &[(String, Vec<u8>)]) -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path);
    save(&repo.path, files);
    repo
}

fn with_fixtures() -> Repo {
    notebook_with(&fixture_files())
}

/// A synthetic note file.
fn synthetic(name: &str, text: &str) -> (String, Vec<u8>) {
    (name.to_owned(), text.as_bytes().to_vec())
}

/// A valid synthetic note: `NB-<number>`, open, with a one-line text.
fn open_note(number: &str, slug: &str) -> (String, Vec<u8>) {
    synthetic(
        &format!("NB-{number}-{slug}.md"),
        &format!("+++\nid = \"NB-{number}\"\nstatus = \"open\"\n+++\n\nText of {number}.\n"),
    )
}

/// A run that must exit 0, as the human.
fn import(repo: &Repo, extra: &[&str]) -> Run {
    let mut args = vec!["note", "import"];
    args.extend(extra);
    let run = repo.run(&args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    run
}

/// A run that must exit 0 and leave the repository as it was.
fn import_without_writing(repo: &Repo, extra: &[&str]) -> Run {
    let before = state_of(&repo.path);
    let run = import(repo, extra);
    assert_eq!(state_of(&repo.path), before, "{extra:?} wrote");
    run
}

fn lines(run: &Run) -> Vec<String> {
    run.stdout.lines().map(str::to_owned).collect()
}

/// Every note and question, as `notes --all --json` lists them.
fn listed(repo: &Repo) -> Vec<Value> {
    let run = repo.run(&["notes", "--all", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    run.json_lines()
}

/// The listed notes by the path of their drive link.
fn by_path(repo: &Repo) -> BTreeMap<String, Value> {
    let prefix = format!("{NOTEBOOK}:");
    let mut found = BTreeMap::new();
    for note in listed(repo) {
        for link in note["links"].as_array().unwrap() {
            if let Some(path) = link.as_str().unwrap().strip_prefix(&prefix) {
                let first = found.insert(path.to_owned(), note.clone());
                assert!(first.is_none(), "two notes link {path}");
            }
        }
    }
    found
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("no {key} in {value}"))
}

// The mapping, end to end.

#[test]
fn the_human_imports_each_fixture_as_one_typed_note_at_the_project_scope() {
    let repo = with_fixtures();
    let run = import(&repo, &[]);
    assert!(
        lines(&run).iter().any(|line| line == FIXTURES_DONE),
        "{}",
        run.stdout
    );
    let notes = by_path(&repo);
    assert_eq!(notes.len(), 25, "one note for each importable fixture");
    assert_eq!(listed(&repo).len(), 25, "and no other");
    for (number, kind, status, title) in PLANNED {
        let name = name_of(number);
        let note = notes
            .get(&name)
            .unwrap_or_else(|| panic!("no note for {name}"));
        assert_eq!(text(note, "type"), kind, "{name}");
        assert_eq!(text(note, "status"), status, "{name}");
        assert_eq!(text(note, "title"), title, "{name}");
        assert_eq!(text(note, "scope"), "project", "{name}");
        assert_eq!(text(note, "author"), "human", "{name}");
        assert!(note["session"].is_null(), "{name}");
        // The drive link first, then the code link when the file and commit make one.
        let links = note["links"].as_array().unwrap();
        assert_eq!(links[0], format!("{NOTEBOOK}:{name}"), "{name}");
        let wants_code = number != "0017" && number != "0018";
        assert_eq!(
            links.len(),
            if wants_code { 2 } else { 1 },
            "{name}: {links:?}"
        );
        if kind == "question" {
            assert_eq!(note["blocking"], false, "{name}");
        }
    }
}

#[test]
fn every_note_written_by_one_run_has_the_time_of_the_import() {
    let repo = with_fixtures();
    import(&repo, &[]);
    let times: Vec<u64> = listed(&repo)
        .iter()
        .map(|note| note["written_at"].as_u64().unwrap())
        .collect();
    assert_eq!(times.len(), 25);
    assert!(times.iter().all(|time| *time == times[0]), "{times:?}");
}

#[test]
fn each_move_records_its_reason_or_answer_and_the_human_as_its_author() {
    let repo = with_fixtures();
    import(&repo, &[]);
    let notes = by_path(&repo);
    let shown = |number: &str| {
        let note = &notes[&name_of(number)];
        let run = repo.run(&["show", text(note, "id"), "--json"]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        run.json()
    };
    // A fixed trap is obsolete, with the reason; so is an obsolete one.
    let trap = shown("0055");
    assert_eq!(
        trap["snapshot"]["record"]["reason"],
        "fixed in the notebook as NB-0055"
    );
    assert_eq!(trap["snapshot"]["record"]["by"], "human");
    assert_eq!(
        shown("0079")["snapshot"]["record"]["reason"],
        "obsolete in the notebook as NB-0079"
    );
    // A debt, a defect and a risk that were obsolete carry the reason too.
    for number in ["0125", "0144"] {
        assert_eq!(
            shown(number)["snapshot"]["record"]["reason"],
            format!("obsolete in the notebook as NB-{number}")
        );
    }
    // A fixed debt is fixed, a fixed risk mitigated, a note archived.
    assert_eq!(shown("0109")["snapshot"]["status"], "fixed");
    assert_eq!(shown("0058")["snapshot"]["status"], "mitigated");
    assert_eq!(shown("0001")["snapshot"]["status"], "archived");
    // A question's answer is its disposition, or the line of the move.
    assert_eq!(
        shown("0185")["snapshot"]["answer"]["text"],
        "fixed by MIS-0063 (62a5dda)"
    );
    assert_eq!(
        shown("0061")["snapshot"]["answer"]["text"],
        "fixed in the notebook as NB-0061"
    );
    assert_eq!(
        shown("0069")["snapshot"]["answer"]["text"],
        "obsolete in the notebook as NB-0069"
    );
    // An open question is not answered.
    assert!(shown("0146")["snapshot"]["answer"].is_null());
}

#[test]
fn the_body_keeps_the_text_and_adds_the_old_identifier_and_the_fields_with_no_place() {
    let repo = with_fixtures();
    import(&repo, &[]);
    let notes = by_path(&repo);
    let body = |number: &str| {
        let note = &notes[&name_of(number)];
        let run = repo.run(&["show", text(note, "id"), "--json"]);
        run.json()["body"].as_str().unwrap().to_owned()
    };
    let trap = body("0055");
    assert!(trap.starts_with("`search` splits bodies with"), "{trap}");
    assert!(trap.contains("\n\nnotebook: NB-0055\nsource: MIS-0011 review 1, note 1\nkind: trap\nactor: plausible misuse\nevidence: reproduced"), "{trap}");
    let review = body("0017");
    assert!(
        review.ends_with("\nfile: review method\ncommit: review-2 and review-3"),
        "{review}"
    );
    let evidence = body("0209");
    assert!(
        evidence.ends_with("\ndisposition: fixed by MIS-0065 at 9d74630"),
        "{evidence}"
    );
}

#[test]
fn a_defect_and_a_risk_keep_the_properties_the_model_accepts() {
    let repo = with_fixtures();
    import(&repo, &[]);
    let notes = by_path(&repo);
    let property = |number: &str, key: &str| notes[&name_of(number)][key].clone();
    // NB-0057 is a defect: both. NB-0221 keeps the actor only. NB-0058 and NB-0144 are
    // risks with an actor. NB-0226 has neither value in the model's words.
    assert_eq!(property("0057", "evidence"), "reproduced");
    assert_eq!(property("0057", "actor"), "normal use");
    assert!(property("0221", "evidence").is_null());
    assert_eq!(property("0221", "actor"), "normal use");
    assert_eq!(property("0058", "actor"), "plausible misuse");
    assert_eq!(property("0144", "actor"), "crafted");
    assert!(property("0226", "actor").is_null());
    // Severity, effort and priority are never filled.
    for note in notes.values() {
        for key in ["severity", "effort", "priority"] {
            assert!(note.get(key).is_none_or(Value::is_null), "{key} in {note}");
        }
    }
}

// The output.

/// What each path of `notes` is: identifier, type and status, from the listing.
fn identity(repo: &Repo) -> BTreeMap<String, String> {
    by_path(repo)
        .into_iter()
        .map(|(path, note)| {
            let line = format!(
                "{} {} {}",
                text(&note, "id"),
                text(&note, "type"),
                text(&note, "status")
            );
            (path, line)
        })
        .collect()
}

#[test]
fn plain_output_has_one_line_per_file_in_path_order_then_the_count_line() {
    let repo = with_fixtures();
    let run = import(&repo, &[]);
    let found = lines(&run);
    let identity = identity(&repo);
    let mut expected: Vec<String> = Vec::new();
    for (name, _) in fixture_files() {
        match identity.get(&name) {
            Some(who) => expected.push(format!("imported {name} {who}")),
            None => expected.push(String::new()),
        }
    }
    assert_eq!(found.len(), 27 + 1, "{}", run.stdout);
    for (line, want) in found.iter().zip(&expected) {
        if want.is_empty() {
            assert!(line.starts_with("skipped "), "{line}");
        } else {
            assert_eq!(line, want);
        }
    }
    assert_eq!(found.last().unwrap(), FIXTURES_DONE);
    // Path order: the files are named in byte order.
    let paths: Vec<&str> = found[..27]
        .iter()
        .map(|line| line.split(' ').nth(1).unwrap())
        .collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted);
}

#[test]
fn a_skipped_line_names_the_path_and_the_reason() {
    let repo = with_fixtures();
    let run = import(&repo, &[]);
    for name in ["README.md", "TRIAGE-2026-11-27.md"] {
        let line = lines(&run)
            .into_iter()
            .find(|line| line.starts_with(&format!("skipped {name} ")))
            .unwrap_or_else(|| panic!("no skipped line for {name}: {}", run.stdout));
        assert!(line.contains("no front matter"), "{line}");
    }
}

#[test]
fn the_json_holds_the_drive_the_counts_and_one_object_per_file() {
    let repo = with_fixtures();
    let run = import(&repo, &["--json"]);
    let json = run.json();
    assert_eq!(json["drive"], NOTEBOOK);
    assert_eq!(json["dry_run"], false);
    assert_eq!(json["imported"], 25);
    assert_eq!(json["completed"], 0);
    assert_eq!(json["already"], 0);
    assert_eq!(json["skipped"], 2);
    let files = json["files"].as_array().unwrap();
    assert_eq!(files.len(), 27);
    let identity = identity(&repo);
    for file in files {
        let path = text(file, "path");
        let keys: Vec<&str> = file
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            ["id", "outcome", "path", "reason", "status", "type"],
            "{file}"
        );
        match identity.get(path) {
            Some(who) => {
                assert_eq!(text(file, "outcome"), "imported");
                let mut parts = who.split(' ');
                assert_eq!(text(file, "id"), parts.next().unwrap());
                assert_eq!(text(file, "type"), parts.next().unwrap());
                assert_eq!(text(file, "status"), parts.next().unwrap());
                assert!(file["reason"].is_null(), "{file}");
            }
            None => {
                assert_eq!(text(file, "outcome"), "skipped");
                assert!(file["id"].is_null() && file["type"].is_null() && file["status"].is_null());
                assert!(text(file, "reason").contains("no front matter"), "{file}");
            }
        }
    }
    let paths: Vec<&str> = files.iter().map(|file| text(file, "path")).collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted);
}

#[test]
fn the_human_form_holds_the_count_line_and_the_skipped_lines_only() {
    let repo = with_fixtures();
    let run = run_form(&repo.path, "human", &["note", "import"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = &run.stdout;
    assert!(out.contains(FIXTURES_DONE), "{out}");
    assert_eq!(out.matches("skipped README.md ").count(), 1, "{out}");
    assert_eq!(
        out.matches("skipped TRIAGE-2026-11-27.md ").count(),
        1,
        "{out}"
    );
    assert!(out.contains("→ minifactory notes --all"), "{out}");
    // The imported files are not listed: the notes are.
    assert!(!out.contains("NB-0001"), "{out}");
    assert!(!out.contains("NB-0055"), "{out}");
    assert_eq!(out.lines().count(), 4, "{out}");
}

#[test]
fn with_an_authority_the_plain_output_ends_with_the_unsent_lines() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    std::fs::write(pair.a.join("README.md"), "code\n").unwrap();
    git(&pair.a, &["add", "README.md"]);
    git(&pair.a, &["commit", "-q", "-m", "code"]);
    create_notebook(&pair.a);
    save(
        &pair.a,
        &[open_note("0900", "first"), open_note("0901", "second")],
    );
    let run = step_unfiltered(&pair.a, &["note", "import"]);
    let found = lines(&run);
    let count = found
        .iter()
        .position(|line| line.starts_with("import "))
        .unwrap();
    assert_eq!(
        found[count],
        "import DRV-0001 done imported 2 completed 0 already 0 skipped 0"
    );
    assert!(found[count + 1].starts_with("unsent "), "{found:?}");
    assert_eq!(found[count + 2], "next minifactory sync");
    assert_eq!(found.len(), count + 3, "{found:?}");
    // The JSON says it was not sent.
    let json = run_in(&pair.a, &["note", "import", "--json"]).json();
    assert_eq!(json["sent"], false);
}

/// A write run as the human, which must exit 0, with every line kept.
fn step_unfiltered(dir: &Path, args: &[&str]) -> Run {
    let run = run_in(dir, args);
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    run
}

fn run_in(dir: &Path, args: &[&str]) -> Run {
    run(dir, args)
}

// A skip writes nothing.

#[test]
fn a_drive_holding_only_skipped_files_is_left_as_it_was() {
    let skipped = vec![
        synthetic("README.md", "No front matter.\n"),
        synthetic("binary.md", "+++\nid = \"NB-0900\"\n\u{1}\n+++\ntext\n"),
        (
            "not-utf8.md".to_owned(),
            b"+++\nid = \"NB-0901\"\nstatus = \"open\"\n+++\n\xff\xfe\n".to_vec(),
        ),
        synthetic("no-id.md", "+++\nstatus = \"open\"\n+++\n\ntext\n"),
        synthetic(
            "odd-key.md",
            "+++\nid = \"NB-0902\"\nstatus = \"open\"\nowner = \"x\"\n+++\n\ntext\n",
        ),
        synthetic(
            "empty.md",
            "+++\nid = \"NB-0903\"\nstatus = \"open\"\n+++\n\n\n",
        ),
        synthetic(
            "NB-0904-long.md",
            &format!(
                "+++\nid = \"NB-0904\"\nstatus = \"open\"\n+++\n\n{}\n",
                "x".repeat(2100)
            ),
        ),
    ];
    let repo = notebook_with(&skipped);
    let run = import_without_writing(&repo, &[]);
    let found = lines(&run);
    assert_eq!(found.len(), skipped.len() + 1, "{}", run.stdout);
    assert!(
        found[..skipped.len()]
            .iter()
            .all(|line| line.starts_with("skipped ")),
        "{found:?}"
    );
    assert_eq!(
        found.last().unwrap(),
        &format!(
            "import DRV-0001 done imported 0 completed 0 already 0 skipped {}",
            skipped.len()
        )
    );
    assert!(listed(&repo).is_empty());
    // No counter moved: the next note written by hand is the first of its type.
    let written = step(
        &repo.path,
        &[
            "note", "write", "note", "--title", "T", "--scope", "project",
        ],
    );
    assert!(written.stdout.contains("NTE-0001"), "{}", written.stdout);
}

#[test]
fn a_skipped_file_moves_no_counter_among_imported_ones() {
    let files = vec![
        open_note("0900", "first"),
        synthetic("README.md", "No front matter.\n"),
        open_note("0901", "second"),
    ];
    let repo = notebook_with(&files);
    import(&repo, &[]);
    let notes = by_path(&repo);
    assert_eq!(text(&notes["NB-0900-first.md"], "id"), "NTE-0001");
    assert_eq!(text(&notes["NB-0901-second.md"], "id"), "NTE-0002");
}

#[test]
fn a_second_file_with_an_id_met_earlier_is_skipped_naming_the_first() {
    let files = vec![
        open_note("0900", "first"),
        open_note("0900", "second"),
        open_note("0900", "third"),
    ];
    let repo = notebook_with(&files);
    let run = import(&repo, &[]);
    let found = lines(&run);
    assert!(
        found[0].starts_with("imported NB-0900-first.md NTE-0001 note open"),
        "{found:?}"
    );
    for (line, name) in found[1..3].iter().zip(["second", "third"]) {
        assert!(
            line.starts_with(&format!("skipped NB-0900-{name}.md ")),
            "{line}"
        );
        assert!(line.contains("NB-0900-first.md"), "{line}");
        assert!(line.contains("NB-0900"), "{line}");
    }
    assert_eq!(
        found.last().unwrap(),
        "import DRV-0001 done imported 1 completed 0 already 0 skipped 2"
    );
    let notes = by_path(&repo);
    assert_eq!(notes.len(), 1);
    assert!(notes.contains_key("NB-0900-first.md"));
}

#[test]
fn a_file_skipped_for_its_content_does_not_take_its_id_from_a_later_file() {
    let files = vec![
        synthetic(
            "NB-0900-a-empty.md",
            "+++\nid = \"NB-0900\"\nstatus = \"open\"\n+++\n\n",
        ),
        open_note("0900", "b-good"),
    ];
    let repo = notebook_with(&files);
    let run = import(&repo, &[]);
    assert!(
        lines(&run)[1].starts_with("imported NB-0900-b-good.md "),
        "{}",
        run.stdout
    );
}

#[test]
fn only_the_last_save_is_imported() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path);
    save(&repo.path, &[open_note("0900", "earlier")]);
    std::fs::remove_file(folder(&repo.path, NOTEBOOK).join("NB-0900-earlier.md")).unwrap();
    save(&repo.path, &[open_note("0901", "later")]);
    let run = import(&repo, &[]);
    assert!(
        run.stdout.contains("imported NB-0901-later.md"),
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("earlier"), "{}", run.stdout);
    assert_eq!(by_path(&repo).len(), 1);
}

#[test]
fn a_notebook_never_saved_has_nothing_to_import() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    create_notebook(&repo.path);
    let run = import_without_writing(&repo, &[]);
    assert_eq!(
        lines(&run),
        ["import DRV-0001 done imported 0 completed 0 already 0 skipped 0"]
    );
}

// The gate.

#[test]
fn each_agent_role_is_refused_inside_and_outside_a_repository_before_the_store_is_opened() {
    let repo = with_fixtures();
    let outside = repo.outside();
    for role in AGENTS {
        for (dir, place) in [(&repo.path, "inside"), (&outside, "outside")] {
            let before = state_of(&repo.path);
            let run = run_as(dir, role, &["note", "import"]);
            let line = run.assert_one_line_refusal();
            assert!(line.contains("note import"), "{role} {place}: {line}");
            assert!(line.contains("DEC-0010"), "{role} {place}: {line}");
            assert!(line.contains(role), "{role} {place}: {line}");
            assert_eq!(run.stdout, "", "{role} {place}");
            assert_eq!(state_of(&repo.path), before, "{role} {place} wrote");
        }
        // With --dry-run too: the gate is not about writing.
        let run = run_as(&repo.path, role, &["note", "import", "--dry-run"]);
        run.assert_one_line_refusal();
    }
    assert!(listed(&repo).is_empty());
}

#[test]
fn a_repository_with_no_drive_named_notebook_exits_one_and_writes_nothing() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    // A drive with another name does not count.
    step(
        &repo.path,
        &[
            "drive",
            "create",
            "--name",
            "scratch",
            "--scope",
            "shared",
            "--lifetime",
            "permanent",
            "--layout",
            "free",
            "--writer",
            "reviewer",
        ],
    );
    for extra in [&[][..], &["--dry-run"]] {
        let before = state_of(&repo.path);
        let mut args = vec!["note", "import"];
        args.extend(extra);
        let run = repo.run(&args);
        let line = run.assert_one_line_error();
        assert!(line.contains("no drive named notebook"), "{line}");
        assert_eq!(run.stdout, "", "{extra:?}");
        assert_eq!(state_of(&repo.path), before, "{extra:?} wrote");
    }
}

#[test]
fn an_empty_repository_with_no_drive_at_all_exits_one() {
    let repo = Repo::new();
    code_commit(&repo);
    step(&repo.path, &["init"]);
    let run = repo.run(&["note", "import"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("no drive named notebook"), "{line}");
}
