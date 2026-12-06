use std::num::NonZeroU32;

use super::*;
use crate::drive::Readers;
use crate::entity::{FixItem, Milestone, Mission};
use crate::id::{
    DecisionId, DriveId, FixId, MilestoneId, MissionId, QuestionId, SessionId, TicketId,
};
use crate::note::{Effort, NoteAuthor, NoteScope, Priority, SessionPlace};
use crate::progress::{MilestoneState, Timestamp};
use crate::ticket::{Properties, Source, TicketType};

fn mission_id() -> MissionId {
    MissionId::new(1)
}

struct World {
    mission: MissionSnapshot,
    milestones: Vec<MilestoneSnapshot>,
    decisions: Vec<Decision>,
    tickets: Vec<Ticket>,
    questions: Vec<Question>,
    fixes: Vec<FixSnapshot>,
    drives: Vec<Drive>,
    context: Vec<ContextEntry>,
}

impl World {
    fn facts(&self) -> Facts<'_> {
        Facts {
            mission: &self.mission,
            milestones: &self.milestones,
            decisions: &self.decisions,
            tickets: &self.tickets,
            questions: &self.questions,
            fixes: &self.fixes,
            drives: &self.drives,
            context: &self.context,
        }
    }
}

fn world() -> World {
    let mut mission = Mission::new(mission_id(), "Workspace");
    mission.body = "## Objective\nServe the pack.".to_owned();
    mission.decided = vec![DecisionId::new(115)];
    mission.milestones = vec![MilestoneId::new(1), MilestoneId::new(2)];
    mission.closes = vec![TicketId::new(TicketType::Debt, 7)];
    let milestone = |number: u32, body: &str| {
        let mut milestone = Milestone::new(
            MilestoneId::new(number),
            mission_id(),
            NonZeroU32::new(number).unwrap(),
            format!("Milestone {number}"),
        );
        milestone.body = body.to_owned();
        MilestoneSnapshot::new(milestone)
    };
    let mut started = milestone(1, "- [ ] a test names it");
    started.state = MilestoneState::Started;
    let mut decision = Decision::new(DecisionId::new(115), "A workspace of files");
    decision.body = "The whole reasoning of the decision.".to_owned();
    let author = NoteAuthor {
        role: Role::Reviewer,
        session: Some(SessionId::new(1)),
    };
    let ticket = Ticket::write(
        TicketId::new(TicketType::Debt, 7),
        "Rename the helper",
        "It is misnamed.",
        NoteScope::Mission(mission_id()),
        author,
        Some(SessionPlace {
            mission: mission_id(),
            delivery: None,
        }),
        Vec::new(),
        Priority::Medium,
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(1),
        },
        Properties::Debt { effort: Effort::S },
        Timestamp::from_unix_seconds(0),
    )
    .unwrap();
    let question = Question::ask(
        QuestionId::new(3),
        mission_id(),
        SessionId::new(1),
        Role::Coder,
        "Which folder first?",
        Vec::new(),
        Timestamp::from_unix_seconds(0),
    )
    .unwrap();
    let mut fix = FixItem::new(FixId::new(1), mission_id(), 1, "Missing refusal");
    fix.body = "The empty pack is not refused.".to_owned();
    World {
        mission: MissionSnapshot::new(mission),
        milestones: vec![started, milestone(2, "- [ ] another")],
        decisions: vec![decision],
        tickets: vec![ticket],
        questions: vec![question],
        fixes: vec![FixSnapshot::new(fix)],
        drives: vec![Drive::for_mission(DriveId::new(1), mission_id())],
        context: Vec::new(),
    }
}

fn paths(files: &[PackFile]) -> Vec<&str> {
    files.iter().map(|file| file.path.as_str()).collect()
}

fn file<'a>(files: &'a [PackFile], path: &str) -> &'a str {
    files
        .iter()
        .find(|file| file.path == path)
        .map(|file| file.content.as_str())
        .unwrap_or_else(|| panic!("no {path} in {:?}", paths(files)))
}

fn has_folder(files: &[PackFile], folder: &str) -> bool {
    files
        .iter()
        .any(|file| file.path.starts_with(&format!("{folder}/")))
}

#[test]
fn a_coders_pack_holds_the_mission_each_milestone_each_decision_and_each_closed_ticket() {
    let world = world();
    let files = pack(&world.facts(), Role::Coder);
    assert!(file(&files, "mission.md").contains("Serve the pack."));
    assert!(file(&files, "milestones/01.md").contains("started"));
    assert!(file(&files, "milestones/01.md").contains("a test names it"));
    assert!(file(&files, "milestones/02.md").contains("planned"));
    assert!(file(&files, "decisions/DEC-0115.md").contains("The whole reasoning"));
    assert!(has_folder(&files, "tickets"));
    assert!(file(&files, "tickets/DBT-0007.md").contains("It is misnamed."));
    assert!(has_folder(&files, "questions"));
    assert!(has_folder(&files, "drives"));
    assert!(files.iter().all(|file| file.read_only));
}

#[test]
fn a_coders_pack_holds_no_review() {
    let world = world();
    assert!(!has_folder(&pack(&world.facts(), Role::Coder), "review"));
}

#[test]
fn a_fixers_pack_holds_the_brief_of_the_round() {
    let world = world();
    let files = pack(&world.facts(), Role::Fixer);
    assert!(file(&files, "review/FIX-0001.md").contains("The empty pack is not refused."));
}

#[test]
fn a_reviewers_pack_holds_the_reports_and_no_scratch_drive() {
    let world = world();
    let files = pack(&world.facts(), Role::Reviewer);
    assert!(has_folder(&files, "review"));
    assert!(!has_folder(&files, "drives"));
}

#[test]
fn a_reviewer_reads_a_drive_that_names_it() {
    let mut world = world();
    world.drives[0].readers = Readers::Only(vec![Role::Reviewer]);
    assert!(has_folder(&pack(&world.facts(), Role::Reviewer), "drives"));
}

#[test]
fn a_drive_a_role_may_not_read_is_left_out() {
    let mut world = world();
    world.drives[0].readers = Readers::Only(vec![Role::Reviewer]);
    assert!(!has_folder(&pack(&world.facts(), Role::Coder), "drives"));
}

#[test]
fn a_listed_context_path_missing_on_the_base_is_a_placeholder_naming_it() {
    let mut world = world();
    world.mission.mission.context = vec!["docs/here.md".to_owned(), "docs/gone.md".to_owned()];
    world.context = vec![ContextEntry {
        path: "docs/here.md".to_owned(),
        content: Some("present".to_owned()),
    }];
    let files = pack(&world.facts(), Role::Coder);
    assert_eq!(file(&files, "context/docs/here.md"), "present");
    let placeholder = file(&files, "context/docs/gone.md");
    assert!(placeholder.contains("docs/gone.md"));
    assert!(placeholder.contains("base"));
}

#[test]
fn the_pack_lists_the_context_paths_of_the_mission_before_any_content_is_read() {
    let mut world = world();
    world.mission.mission.context = vec!["CLAUDE.md".to_owned(), "docs/a/b.md".to_owned()];
    let files = pack(&world.facts(), Role::Coder);
    let listed: Vec<&str> = paths(&files)
        .into_iter()
        .filter(|path| path.starts_with("context/"))
        .collect();
    assert_eq!(listed, ["context/CLAUDE.md", "context/docs/a/b.md"]);
    assert!(file(&files, "README.md").contains("`context/`"));
}

#[test]
fn a_decision_listed_as_context_is_not_repeated() {
    let mut world = world();
    world.mission.mission.context = vec![
        "work/decisions/DEC-0115-a-session-starts-in-a-workspace.md".to_owned(),
        "work/decisions/DEC-0042-another.md".to_owned(),
        "docs/DEC-0115-notes.md".to_owned(),
        "docs/DEC-0115-notes.md".to_owned(),
    ];
    let files = pack(&world.facts(), Role::Coder);
    let listed: Vec<&str> = paths(&files)
        .into_iter()
        .filter(|path| path.starts_with("context/"))
        .collect();
    // DEC-0115 is decided by the mission, so `decisions/` holds it; DEC-0042 is not, and a
    // file of another folder that only looks like a decision stays, once.
    assert_eq!(
        listed,
        [
            "context/work/decisions/DEC-0042-another.md",
            "context/docs/DEC-0115-notes.md"
        ]
    );
    assert!(paths(&files).contains(&"decisions/DEC-0115.md"));
}

#[test]
fn a_listed_decision_the_snapshot_lacks_is_a_placeholder_naming_it() {
    let mut world = world();
    world.decisions.clear();
    let files = pack(&world.facts(), Role::Coder);
    assert!(file(&files, "decisions/DEC-0115.md").contains("DEC-0115"));
}

#[test]
fn the_readme_names_each_folder_of_the_pack_and_only_those() {
    let world = world();
    for role in [Role::Coder, Role::Reviewer, Role::Fixer] {
        let files = pack(&world.facts(), role);
        let readme = file(&files, "README.md");
        for folder in [
            "milestones",
            "decisions",
            "context",
            "tickets",
            "questions",
            "review",
            "drives",
        ] {
            assert_eq!(
                readme.contains(&format!("`{folder}/`")),
                has_folder(&files, folder),
                "{role}: {folder}"
            );
        }
        for command in ["milestone", "question", "report", "finish"] {
            assert!(
                readme.contains(&format!("minifactory {command}")),
                "{command}"
            );
        }
    }
}

fn triage_ticket(number: u32, title: &str) -> Ticket {
    Ticket::write(
        TicketId::new(TicketType::Debt, number),
        title,
        "The body of the ticket.",
        NoteScope::Project,
        NoteAuthor {
            role: Role::Reviewer,
            session: Some(SessionId::new(1)),
        },
        None,
        Vec::new(),
        Priority::Medium,
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(1),
        },
        Properties::Debt { effort: Effort::S },
        Timestamp::from_unix_seconds(0),
    )
    .unwrap()
}

#[test]
fn a_triage_pack_holds_a_file_per_ticket_of_the_batch_and_none_outside_it() {
    let tickets = vec![triage_ticket(1, "First"), triage_ticket(2, "Second")];
    let batch = [TicketId::new(TicketType::Debt, 1)];
    let files = triage_pack(&TriageFacts {
        batch: &batch,
        tickets: &tickets,
        missions: &[],
        deliveries: &[],
        decisions: &[],
    });
    assert!(file(&files, "tickets/DBT-0001.md").contains("The body of the ticket."));
    assert!(file(&files, "tickets/DBT-0001.md").contains("First"));
    assert!(
        !paths(&files).contains(&"tickets/DBT-0002.md"),
        "{:?}",
        paths(&files)
    );
    assert!(files.iter().all(|file| file.read_only));
}

#[test]
fn a_triage_pack_lists_the_open_missions_and_deliveries_and_the_titles_of_accepted_decisions() {
    let open = MissionSnapshot::new(Mission::new(MissionId::new(1), "Still open"));
    let mut closed = MissionSnapshot::new(Mission::new(MissionId::new(2), "Long done"));
    closed.state = crate::MissionState::Done;
    let draft = crate::Delivery::new(
        crate::DeliveryId::new(1),
        "A draft delivery",
        "Goal",
        crate::Origin::Triage,
        None,
    )
    .unwrap();
    let mut finished = crate::Delivery::new(
        crate::DeliveryId::new(2),
        "A finished delivery",
        "Goal",
        crate::Origin::Human,
        None,
    )
    .unwrap();
    finished.status = crate::DeliveryStatus::Done;
    let mut accepted = Decision::new(DecisionId::new(7), "Accepted title");
    accepted.status = crate::DecisionStatus::Accepted;
    accepted.body = "A long reasoning that stays out.".to_owned();
    let proposed = Decision::new(DecisionId::new(8), "Proposed title");
    let files = triage_pack(&TriageFacts {
        batch: &[],
        tickets: &[],
        missions: &[open, closed],
        deliveries: &[draft, finished],
        decisions: &[accepted, proposed],
    });
    let missions = file(&files, "missions.md");
    assert!(
        missions.contains("MIS-0001") && missions.contains("Still open"),
        "{missions}"
    );
    assert!(!missions.contains("Long done"), "{missions}");
    let deliveries = file(&files, "deliveries.md");
    assert!(deliveries.contains("A draft delivery"), "{deliveries}");
    assert!(!deliveries.contains("A finished delivery"), "{deliveries}");
    let decisions = file(&files, "decisions.md");
    assert!(
        decisions.contains("DEC-0007") && decisions.contains("Accepted title"),
        "{decisions}"
    );
    assert!(!decisions.contains("Proposed title"), "{decisions}");
    assert!(!decisions.contains("long reasoning"), "{decisions}");
}

#[test]
fn a_triage_pack_names_a_batch_ticket_it_lacks_and_its_readme_names_what_it_holds() {
    let batch = [TicketId::new(TicketType::Debt, 9)];
    let files = triage_pack(&TriageFacts {
        batch: &batch,
        tickets: &[],
        missions: &[],
        deliveries: &[],
        decisions: &[],
    });
    assert!(file(&files, "tickets/DBT-0009.md").contains("DBT-0009"));
    let readme = file(&files, "README.md");
    assert!(readme.contains("`tickets/`"), "{readme}");
    assert!(!readme.contains("`missions.md`"), "{readme}");
}
