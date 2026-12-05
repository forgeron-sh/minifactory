use super::fold_settings;
use minifactory_model::{Gate, Policy};

#[test]
fn a_hand_edited_row_loosening_a_fixed_gate_reads_as_human() {
    let rows = [
        r#"{"changed":{"by":"human","at":1,"setting":{"setting":"gate","value":["accept-decision","auto"]}}}"#,
        r#"{"changed":{"by":"human","at":2,"setting":{"setting":"gate","value":["triage-ticket","auto"]}}}"#,
    ]
    .map(str::to_owned);
    let settings = fold_settings(&rows).unwrap();
    assert_eq!(settings.policy(Gate::AcceptDecision), Policy::Human);
    assert_eq!(settings.policy(Gate::TriageTicket), Policy::Auto);
}
