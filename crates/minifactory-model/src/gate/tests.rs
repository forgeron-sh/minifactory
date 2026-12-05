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
