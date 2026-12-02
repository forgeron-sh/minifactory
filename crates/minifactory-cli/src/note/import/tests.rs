//! The mapping of an old note file to a planned typed note (MIS-0081 milestone 1). The
//! fixtures are real files of `work/notebook/`, copied byte for byte.

use std::path::PathBuf;

use minifactory_model::DriveId;
use minifactory_model::note::{Actor, Evidence, NoteLink, check_body, check_line};

use super::*;

const DRIVE: &str = "DRV-0001";

fn drive() -> DriveId {
    DRIVE.parse().unwrap()
}

fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/notebook")
}

/// The name and the text of the fixture of old note `NB-<number>`.
fn fixture(number: &str) -> (String, String) {
    let prefix = format!("NB-{number}-");
    let mut found = std::fs::read_dir(directory())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with(&prefix));
    let name = found
        .next()
        .unwrap_or_else(|| panic!("no fixture {prefix}"));
    assert!(found.next().is_none(), "two fixtures for {prefix}");
    let text = std::fs::read_to_string(directory().join(&name)).unwrap();
    (name, text)
}

/// A front matter value, read by scanning for its line: the fixtures hold no escape.
fn value(text: &str, key: &str) -> String {
    let front = text.split("+++\n").nth(1).unwrap();
    let prefix = format!("{key} = \"");
    let line = front
        .lines()
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no {key}"));
    line[prefix.len()..line.len() - 1].to_owned()
}

/// The text after the front matter, without its outer blank lines.
fn text_of(text: &str) -> String {
    text.splitn(3, "+++\n")
        .nth(2)
        .unwrap()
        .trim_matches('\n')
        .to_owned()
}

fn planned(number: &str) -> (Plan, String, String) {
    let (name, text) = fixture(number);
    let plan = super::plan(&name, text.as_bytes(), drive())
        .unwrap_or_else(|reason| panic!("{name} is skipped: {reason}"));
    (plan, name, text)
}

/// What a fixture must plan to, with the lines after its text spelled out.
struct Expect {
    number: &'static str,
    kind: Type,
    status: &'static str,
    moved: Option<Move>,
    title: &'static str,
    /// Each line after the text, in order, `notebook:` first.
    lines: Vec<String>,
    /// Whether the file and commit make a code link.
    code_link: bool,
    evidence: Option<Evidence>,
    actor: Option<Actor>,
}

fn base(number: &'static str, kind: Type, status: &'static str, title: &'static str) -> Expect {
    Expect {
        number,
        kind,
        status,
        moved: None,
        title,
        lines: vec![format!("notebook: NB-{number}")],
        code_link: true,
        evidence: None,
        actor: None,
    }
}

impl Expect {
    fn moved(mut self, moved: Move) -> Self {
        self.moved = Some(moved);
        self
    }

    fn line(mut self, line: &str) -> Self {
        self.lines.push(line.to_owned());
        self
    }

    /// A line copied from the file's own front matter, as `<key>: <value>`.
    fn field(self, key: &str, label: &str) -> Self {
        let (_, text) = fixture(self.number);
        let line = format!("{label}: {}", value(&text, key));
        self.line(&line)
    }

    fn no_code_link(mut self) -> Self {
        self.code_link = false;
        self
    }

    fn stores(mut self, evidence: Option<Evidence>, actor: Option<Actor>) -> Self {
        self.evidence = evidence;
        self.actor = actor;
        self
    }
}

fn obsolete(number: &str, old: &str) -> Move {
    Move::Obsolete(format!("{old} in the notebook as NB-{number}"))
}

fn answer(number: &str, old: &str) -> Move {
    Move::Answer(format!("{old} in the notebook as NB-{number}"))
}

/// Every fixture that is a note, with the plan the mapping of milestone 1 gives it.
fn expectations() -> Vec<Expect> {
    use Type::{Debt, Defect, Note, Question, Risk, Trap};
    vec![
        // No kind: a note; fixed and obsolete both archive it.
        base("0001", Note, "archived", "Ids used as folder names")
            .moved(Move::Archive)
            .field("source", "source"),
        // `file = "review method"` has whitespace: no code link, `file:` and `commit:`.
        base(
            "0017",
            Note,
            "archived",
            "Each worktree needs its own target dir",
        )
        .moved(Move::Archive)
        .field("source", "source")
        .field("file", "file")
        .field("commit", "commit")
        .no_code_link(),
        // A valid commit does not make a link without a usable file.
        base(
            "0018",
            Note,
            "archived",
            "A new test must fail on the old code",
        )
        .moved(Move::Archive)
        .field("source", "source")
        .field("file", "file")
        .field("commit", "commit")
        .no_code_link(),
        base(
            "0025",
            Note,
            "open",
            "Ctrl c during a push leaves the store locked",
        )
        .field("source", "source"),
        base(
            "0035",
            Note,
            "archived",
            "A mistyped role marker is the human",
        )
        .moved(Move::Archive)
        .field("source", "source")
        .field("fixed_by", "fixed by"),
        // A fixed trap is obsolete, with the reason; `none` disposition adds no line.
        base(
            "0055",
            Trap,
            "obsolete",
            "A lone carriage return in a body is not a line break",
        )
        .moved(obsolete("0055", "fixed"))
        .field("source", "source")
        .line("kind: trap")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base("0057", Defect, "fixed", "Help into a closed pipe panics")
            .moved(Move::Fix)
            .field("source", "source")
            .line("kind: defect")
            .field("fixed_by", "fixed by")
            .stores(Some(Evidence::Reproduced), Some(Actor::NormalUse)),
        // A risk stores its actor and keeps the evidence as a line.
        base(
            "0058",
            Risk,
            "mitigated",
            "A role marker not exactly a role is the human",
        )
        .moved(Move::Mitigate)
        .field("source", "source")
        .line("kind: risk")
        .field("evidence", "evidence")
        .field("fixed_by", "fixed by")
        .stores(None, Some(Actor::PlausibleMisuse)),
        base(
            "0061",
            Question,
            "answered",
            "Commands without an actor ignore a malformed marker",
        )
        .moved(answer("0061", "fixed"))
        .field("source", "source")
        .line("kind: question")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base(
            "0069",
            Question,
            "answered",
            "Milestone 1 says each section is the heading a bla",
        )
        .moved(answer("0069", "obsolete"))
        .field("source", "source")
        .line("kind: question")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        // The longest real body.
        base(
            "0079",
            Trap,
            "obsolete",
            "A mission that adds an entitykind variant in its m",
        )
        .moved(obsolete("0079", "obsolete"))
        .field("source", "source")
        .line("kind: trap")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base(
            "0095",
            Debt,
            "open",
            "Save warnings are shown only when run ends",
        )
        .field("source", "source")
        .line("kind: design")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base(
            "0109",
            Debt,
            "fixed",
            "Worktree repeats the restore of drive restore",
        )
        .moved(Move::Fix)
        .field("source", "source")
        .line("kind: refactor")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        // `actor = "none"` is not one of the model's: it stays a line.
        base(
            "0125",
            Debt,
            "obsolete",
            "The fake agent writes two log formats",
        )
        .moved(obsolete("0125", "obsolete"))
        .field("source", "source")
        .line("kind: smell")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base("0134", Debt, "fixed", "The run end test has no drive")
            .moved(Move::Fix)
            .field("source", "source")
            .line("kind: test")
            .field("actor", "actor")
            .field("evidence", "evidence"),
        base(
            "0138",
            Debt,
            "fixed",
            "The view tests cwd guard is not restored on panic",
        )
        .moved(Move::Fix)
        .field("source", "source")
        .line("kind: improvement")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        base(
            "0144",
            Risk,
            "obsolete",
            "The ref guard reads arguments passed by a variable",
        )
        .moved(obsolete("0144", "obsolete"))
        .field("source", "source")
        .line("kind: risk")
        .field("evidence", "evidence")
        .stores(None, Some(Actor::Crafted)),
        // An open question has no move.
        base(
            "0146",
            Question,
            "open",
            "Four signal tests failed once under load",
        )
        .field("source", "source")
        .line("kind: question")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        // An open trap is active.
        base(
            "0151",
            Trap,
            "active",
            "An opened project footer says q quit",
        )
        .field("source", "source")
        .line("kind: trap")
        .field("actor", "actor")
        .field("evidence", "evidence"),
        // A question's answer is its disposition.
        base(
            "0185",
            Question,
            "answered",
            "View shows running with no live session",
        )
        .moved(Move::Answer("fixed by MIS-0063 (62a5dda)".to_owned()))
        .field("source", "source")
        .line("kind: question")
        .field("actor", "actor")
        .field("evidence", "evidence")
        .field("disposition", "disposition"),
        base(
            "0209",
            Debt,
            "fixed",
            "Release refusal on a mission not held",
        )
        .moved(Move::Fix)
        .field("source", "source")
        .line("kind: wording")
        .field("actor", "actor")
        .field("evidence", "evidence")
        .field("disposition", "disposition"),
        base("0211", Debt, "fixed", "A coder is never resumed")
            .moved(Move::Fix)
            .field("source", "source")
            .line("kind: gap")
            .field("actor", "actor")
            .field("evidence", "evidence")
            .field("disposition", "disposition"),
        // `process` is a note; its disposition is not `none`, so it is the last line.
        base(
            "0212",
            Note,
            "open",
            "Mission touches and unbuildable commits",
        )
        .field("source", "source")
        .line("kind: process")
        .field("actor", "actor")
        .field("evidence", "evidence")
        .field("disposition", "disposition"),
        // Evidence that is not one of the model's stays a line, the actor is stored.
        base("0221", Defect, "open", "Run prints a mission title twice")
            .field("source", "source")
            .line("kind: defect")
            .field("evidence", "evidence")
            .field("disposition", "disposition")
            .stores(None, Some(Actor::NormalUse)),
        // `maintainer` and `read the code` are neither the model's: no property.
        base("0226", Risk, "open", "Waiting missions told by id prefix")
            .field("source", "source")
            .line("kind: risk")
            .field("actor", "actor")
            .field("evidence", "evidence")
            .field("disposition", "disposition"),
    ]
}

#[test]
fn each_fixture_plans_the_type_status_title_body_links_and_properties_of_the_mapping() {
    let expectations = expectations();
    assert_eq!(expectations.len(), 25, "one for each NB fixture");
    for expect in expectations {
        let (plan, name, text) = planned(expect.number);
        let id = format!("NB-{}", expect.number);
        let tag = &name;
        assert_eq!(plan.notebook_id, id, "{tag}");
        assert_eq!(plan.kind, expect.kind, "{tag}");
        assert_eq!(plan.status, expect.status, "{tag}");
        assert_eq!(plan.moved, expect.moved, "{tag}");
        assert_eq!(plan.title, expect.title, "{tag}");
        let body = format!("{}\n\n{}", text_of(&text), expect.lines.join("\n"));
        assert_eq!(plan.body, body, "{tag}");
        let mut links = vec![NoteLink::Drive {
            drive: drive(),
            path: name.clone(),
        }];
        if expect.code_link {
            links.push(NoteLink::Code {
                path: value(&text, "file"),
                commit: value(&text, "commit"),
            });
        }
        assert_eq!(plan.links, links, "{tag}");
        assert_eq!(plan.evidence, expect.evidence, "{tag}");
        assert_eq!(plan.actor, expect.actor, "{tag}");
    }
}

#[test]
fn every_fixture_that_is_a_note_is_covered_and_the_two_others_are_not_notes() {
    let covered: Vec<String> = expectations()
        .iter()
        .map(|expect| format!("NB-{}", expect.number))
        .collect();
    let mut on_disk: Vec<String> = std::fs::read_dir(directory())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("NB-"))
        .map(|name| name[..7].to_owned())
        .collect();
    on_disk.sort();
    assert_eq!(on_disk, covered);
    for name in ["README.md", "TRIAGE-2026-11-27.md"] {
        let text = std::fs::read(directory().join(name)).unwrap();
        let reason = super::plan(name, &text, drive()).unwrap_err();
        assert!(reason.contains("no front matter"), "{name}: {reason}");
    }
}

#[test]
fn the_plan_passes_the_models_own_checks_for_each_fixture() {
    for expect in expectations() {
        let (plan, name, _) = planned(expect.number);
        check_line("title", &plan.title).unwrap_or_else(|err| panic!("{name}: {err}"));
        check_body(&plan.body).unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

#[test]
fn the_longest_real_body_is_planned_under_the_limit() {
    let (plan, _, text) = planned("0079");
    assert!(text_of(&text).len() > 1300, "the fixture is the longest");
    assert!(plan.body.len() < 2048, "{} bytes", plan.body.len());
}

/// The type and the first status of a kind value, for each of the 13 (none included).
#[test]
fn each_kind_maps_to_its_type_and_each_old_status_to_its_target() {
    use Type::{Debt, Defect, Note, Question, Risk, Trap};
    let kinds: [(Option<&str>, Type); 13] = [
        (Some("defect"), Defect),
        (Some("risk"), Risk),
        (Some("trap"), Trap),
        (Some("question"), Question),
        (Some("design"), Debt),
        (Some("refactor"), Debt),
        (Some("smell"), Debt),
        (Some("improvement"), Debt),
        (Some("wording"), Debt),
        (Some("gap"), Debt),
        (Some("test"), Debt),
        (Some("process"), Note),
        (None, Note),
    ];
    // open, fixed, obsolete.
    let targets = |kind: Type| -> [&'static str; 3] {
        match kind {
            Debt | Defect => ["open", "fixed", "obsolete"],
            Risk => ["open", "mitigated", "obsolete"],
            Trap => ["active", "obsolete", "obsolete"],
            Note => ["open", "archived", "archived"],
            Question => ["open", "answered", "answered"],
        }
    };
    for (kind, expected) in kinds {
        for (index, old) in ["open", "fixed", "obsolete"].into_iter().enumerate() {
            let kind_line = kind.map_or_else(String::new, |kind| format!("kind = \"{kind}\"\n"));
            let text = format!(
                "+++\nid = \"NB-0900\"\nstatus = \"{old}\"\n{kind_line}+++\n\nA finding.\n"
            );
            let plan = super::plan("NB-0900-a-finding.md", text.as_bytes(), drive())
                .unwrap_or_else(|reason| panic!("{kind:?} {old}: {reason}"));
            assert_eq!(plan.kind, expected, "{kind:?} {old}");
            assert_eq!(plan.status, targets(expected)[index], "{kind:?} {old}");
            assert_eq!(plan.moved.is_some(), old != "open", "{kind:?} {old}");
            let reason = format!("{old} in the notebook as NB-0900");
            match (&plan.moved, expected) {
                (None, _) => {}
                (Some(Move::Fix), Debt | Defect) if old == "fixed" => {}
                (Some(Move::Mitigate), Risk) if old == "fixed" => {}
                (Some(Move::Archive), Note) => {}
                (Some(Move::Obsolete(found)), Debt | Defect | Risk | Trap) => {
                    assert_eq!(found, &reason, "{kind:?} {old}");
                }
                (Some(Move::Answer(found)), Question) => {
                    assert_eq!(found, &reason, "{kind:?} {old}");
                }
                (moved, _) => panic!("{kind:?} {old}: {moved:?}"),
            }
        }
    }
}

/// A synthetic file with `front` between the fences and `text` after them.
fn file(front: &str, text: &str) -> String {
    format!("+++\n{front}+++\n{text}")
}

const VALID: &str = "id = \"NB-0900\"\nstatus = \"open\"\n";

fn skipped(path: &str, bytes: &[u8]) -> String {
    super::plan(path, bytes, drive()).unwrap_err()
}

#[test]
fn each_skip_reason_of_the_closed_list_is_returned_for_its_file() {
    let cases: Vec<(&str, Vec<u8>, &str)> = vec![
        (
            "not UTF-8",
            b"+++\nid = \"NB-0900\"\n\xff\n+++\ntext\n".to_vec(),
            "UTF-8",
        ),
        ("no front matter", b"Just text.\n".to_vec(), "front matter"),
        (
            "not TOML",
            file("id = \"NB-0900\"\nstatus = open\n", "\ntext\n").into_bytes(),
            "TOML",
        ),
        (
            "no id",
            file("status = \"open\"\n", "\ntext\n").into_bytes(),
            "id",
        ),
        (
            "id not NB and four digits",
            file("id = \"MIS-0900\"\nstatus = \"open\"\n", "\ntext\n").into_bytes(),
            "MIS-0900",
        ),
        (
            "id of three digits",
            file("id = \"NB-900\"\nstatus = \"open\"\n", "\ntext\n").into_bytes(),
            "NB-900",
        ),
        (
            "id of five digits",
            file("id = \"NB-09000\"\nstatus = \"open\"\n", "\ntext\n").into_bytes(),
            "NB-09000",
        ),
        (
            "no status",
            file("id = \"NB-0900\"\n", "\ntext\n").into_bytes(),
            "status",
        ),
        (
            "status closed",
            file("id = \"NB-0900\"\nstatus = \"closed\"\n", "\ntext\n").into_bytes(),
            "closed",
        ),
        (
            "kind outside the 13",
            file(&format!("{VALID}kind = \"idea\"\n"), "\ntext\n").into_bytes(),
            "idea",
        ),
        (
            "key outside the list",
            file(&format!("{VALID}owner = \"x\"\n"), "\ntext\n").into_bytes(),
            "owner",
        ),
        (
            "a key that is not a string",
            file(&format!("{VALID}source = 3\n"), "\ntext\n").into_bytes(),
            "source",
        ),
        (
            "id that is not a string",
            file("id = 3\nstatus = \"open\"\n", "\ntext\n").into_bytes(),
            "id",
        ),
        ("no text", file(VALID, "\n\n  \n").into_bytes(), "text"),
    ];
    for (label, bytes, word) in cases {
        let reason = skipped("NB-0900-a-finding.md", &bytes);
        assert!(reason.contains(word), "{label}: {reason}");
        assert_eq!(reason.lines().count(), 1, "{label}: {reason}");
    }
}

#[test]
fn every_known_key_that_is_not_a_string_is_skipped_naming_it() {
    for key in [
        "source",
        "file",
        "commit",
        "kind",
        "actor",
        "evidence",
        "disposition",
        "fixed_by",
    ] {
        let bytes = file(&format!("{VALID}{key} = 3\n"), "\ntext\n");
        let reason = skipped("NB-0900-a-finding.md", bytes.as_bytes());
        assert!(reason.contains(key), "{key}: {reason}");
        assert!(reason.contains("string"), "{key}: {reason}");
    }
}

#[test]
fn each_key_of_the_closed_list_is_accepted() {
    let front = format!(
        "{VALID}source = \"s\"\nfile = \"a/b.rs\"\ncommit = \"abc1234\"\nkind = \"defect\"\nactor = \"crafted\"\nevidence = \"read only\"\ndisposition = \"none\"\nfixed_by = \"x\"\n"
    );
    let plan = super::plan(
        "NB-0900-a-finding.md",
        file(&front, "\ntext\n").as_bytes(),
        drive(),
    )
    .unwrap();
    assert_eq!(plan.kind, Type::Defect);
    assert_eq!(plan.evidence, Some(Evidence::ReadOnly));
    assert_eq!(plan.actor, Some(Actor::Crafted));
}

#[test]
fn a_file_with_no_text_after_its_front_matter_is_skipped() {
    for text in ["", "\n", "\n\n   \n\t\n"] {
        let reason = skipped("NB-0900-a-finding.md", file(VALID, text).as_bytes());
        assert!(reason.contains("no text"), "{text:?}: {reason}");
    }
}

#[test]
fn a_disposition_of_none_adds_no_line_and_any_other_is_the_last_line() {
    let with = |disposition: &str, extra: &str| {
        let front = format!("{VALID}disposition = \"{disposition}\"\n{extra}");
        super::plan(
            "NB-0900-a-finding.md",
            file(&front, "\ntext\n").as_bytes(),
            drive(),
        )
        .unwrap()
        .body
    };
    assert_eq!(with("none", ""), "text\n\nnotebook: NB-0900");
    assert_eq!(
        with("later", ""),
        "text\n\nnotebook: NB-0900\ndisposition: later"
    );
    // After `fixed by`, whatever the order of the keys.
    assert_eq!(
        with("later", "fixed_by = \"abc1234\"\nsource = \"s\"\n"),
        "text\n\nnotebook: NB-0900\nsource: s\nfixed by: abc1234\ndisposition: later"
    );
    // `None` and ` none` are not `none`.
    assert!(with("None", "").ends_with("disposition: None"));
}

#[test]
fn a_body_over_the_limit_is_skipped_with_the_models_message() {
    let long = "x".repeat(2100);
    let bytes = file(VALID, &format!("\n{long}\n"));
    let reason = skipped("NB-0900-a-finding.md", bytes.as_bytes());
    assert!(reason.contains("body"), "{reason}");
    assert!(reason.contains("over the 2048 allowed"), "{reason}");
    // One byte over the limit in the whole body, the notebook line included.
    let fits = 2048 - "\n\nnotebook: NB-0900".len();
    let ok = file(VALID, &format!("\n{}\n", "y".repeat(fits)));
    let plan = super::plan("NB-0900-a-finding.md", ok.as_bytes(), drive()).unwrap();
    assert_eq!(plan.body.len(), 2048);
    let over = file(VALID, &format!("\n{}\n", "y".repeat(fits + 1)));
    let reason = skipped("NB-0900-a-finding.md", over.as_bytes());
    assert!(reason.contains("2049 bytes"), "{reason}");
}

#[test]
fn a_control_character_in_the_text_is_skipped_with_the_models_message() {
    let reason = skipped(
        "NB-0900-a-finding.md",
        file(VALID, "\nhid\u{7}den\n").as_bytes(),
    );
    assert!(reason.contains("body"), "{reason}");
    assert!(reason.contains("control character"), "{reason}");
}

#[test]
fn the_title_is_the_slug_or_else_the_first_line_of_the_text() {
    let title = |path: &str, text: &str| {
        super::plan(path, file(VALID, text).as_bytes(), drive())
            .unwrap()
            .title
    };
    assert_eq!(
        title("NB-0900-a-first-title.md", "\ntext\n"),
        "A first title"
    );
    // The directory of the path is not part of the file name.
    assert_eq!(
        title("sub/NB-0900-in-a-folder.md", "\ntext\n"),
        "In a folder"
    );
    // Already upper case, and a letter that has an upper case of two characters.
    assert_eq!(title("NB-0900-Already-up.md", "\ntext\n"), "Already up");
    assert_eq!(title("NB-0900-élan-vital.md", "\ntext\n"), "Élan vital");
    // No slug: the first non-blank line of the text, trimmed.
    assert_eq!(
        title("notes.md", "\n\n  The first line  \nsecond\n"),
        "The first line"
    );
    assert_eq!(title("NB-0900.md", "\nThe first line\n"), "The first line");
    assert_eq!(title("NB-0900-.md", "\nThe first line\n"), "The first line");
    assert_eq!(
        title("NB-900-short.md", "\nThe first line\n"),
        "The first line"
    );
}

#[test]
fn a_first_line_title_is_cut_at_119_characters_and_an_ellipsis_over_120() {
    let title = |line: &str| {
        super::plan(
            "notes.md",
            file(VALID, &format!("\n{line}\n")).as_bytes(),
            drive(),
        )
        .unwrap()
        .title
    };
    let exact = "é".repeat(120);
    assert_eq!(title(&exact), exact);
    let short = "é".repeat(119);
    assert_eq!(title(&short), short);
    let over = "é".repeat(121);
    let cut = title(&over);
    assert_eq!(cut.chars().count(), 120);
    assert_eq!(cut, format!("{}…", "é".repeat(119)));
}

#[test]
fn a_slug_over_the_title_limit_is_skipped_with_the_models_message() {
    let name = format!("NB-0900-{}.md", "a".repeat(130));
    let reason = skipped(&name, file(VALID, "\ntext\n").as_bytes());
    assert!(reason.contains("title"), "{reason}");
    assert!(reason.contains("over the 120 allowed"), "{reason}");
}

#[test]
fn a_blank_slug_is_skipped_as_a_refused_title() {
    let reason = skipped("NB-0900---.md", file(VALID, "\ntext\n").as_bytes());
    assert!(reason.contains("title"), "{reason}");
    assert!(reason.contains("blank"), "{reason}");
}

#[test]
fn a_question_keeps_its_title_and_its_body_apart() {
    let bytes = file(
        &format!("{VALID}kind = \"question\"\n"),
        "\nWhich way?\n\nOption one or two.\n",
    );
    let plan = super::plan("NB-0900-which-way.md", bytes.as_bytes(), drive()).unwrap();
    assert_eq!(plan.kind, Type::Question);
    assert_eq!(plan.title, "Which way");
    assert_eq!(
        plan.body,
        "Which way?\n\nOption one or two.\n\nnotebook: NB-0900\nkind: question"
    );
}

#[test]
fn the_outer_blank_lines_of_the_text_are_trimmed_and_the_inner_ones_kept() {
    let bytes = file(VALID, "\n\n\nfirst\n\n\nsecond\n\n\n");
    let plan = super::plan("NB-0900-a-finding.md", bytes.as_bytes(), drive()).unwrap();
    assert_eq!(plan.body, "first\n\n\nsecond\n\nnotebook: NB-0900");
}

#[test]
fn a_code_link_needs_a_file_with_no_whitespace_and_a_commit_the_model_accepts() {
    let links = |front: &str| {
        super::plan(
            "NB-0900-a-finding.md",
            file(&format!("{VALID}{front}"), "\ntext\n").as_bytes(),
            drive(),
        )
        .unwrap()
        .links
    };
    let drive_link = NoteLink::Drive {
        drive: drive(),
        path: "NB-0900-a-finding.md".to_owned(),
    };
    let code = NoteLink::Code {
        path: "a/b.rs".to_owned(),
        commit: "abc1234".to_owned(),
    };
    assert_eq!(
        links("file = \"a/b.rs\"\ncommit = \"abc1234\"\n"),
        [drive_link.clone(), code]
    );
    for front in [
        // A commit that is not a sha: six digits, upper case, a word, a sentence.
        "file = \"a/b.rs\"\ncommit = \"abc123\"\n",
        "file = \"a/b.rs\"\ncommit = \"ABC1234\"\n",
        "file = \"a/b.rs\"\ncommit = \"review-2\"\n",
        "file = \"a/b.rs\"\ncommit = \"review-2 and review-3\"\n",
        // A file with whitespace, a tab, or a path the model refuses.
        "file = \"review method\"\ncommit = \"abc1234\"\n",
        "file = \"a\tb\"\ncommit = \"abc1234\"\n",
        "file = \"../b.rs\"\ncommit = \"abc1234\"\n",
        "file = \"\"\ncommit = \"abc1234\"\n",
        // Only one of the two.
        "file = \"a/b.rs\"\n",
        "commit = \"abc1234\"\n",
    ] {
        assert_eq!(links(front), std::slice::from_ref(&drive_link), "{front:?}");
    }
}

#[test]
fn file_and_commit_lines_appear_for_each_one_present_when_no_link_was_made() {
    let body = |front: &str| {
        super::plan(
            "NB-0900-a-finding.md",
            file(&format!("{VALID}{front}"), "\ntext\n").as_bytes(),
            drive(),
        )
        .unwrap()
        .body
    };
    assert_eq!(
        body("file = \"a/b.rs\"\ncommit = \"abc1234\"\n"),
        "text\n\nnotebook: NB-0900"
    );
    assert_eq!(
        body("file = \"a/b.rs\"\n"),
        "text\n\nnotebook: NB-0900\nfile: a/b.rs"
    );
    assert_eq!(
        body("commit = \"abc1234\"\n"),
        "text\n\nnotebook: NB-0900\ncommit: abc1234"
    );
    assert_eq!(
        body("file = \"review method\"\ncommit = \"abc1234\"\n"),
        "text\n\nnotebook: NB-0900\nfile: review method\ncommit: abc1234"
    );
}

#[test]
fn the_line_order_is_source_kind_file_commit_actor_evidence_fixed_by_then_disposition() {
    let front = format!(
        "{VALID}disposition = \"d\"\nfixed_by = \"f\"\nevidence = \"e\"\nactor = \"a\"\ncommit = \"c\"\nfile = \"a b\"\nkind = \"design\"\nsource = \"s\"\n"
    );
    let plan = super::plan(
        "NB-0900-a-finding.md",
        file(&front, "\ntext\n").as_bytes(),
        drive(),
    )
    .unwrap();
    assert_eq!(
        plan.body,
        "text\n\nnotebook: NB-0900\nsource: s\nkind: design\nfile: a b\ncommit: c\nactor: a\nevidence: e\nfixed by: f\ndisposition: d"
    );
}

#[test]
fn properties_are_kept_only_by_a_defect_and_a_risk_and_only_for_the_models_values() {
    let plan = |kind: &str, actor: &str, evidence: &str| {
        let front =
            format!("{VALID}kind = \"{kind}\"\nactor = \"{actor}\"\nevidence = \"{evidence}\"\n");
        super::plan(
            "NB-0900-a-finding.md",
            file(&front, "\ntext\n").as_bytes(),
            drive(),
        )
        .unwrap()
    };
    // A defect keeps both, for each value of each.
    for actor in Actor::ALL {
        for evidence in Evidence::ALL {
            let defect = plan("defect", actor.as_str(), evidence.as_str());
            assert_eq!(
                (defect.actor, defect.evidence),
                (Some(actor), Some(evidence))
            );
            assert!(!defect.body.contains("actor:") && !defect.body.contains("evidence:"));
        }
    }
    // A risk keeps the actor and leaves the evidence as a line.
    let risk = plan("risk", "crafted", "reproduced");
    assert_eq!((risk.actor, risk.evidence), (Some(Actor::Crafted), None));
    assert!(risk.body.contains("evidence: reproduced"));
    assert!(!risk.body.contains("actor:"));
    // Every other type stores none and keeps both lines.
    for kind in ["design", "question", "trap", "process"] {
        let other = plan(kind, "crafted", "reproduced");
        assert_eq!((other.actor, other.evidence), (None, None), "{kind}");
        assert!(other.body.contains("actor: crafted"), "{kind}");
        assert!(other.body.contains("evidence: reproduced"), "{kind}");
    }
    // A value that is not exactly one of the model's stays a line.
    for (actor, evidence) in [
        ("Normal use", "Reproduced"),
        ("normal  use", "read  only"),
        ("normal use ", " reproduced"),
        ("author and coder", "read the code"),
        ("", ""),
    ] {
        let defect = plan("defect", actor, evidence);
        assert_eq!((defect.actor, defect.evidence), (None, None), "{actor:?}");
        assert!(
            defect.body.contains(&format!("actor: {actor}")),
            "{actor:?}"
        );
        assert!(
            defect.body.contains(&format!("evidence: {evidence}")),
            "{evidence:?}"
        );
    }
}

#[test]
fn a_question_answer_is_its_disposition_unless_it_is_none() {
    let answer = |status: &str, disposition: Option<&str>| {
        let extra =
            disposition.map_or_else(String::new, |text| format!("disposition = \"{text}\"\n"));
        let front =
            format!("id = \"NB-0900\"\nstatus = \"{status}\"\nkind = \"question\"\n{extra}");
        super::plan(
            "NB-0900-a-finding.md",
            file(&front, "\ntext\n").as_bytes(),
            drive(),
        )
        .unwrap()
        .moved
    };
    assert_eq!(
        answer("fixed", Some("fixed by MIS-1")),
        Some(Move::Answer("fixed by MIS-1".to_owned()))
    );
    assert_eq!(
        answer("obsolete", Some("none")),
        Some(Move::Answer(
            "obsolete in the notebook as NB-0900".to_owned()
        ))
    );
    assert_eq!(
        answer("fixed", None),
        Some(Move::Answer("fixed in the notebook as NB-0900".to_owned()))
    );
    // An open question has no answer, whatever its disposition says.
    assert_eq!(answer("open", Some("later")), None);
}

#[test]
fn the_front_matter_may_follow_a_byte_order_mark_and_use_crlf() {
    let text = "\u{feff}+++\r\nid = \"NB-0900\"\r\nstatus = \"open\"\r\n+++\r\n\r\nA finding.\r\n";
    let plan = super::plan("NB-0900-a-finding.md", text.as_bytes(), drive()).unwrap();
    assert_eq!(plan.body, "A finding.\n\nnotebook: NB-0900");
}

#[test]
fn a_title_holding_a_unicode_line_separator_is_skipped_as_a_refused_title() {
    for separator in ['\u{2028}', '\u{2029}'] {
        let reason = skipped(
            "notes.md",
            file(VALID, &format!("\nfirst{separator}line\n")).as_bytes(),
        );
        assert!(reason.starts_with("its title is refused"), "{reason}");
        assert!(reason.contains("control character"), "{reason}");
    }
}
