//! MIS-0150: the view on a server project, redrawn on each delta.

use minifactory_model::{DebtId, DecisionId, EntityId, MilestoneId, MissionId, NoteId};

use crate::view::live::shows;
use minifactory_cli::client::Changes;

fn of(ids: &[EntityId]) -> Changes {
    Changes::of(ids.iter().copied())
}

#[test]
fn a_delta_that_changes_only_entities_no_page_shows_causes_no_redraw() {
    let hidden = of(&[
        EntityId::Note(NoteId::new(1)),
        EntityId::Debt(DebtId::new(2)),
    ]);
    assert!(!shows(&hidden));
}

#[test]
fn a_delta_that_changes_one_entity_a_page_shows_redraws() {
    assert!(shows(&of(&[EntityId::Mission(MissionId::new(3))])));
    assert!(shows(&of(&[EntityId::Milestone(MilestoneId::new(3))])));
    assert!(shows(&of(&[
        EntityId::Note(NoteId::new(1)),
        EntityId::Decision(DecisionId::new(4)),
    ])));
}

#[test]
fn a_bootstrap_redraws_whatever_it_holds() {
    assert!(shows(&Changes::all()));
    assert!(!shows(&Changes::default()));
}
