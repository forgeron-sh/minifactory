//! The pack of files a session reads (DEC-0115): the same facts of the model, laid out
//! as the folder `.minifactory/` for one mission and one role.
//!
//! The composition is a pure function. The server reads its facts in one transaction and
//! calls it, so every file of a pack comes from one `syncId`.

use crate::{
    Decision, DecisionStatus, Delivery, DeliveryStatus, Drive, FixSnapshot, MilestoneSnapshot,
    MilestoneState, MissionSnapshot, MissionState, Question, Readers, Role, Ticket, TicketId,
};

/// One file of the pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFile {
    /// With `/` between segments, relative to `.minifactory/`.
    pub path: String,
    pub content: String,
    /// Always true for what `pack` writes: a session changes the factory through the
    /// CLI, which the server judges, never by editing its brief.
    pub read_only: bool,
}

/// A file the mission lists under context, read on its base by the client that writes
/// the pack. `content` is none when the base does not hold the path. A listed path with
/// no entry here is written as the same placeholder, which the client replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextEntry {
    pub path: String,
    pub content: Option<String>,
}

/// What `pack` reads: the entities of one snapshot of the project.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    pub mission: &'a MissionSnapshot,
    pub milestones: &'a [MilestoneSnapshot],
    pub decisions: &'a [Decision],
    pub tickets: &'a [Ticket],
    pub questions: &'a [Question],
    pub fixes: &'a [FixSnapshot],
    pub drives: &'a [Drive],
    pub context: &'a [ContextEntry],
}

/// The files `.minifactory/` holds for `role` on the mission of `facts`.
///
/// What differs by role: the brief of a round (`review/`) goes to the roles that judge or
/// repair it, and the drives only to the roles that may read them. A reviewer is given a
/// drive only when the drive names it, so the coder's scratch never reaches it.
pub fn pack(facts: &Facts<'_>, role: Role) -> Vec<PackFile> {
    let mission = &facts.mission.mission;
    let mut files = vec![file("mission.md", mission_text(facts))];
    for milestone in facts.milestones {
        files.push(file(
            format!("milestones/{:02}.md", milestone.milestone.position),
            milestone_text(milestone),
        ));
    }
    for id in &mission.decided {
        let content = match facts.decisions.iter().find(|decision| decision.id == *id) {
            Some(decision) => decision_text(decision),
            None => format!(
                "# {id}\n\nThe mission lists {id} as decided, but the project holds no such decision.\n"
            ),
        };
        files.push(file(format!("decisions/{id}.md"), content));
    }
    let mut listed: Vec<&String> = Vec::new();
    for path in &mission.context {
        // A path listed twice is one file.
        if listed.contains(&path) {
            continue;
        }
        listed.push(path);
        // A decision the mission lists as decided is already in `decisions/`.
        if names_a_decision_of(path, &mission.decided) {
            continue;
        }
        let content = match facts.context.iter().find(|entry| entry.path == *path) {
            Some(ContextEntry {
                content: Some(content),
                ..
            }) => content.clone(),
            Some(ContextEntry { content: None, .. }) | None => format!(
                "`{path}` is listed under context but the mission's base does not hold it.\n"
            ),
        };
        files.push(file(format!("context/{path}"), content));
    }
    for id in &mission.closes {
        if let Some(ticket) = facts.tickets.iter().find(|ticket| ticket.id == *id) {
            files.push(file(format!("tickets/{id}.md"), ticket_text(ticket)));
        }
    }
    for question in facts.questions {
        if question.answer.is_none() && question.mission == Some(mission.id) {
            files.push(file(
                format!("questions/{}.md", question.id),
                question_text(question),
            ));
        }
    }
    if brief_goes_to(role) {
        for fix in facts.fixes {
            files.push(file(format!("review/{}.md", fix.item.id), fix_text(fix)));
        }
    }
    for drive in facts.drives {
        if reads_drive(role, drive) {
            files.push(file(format!("drives/{}.md", drive.id), drive_text(drive)));
        }
    }
    let readme = readme(&files);
    files.push(file("README.md", readme));
    files
}

/// Whether `path` is the file of a decision of `decided` (`work/decisions/DEC-0115-name.md`).
fn names_a_decision_of(path: &str, decided: &[crate::DecisionId]) -> bool {
    let Some(name) = path.strip_prefix("work/decisions/") else {
        return false;
    };
    decided
        .iter()
        .any(|id| name.starts_with(&format!("{id}-")) || name == format!("{id}.md"))
}

fn file(path: impl Into<String>, content: String) -> PackFile {
    PackFile {
        path: path.into(),
        content,
        read_only: true,
    }
}

const fn brief_goes_to(role: Role) -> bool {
    match role {
        Role::Reviewer | Role::Fixer => true,
        Role::Author | Role::Coder | Role::Triage | Role::Human(_) | Role::Policy => false,
    }
}

fn reads_drive(role: Role, drive: &Drive) -> bool {
    match role {
        Role::Reviewer => matches!(&drive.readers, Readers::Only(roles) if roles.contains(&role)),
        Role::Author | Role::Coder | Role::Fixer | Role::Triage | Role::Human(_) | Role::Policy => {
            drive.may_read(role)
        }
    }
}

fn mission_text(facts: &Facts<'_>) -> String {
    let snapshot = facts.mission;
    let mission = &snapshot.mission;
    let mut text = format!(
        "# {}: {}\n\nState: {}\nFix round: {}\n",
        mission.id, mission.title, snapshot.state, snapshot.round
    );
    if !mission.touches.is_empty() {
        text.push_str(&format!("May touch: {}\n", mission.touches.join(", ")));
    }
    let left = facts
        .milestones
        .iter()
        .filter(|milestone| !matches!(milestone.state, MilestoneState::Done { .. }))
        .count();
    text.push_str(&format!("Milestones left: {left}\n\n{}\n", mission.body));
    text
}

fn milestone_text(snapshot: &MilestoneSnapshot) -> String {
    let milestone = &snapshot.milestone;
    format!(
        "# {} {}\n\nState: {}\n\n{}\n",
        milestone.id,
        milestone.title,
        snapshot.state.name(),
        milestone.body
    )
}

fn decision_text(decision: &Decision) -> String {
    format!(
        "# {}: {}\n\nStatus: {}\n\n{}\n",
        decision.id, decision.title, decision.status, decision.body
    )
}

fn ticket_text(ticket: &Ticket) -> String {
    format!(
        "# {}: {}\n\nStatus: {}\n\n{}\n",
        ticket.id, ticket.base.title, ticket.status, ticket.base.body
    )
}

fn question_text(question: &Question) -> String {
    let mut text = format!("# {}\n\n{}\n", question.id, question.text);
    for option in &question.options {
        text.push_str(&format!("- {option}\n"));
    }
    text
}

fn fix_text(fix: &FixSnapshot) -> String {
    format!(
        "# {}: {}\n\n{}\n",
        fix.item.id, fix.item.title, fix.item.body
    )
}

fn drive_text(drive: &Drive) -> String {
    format!(
        "# {}: {}\n\nIts files are kept up to date in this folder by the drive sync (DEC-0117).\n",
        drive.id, drive.name
    )
}

/// What each folder holds, in the order a session reads them. A folder appears only when
/// the pack holds a file in it, so the page never promises what is not there.
const FOLDERS: [(&str, &str); 7] = [
    (
        "milestones",
        "one file per milestone, with its state and checklist",
    ),
    (
        "decisions",
        "each decision the mission lists as decided, in full",
    ),
    (
        "context",
        "the files the mission lists under context, as on its base",
    ),
    ("tickets", "the tickets the mission closes"),
    ("questions", "the open questions that concern the mission"),
    ("review", "the last review and the fix brief"),
    ("drives", "the drives you may read"),
];

fn readme(files: &[PackFile]) -> String {
    let mut text = String::from(
        "# .minifactory/\n\nThis folder is the brief of your session. It is read-only and never committed.\n\n\
         `mission.md` is the mission and what is left of it.\n\n",
    );
    for (folder, holds) in FOLDERS {
        let prefix = format!("{folder}/");
        if files.iter().any(|file| file.path.starts_with(&prefix)) {
            text.push_str(&format!("- `{folder}/` {holds}\n"));
        }
    }
    text.push_str(
        "\nReading is files, writing is the CLI: `minifactory milestone` moves a milestone, \
         `minifactory question` asks one, `minifactory report` writes your report and \
         `minifactory finish` ends the session. `minifactory show <ID>` reads what this folder \
         does not hold.\n",
    );
    text
}

/// What the triage agent's pack reads: the project, not one mission (DEC-0114).
#[derive(Debug, Clone, Copy)]
pub struct TriageFacts<'a> {
    /// The tickets the job treats, as its batch names them.
    pub batch: &'a [TicketId],
    pub tickets: &'a [Ticket],
    pub missions: &'a [MissionSnapshot],
    pub deliveries: &'a [Delivery],
    pub decisions: &'a [Decision],
}

/// The files `.minifactory/` holds for a triage session: a file for each ticket of its
/// batch with what it needs to judge it, and a list of the open missions, of the open
/// deliveries and of the accepted decisions' titles. A list with nothing in it is not
/// written, and the README says so.
pub fn triage_pack(facts: &TriageFacts<'_>) -> Vec<PackFile> {
    let mut files = Vec::new();
    for id in facts.batch {
        let content = match facts.tickets.iter().find(|ticket| ticket.id == *id) {
            Some(ticket) => triage_ticket_text(ticket),
            None => format!(
                "# {id}\n\nThe job names {id} in its batch, but the project holds no such ticket.\n"
            ),
        };
        files.push(file(format!("tickets/{id}.md"), content));
    }
    let missions: Vec<String> = facts
        .missions
        .iter()
        .filter(|snapshot| !matches!(snapshot.state, MissionState::Done | MissionState::Abandoned))
        .map(|snapshot| {
            format!(
                "- {} ({}): {}\n",
                snapshot.mission.id, snapshot.state, snapshot.mission.title
            )
        })
        .collect();
    let deliveries: Vec<String> = facts
        .deliveries
        .iter()
        .filter(|delivery| {
            !matches!(
                delivery.status,
                DeliveryStatus::Done | DeliveryStatus::Abandoned
            )
        })
        .map(|delivery| {
            format!(
                "- {} ({}): {}\n",
                delivery.id, delivery.status, delivery.title
            )
        })
        .collect();
    let decisions: Vec<String> = facts
        .decisions
        .iter()
        .filter(|decision| decision.status == DecisionStatus::Accepted)
        .map(|decision| format!("- {}: {}\n", decision.id, decision.title))
        .collect();
    for (path, heading, rows) in [
        ("missions.md", "Open missions", missions),
        ("deliveries.md", "Open deliveries", deliveries),
        ("decisions.md", "Accepted decisions", decisions),
    ] {
        if !rows.is_empty() {
            files.push(file(path, format!("# {heading}\n\n{}", rows.concat())));
        }
    }
    let readme = triage_readme(&files);
    files.push(file("README.md", readme));
    files
}

fn triage_ticket_text(ticket: &Ticket) -> String {
    format!(
        "# {}: {}\n\nType: {}\nStatus: {}\nPriority: {}\nWritten by: {}\n\n{}\n",
        ticket.id,
        ticket.base.title,
        ticket.ticket_type(),
        ticket.status,
        ticket.priority,
        ticket.base.author.role,
        ticket.base.body
    )
}

fn triage_readme(files: &[PackFile]) -> String {
    let mut text = String::from(
        "# .minifactory/\n\nThis folder is the brief of your session as the triage agent. It is \
         read-only and never committed. You work for the project, on no mission and in no \
         worktree.\n\n",
    );
    let folders = [
        (
            "tickets/",
            "one file per ticket you treat, with what you need to judge it",
        ),
        ("missions.md", "the open missions"),
        ("deliveries.md", "the open deliveries"),
        ("decisions.md", "the titles of the accepted decisions"),
    ];
    for (path, holds) in folders {
        if files.iter().any(|file| file.path.starts_with(path)) {
            text.push_str(&format!("- `{path}` {holds}\n"));
        }
    }
    text.push_str(
        "\nA list that is not here has nothing in it. Reading is files, writing is the CLI: \
         `minifactory ticket` records your recommendation on a ticket, `minifactory question` \
         asks a question at the project scope, `minifactory delivery` writes a draft delivery \
         and `minifactory finish` ends the session. `minifactory show <ID>` reads what this \
         folder does not hold.\n",
    );
    text
}

#[cfg(test)]
mod tests;
