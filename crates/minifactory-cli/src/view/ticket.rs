//! The tickets of DEC-0060 as data: what a record opens into, its tabs, and what each tab
//! reads from the store. No terminal here, so it is tested without one.

use std::collections::BTreeSet;

use minifactory_model::EntityId;

use super::model::{Snapshot, detail};

/// What a ticket is about. Each kind has its own tabs and properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mission,
    Session,
    Drive,
    Decision,
    Question,
    Initiative,
    /// A note of any of the six types of DEC-0046.
    Note,
    /// A record DEC-0060 lists no ticket for, such as a milestone: its `show`.
    Other,
}

impl Kind {
    /// The kind of the record `id` names; anything that is not an identifier is `Other`.
    pub fn of(id: &str) -> Self {
        match id.parse::<EntityId>() {
            Ok(EntityId::Mission(_)) => Self::Mission,
            Ok(EntityId::Session(_)) => Self::Session,
            Ok(EntityId::Drive(_)) => Self::Drive,
            Ok(EntityId::Decision(_)) => Self::Decision,
            Ok(EntityId::Question(_)) => Self::Question,
            Ok(EntityId::Initiative(_)) => Self::Initiative,
            Ok(
                EntityId::Debt(_)
                | EntityId::Defect(_)
                | EntityId::Risk(_)
                | EntityId::Note(_)
                | EntityId::Trap(_)
                | EntityId::Alert(_),
            ) => Self::Note,
            Ok(EntityId::Milestone(_) | EntityId::Fix(_)) | Err(_) => Self::Other,
        }
    }

    /// The tabs of the kind, in the order Tab goes through them (DEC-0060).
    pub const fn tabs(self) -> &'static [&'static str] {
        match self {
            Self::Mission => &["Overview", "Activity", "Sessions", "Live", "Drive"],
            Self::Session => &["Log"],
            Self::Drive => &["Files", "History"],
            Self::Initiative => &["Overview", "Missions"],
            Self::Decision | Self::Question | Self::Note | Self::Other => &["Text"],
        }
    }

    /// The page the kind is listed on, for the breadcrumb.
    pub const fn page(self) -> &'static str {
        match self {
            Self::Mission => "Missions",
            Self::Session => "Sessions",
            Self::Drive => "Drives",
            Self::Decision => "Decisions",
            Self::Question => "Questions",
            Self::Initiative => "Initiatives",
            Self::Note => "Notebooks",
            Self::Other => "Records",
        }
    }
}

/// What a ticket reads from the store besides the snapshot.
#[derive(Debug, Clone, Default)]
pub enum Body {
    #[default]
    Nothing,
    /// The `show` of a record that has no ticket of its own.
    Text(String),
}

/// An open ticket and the place in it.
#[derive(Debug, Clone)]
pub struct Ticket {
    pub id: String,
    pub kind: Kind,
    pub tab: usize,
    pub sel: usize,
    pub scroll: usize,
    /// The folders of a drive tree that are open: they start closed.
    pub open: BTreeSet<String>,
    /// The file of a drive tree that is shown instead of the tree.
    pub file: Option<String>,
    pub body: Body,
}

/// Whether the snapshot holds the record `id` of `kind`.
fn exists(snapshot: &Snapshot, kind: Kind, id: &str) -> bool {
    let ledger = &snapshot.ledger;
    match kind {
        Kind::Mission => snapshot.missions.contains_key(id),
        Kind::Session => snapshot
            .sessions
            .iter()
            .any(|session| session.id.to_string() == id),
        Kind::Drive => ledger
            .drives
            .iter()
            .any(|info| info.drive.id.to_string() == id),
        Kind::Decision => ledger
            .decisions
            .iter()
            .any(|decision| decision.id.to_string() == id),
        Kind::Question => ledger
            .questions
            .iter()
            .any(|question| question.id.to_string() == id),
        Kind::Initiative => ledger
            .initiatives
            .iter()
            .any(|initiative| initiative.id.to_string() == id),
        Kind::Note => ledger.notes.iter().any(|note| note.id == id),
        Kind::Other => true,
    }
}

impl Ticket {
    /// The ticket of the record `id`, read from the repository `snapshot` came from; none
    /// when the snapshot does not hold the record.
    pub fn open(snapshot: &Snapshot, id: &str) -> Option<Self> {
        let kind = Kind::of(id);
        if !exists(snapshot, kind, id) {
            return None;
        }
        let mut ticket = Self {
            id: id.to_owned(),
            kind,
            tab: 0,
            sel: 0,
            scroll: 0,
            open: BTreeSet::new(),
            file: None,
            body: Body::Nothing,
        };
        ticket.reread(snapshot);
        Some(ticket)
    }

    /// Reads again what the ticket shows from the store, keeping the place in it.
    pub fn reread(&mut self, snapshot: &Snapshot) {
        self.body = match self.kind {
            Kind::Other => Body::Text(detail(snapshot, &self.id)),
            Kind::Mission
            | Kind::Session
            | Kind::Drive
            | Kind::Decision
            | Kind::Question
            | Kind::Initiative
            | Kind::Note => Body::Nothing,
        };
    }

    pub fn tabs(&self) -> &'static [&'static str] {
        self.kind.tabs()
    }

    /// The next tab, or the first after the last.
    pub fn next_tab(&mut self) {
        self.go_to((self.tab + 1) % self.tabs().len().max(1));
    }

    /// The previous tab, or the last before the first.
    pub fn previous_tab(&mut self) {
        let count = self.tabs().len().max(1);
        self.go_to((self.tab + count - 1) % count);
    }

    /// A tab starts at its top, with nothing selected and no file open.
    fn go_to(&mut self, tab: usize) {
        self.tab = tab;
        self.sel = 0;
        self.scroll = 0;
        self.file = None;
    }
}
