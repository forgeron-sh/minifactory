//! The judge refuses what the model refuses, for every kind the model stores. The git
//! store it was once compared with is gone (DEC-0109): the judge is the authority.

use minifactory_server::judge;

use crate::common::*;

#[test]
fn every_kind_is_created_and_each_case_has_a_refusal_the_model_gives() {
    for case in cases() {
        // A fix item is created on its mission's board, not alone: its creation is the
        // refusal the case holds.
        let Ok(created) = judge::create(&case.definition, HUMAN) else {
            assert_eq!(case.name, "fix item");
            continue;
        };
        assert_eq!(created.id(), case.definition.id(), "{}", case.name);
        let mut current = created;
        let mut refused = 0;
        for (event, actor) in &case.events {
            match judge::append(&current, event, *actor) {
                Ok(next) => {
                    assert_eq!(next.id(), current.id(), "{}", case.name);
                    current = next;
                }
                Err(err) => {
                    refused += 1;
                    assert_eq!(err.to_string().lines().count(), 1, "{}", case.name);
                }
            }
        }
        assert!(
            refused >= 1,
            "{}: no event of the case is refused",
            case.name
        );
    }
}

#[test]
fn an_event_of_another_kind_is_refused() {
    let cases = cases();
    let first = cases.first().unwrap();
    let other = cases.get(1).unwrap();
    let entity = judge::create(&first.definition, HUMAN).unwrap();
    let (event, actor) = other.events.first().unwrap();
    let err = judge::append(&entity, event, *actor).unwrap_err();
    assert!(err.to_string().contains("another kind"), "{err}");
}
