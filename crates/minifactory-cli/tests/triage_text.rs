//! The procedure of the triage agent names its writes and the gate it acts through.

const TRIAGE: &str = include_str!("../instructions/triage.md");

#[test]
fn the_triage_names_its_four_writes_and_never_moves_a_risk() {
    for word in [
        "minifactory ticket accept",
        "minifactory ticket wontdo",
        "minifactory delivery new",
        "minifactory question ask",
        "gate.triage-ticket",
        "never an initiative",
        "`risk` is never yours to move",
    ] {
        assert!(TRIAGE.contains(word), "the triage agent lacks {word:?}");
    }
}
