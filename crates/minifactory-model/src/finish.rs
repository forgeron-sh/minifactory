//! What a session must have left behind before it may end (DEC-0117). The rules are a
//! pure function of the facts, so `minifactory finish` and the runner, which ends a
//! session that never called it, apply the same ones.

use std::fmt;

use crate::{MilestoneId, MilestoneState, Role};

/// Whether the session's branch reached the remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Branch {
    /// The role does not push, or there is nothing to push.
    NotRequired,
    Pushed,
    /// `name` is not on the remote at the commit the worktree holds.
    NotPushed {
        name: String,
    },
}

/// Whether the report the role writes is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    NotRequired,
    Present,
    Missing { path: String },
}

/// What `check` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishFacts {
    pub role: Role,
    /// Drive files not yet sent to the server, or refused by it, as paths under
    /// `drives/`.
    pub unsynced: Vec<String>,
    /// Conflict copies that still exist on disk, as paths under `drives/`.
    pub conflicts: Vec<String>,
    /// The milestones of the session's mission, with their state.
    pub milestones: Vec<(MilestoneId, MilestoneState)>,
    pub branch: Branch,
    pub report: Report,
}

/// One thing that stops a session from ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishReason {
    Unsynced {
        path: String,
    },
    Conflict {
        path: String,
    },
    MilestoneOpen {
        id: MilestoneId,
        state: &'static str,
    },
    BranchNotPushed {
        name: String,
    },
    ReportMissing {
        path: String,
    },
}

impl fmt::Display for FinishReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsynced { path } => write!(f, "{path} is not synced to the server yet"),
            Self::Conflict { path } => write!(
                f,
                "{path} is a conflict copy: merge what you need into the file next to it, then remove it"
            ),
            Self::MilestoneOpen { id, state } => write!(
                f,
                "{id} is {state}: take it to done with `minifactory milestone`"
            ),
            Self::BranchNotPushed { name } => write!(f, "branch {name} is not pushed"),
            Self::ReportMissing { path } => write!(f, "the report {path} is missing"),
        }
    }
}

/// The roles that carry a milestone to done.
const fn works_milestones(role: Role) -> bool {
    match role {
        Role::Coder => true,
        Role::Author
        | Role::Reviewer
        | Role::Fixer
        | Role::Steward
        | Role::Human(_)
        | Role::Policy => false,
    }
}

/// Every reason `facts` give for refusing, in the order the command prints them; empty
/// when the session may end.
pub fn check(facts: &FinishFacts) -> Vec<FinishReason> {
    let mut reasons = Vec::new();
    for path in &facts.unsynced {
        reasons.push(FinishReason::Unsynced { path: path.clone() });
    }
    for path in &facts.conflicts {
        reasons.push(FinishReason::Conflict { path: path.clone() });
    }
    if works_milestones(facts.role) {
        for (id, state) in &facts.milestones {
            // A milestone the session never began is the next session's.
            match state {
                MilestoneState::Planned | MilestoneState::Done { .. } => {}
                MilestoneState::Started
                | MilestoneState::TestsWritten
                | MilestoneState::ImplementationDone => reasons.push(FinishReason::MilestoneOpen {
                    id: *id,
                    state: state.name(),
                }),
            }
        }
    }
    match &facts.branch {
        Branch::NotRequired | Branch::Pushed => {}
        Branch::NotPushed { name } => {
            reasons.push(FinishReason::BranchNotPushed { name: name.clone() });
        }
    }
    match &facts.report {
        Report::NotRequired | Report::Present => {}
        Report::Missing { path } => {
            reasons.push(FinishReason::ReportMissing { path: path.clone() })
        }
    }
    reasons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Timestamp;

    fn clean() -> FinishFacts {
        FinishFacts {
            role: Role::Coder,
            unsynced: Vec::new(),
            conflicts: Vec::new(),
            milestones: vec![
                (
                    MilestoneId::new(1),
                    MilestoneState::Done {
                        at: Timestamp::from_unix_seconds(1),
                    },
                ),
                (MilestoneId::new(2), MilestoneState::Planned),
            ],
            branch: Branch::Pushed,
            report: Report::Present,
        }
    }

    fn lines(facts: &FinishFacts) -> Vec<String> {
        check(facts).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn nothing_left_passes() {
        assert!(check(&clean()).is_empty());
    }

    #[test]
    fn an_unsynced_file_refuses_and_is_named() {
        let mut facts = clean();
        facts.unsynced = vec!["drives/shared-notes/a.md".to_owned()];
        assert_eq!(
            lines(&facts),
            ["drives/shared-notes/a.md is not synced to the server yet"]
        );
    }

    #[test]
    fn a_conflict_copy_refuses_and_is_named() {
        let mut facts = clean();
        facts.conflicts = vec!["drives/shared-notes/a.conflict-SES-0002.md".to_owned()];
        let found = lines(&facts);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].starts_with("drives/shared-notes/a.conflict-SES-0002.md is a conflict copy")
        );
    }

    #[test]
    fn a_milestone_the_coder_left_open_refuses_at_each_open_state() {
        for state in [
            MilestoneState::Started,
            MilestoneState::TestsWritten,
            MilestoneState::ImplementationDone,
        ] {
            let mut facts = clean();
            facts.milestones = vec![(MilestoneId::new(2), state.clone())];
            let found = lines(&facts);
            assert_eq!(found.len(), 1, "{state:?}");
            assert!(found[0].starts_with("MIL-0002 is "), "{found:?}");
        }
    }

    #[test]
    fn a_role_that_works_no_milestone_is_not_held_by_one() {
        let mut facts = clean();
        facts.role = Role::Reviewer;
        facts.milestones = vec![(MilestoneId::new(2), MilestoneState::Started)];
        assert!(check(&facts).is_empty());
    }

    #[test]
    fn a_branch_not_pushed_refuses() {
        let mut facts = clean();
        facts.branch = Branch::NotPushed {
            name: "minifactory/MIS-0001".to_owned(),
        };
        assert_eq!(lines(&facts), ["branch minifactory/MIS-0001 is not pushed"]);
    }

    #[test]
    fn a_missing_report_refuses() {
        let mut facts = clean();
        facts.report = Report::Missing {
            path: "work/missions/MIS-0001-x/report.md".to_owned(),
        };
        assert_eq!(
            lines(&facts),
            ["the report work/missions/MIS-0001-x/report.md is missing"]
        );
    }

    #[test]
    fn every_reason_is_given_one_per_line() {
        let mut facts = clean();
        facts.unsynced = vec!["a".to_owned()];
        facts.conflicts = vec!["b".to_owned()];
        facts.milestones = vec![(MilestoneId::new(2), MilestoneState::Started)];
        facts.branch = Branch::NotPushed {
            name: "x".to_owned(),
        };
        facts.report = Report::Missing {
            path: "r".to_owned(),
        };
        assert_eq!(check(&facts).len(), 5);
    }
}
