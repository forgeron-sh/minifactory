use super::*;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

#[test]
fn every_gate_has_a_human_actor_and_a_unique_name() {
    for gate in Gate::ALL {
        assert!(gate.actor().is_human(), "{gate}");
        assert_eq!(gate.as_str().parse::<Gate>(), Ok(gate));
    }
}

#[test]
fn three_gates_are_fixed() {
    let fixed: Vec<Gate> = Gate::ALL.into_iter().filter(|g| g.is_fixed()).collect();
    assert_eq!(
        fixed,
        [Gate::AcceptDecision, Gate::AcceptRisk, Gate::CutRelease]
    );
}

#[test]
fn policies_read_and_write_the_same_text() {
    for text in [
        "human", "auto", "veto 1d", "veto 90s", "veto 2h", "veto 15m",
    ] {
        let policy: Policy = text.parse().unwrap();
        assert_eq!(policy.to_string(), text);
    }
    for bad in [
        "", "veto", "veto 0d", "veto d", "veto 1w", "veto -1d", "Auto",
    ] {
        assert!(bad.parse::<Policy>().is_err(), "{bad:?}");
    }
}

#[test]
fn enter_cycles_the_policies() {
    assert_eq!(Policy::Human.next(), Policy::Veto { delay: 86_400 });
    assert_eq!(Policy::Human.next().next(), Policy::Auto);
    assert_eq!(Policy::Auto.next(), Policy::Human);
}

#[test]
fn a_policy_decides_when_a_gate_passes() {
    let gate = Gate::TriageTicket;
    let go = |policy, refused, now| decide(gate, policy, at(100), refused, at(now));
    assert_eq!(go(Policy::Human, false, 1_000), Passage::Waits);
    assert_eq!(go(Policy::Auto, false, 100), Passage::Passes);
    let veto = Policy::Veto { delay: 60 };
    assert_eq!(go(veto, false, 120), Passage::PassesAt(at(160)));
    assert_eq!(go(veto, false, 160), Passage::Due(at(160)));
    assert_eq!(go(veto, false, 9_999), Passage::Due(at(160)));
    assert_eq!(go(veto, true, 9_999), Passage::Waits);
}

#[test]
fn a_fixed_gate_waits_whatever_the_policy() {
    for gate in Gate::ALL.into_iter().filter(|g| g.is_fixed()) {
        for policy in [Policy::Auto, Policy::Veto { delay: 1 }] {
            assert_eq!(
                decide(gate, policy, at(0), false, at(1_000)),
                Passage::Waits
            );
        }
    }
}

#[test]
fn a_valid_review_is_routed_by_the_gate_that_applies() {
    let veto = Policy::Veto { delay: 60 };
    // A mission that asks for a human waits on the human gate before the merge.
    assert_eq!(
        review_route(true, Policy::Human, Policy::Auto),
        ReviewRoute::Human(Gate::HumanBeforeMerge)
    );
    assert_eq!(
        review_route(true, veto, Policy::Auto),
        ReviewRoute::Human(Gate::HumanBeforeMerge)
    );
    // `auto` lets it through, and then the merge policy says.
    assert_eq!(
        review_route(true, Policy::Auto, Policy::Auto),
        ReviewRoute::Merge
    );
    assert_eq!(
        review_route(true, Policy::Auto, veto),
        ReviewRoute::Human(Gate::MergeOnValidReview)
    );
    // Any other mission follows the merge policy alone.
    assert_eq!(
        review_route(false, Policy::Human, Policy::Auto),
        ReviewRoute::Merge
    );
    assert_eq!(
        review_route(false, Policy::Human, Policy::Human),
        ReviewRoute::Human(Gate::MergeOnValidReview)
    );
}

#[test]
fn only_the_merge_on_a_valid_review_passes_with_no_record() {
    for gate in Gate::ALL {
        let expected = if gate == Gate::MergeOnValidReview {
            Policy::Auto
        } else {
            Policy::Human
        };
        assert_eq!(gate.default_policy(), expected, "{gate}");
    }
}
