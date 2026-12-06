//! Milestone 1: the contract's messages read back as they were written, and a client
//! sees the JSON it expects.

#[cfg(test)]
mod messages {
    use minifactory_model::{
        Change, DecisionEvent, DecisionId, EntityId, Group, HumanForm, MilestoneEvent, MilestoneId,
        MissionId, Role,
    };
    use minifactory_protocol::{
        Allocate, Append, Bundle, BundleError, BundleFile, Command, Create, Definition, Event,
        GroupWrite, Kind, Numbering, Query, Refusal, Version,
    };

    const HUMAN: Role = Role::Human(HumanForm::Terminal);

    fn round_trip(command: &Command) {
        let text = serde_json::to_string(command).unwrap();
        let back: Command = serde_json::from_str(&text).unwrap();
        assert_eq!(&back, command, "{text}");
    }

    #[test]
    fn every_command_reads_back_as_it_was_written() {
        round_trip(&Command::Create(Create {
            actor: HUMAN,
            numbering: Numbering::Next,
            definition: Definition::Decision(minifactory_model::Decision::new(
                DecisionId::new(1),
                "One writer",
            )),
        }));
        round_trip(&Command::Append(Append {
            actor: HUMAN,
            id: EntityId::Decision(DecisionId::new(1)),
            sequence: 1,
            event: Event::Decision(DecisionEvent::Accepted {
                decision: DecisionId::new(1),
            }),
        }));
        round_trip(&Command::Group(GroupWrite {
            actor: Role::Coder,
            mission: MissionId::new(1),
            changes: Group::new(vec![Change::Milestone(MilestoneEvent::Started {
                milestone: MilestoneId::new(1),
            })]),
            read: vec![Version {
                id: EntityId::Milestone(MilestoneId::new(1)),
                sequence: 1,
            }],
        }));
        round_trip(&Command::Allocate(Allocate {
            kind: Kind::Fix,
            ticket_type: None,
        }));
    }

    #[test]
    fn a_create_without_numbering_takes_the_next_number() {
        let text = r#"{"command":"create","actor":"coder","definition":{"kind":"decision","definition":{"id":"DEC-0003","title":"T","status":"proposed","body":""}}}"#;
        let command: Command = serde_json::from_str(text).unwrap();
        let Command::Create(create) = command else {
            panic!("{command:?}");
        };
        assert_eq!(create.numbering, Numbering::Next);
        assert_eq!(create.definition.kind(), Kind::Decision);
        assert_eq!(
            create.definition.id(),
            EntityId::Decision(DecisionId::new(3))
        );
    }

    #[test]
    fn queries_and_kinds_have_their_snake_case_names() {
        assert_eq!(
            serde_json::to_string(&Query::Entities { kind: Kind::Fix }).unwrap(),
            r#"{"query":"entities","kind":"fix"}"#
        );
        assert_eq!(
            serde_json::to_string(&Query::SyncId).unwrap(),
            r#"{"query":"sync_id"}"#
        );
        for kind in Kind::ALL {
            assert_eq!(minifactory_protocol::Kind::of(kind.entity_kind()), kind);
        }
    }

    #[test]
    fn a_refusal_carries_its_kind_and_its_message() {
        let moved = Refusal::Moved {
            id: EntityId::Decision(DecisionId::new(1)),
            expected: 1,
            current: 2,
        };
        assert_eq!(
            moved.to_string(),
            "DEC-0001 moved: read at sequence 1, now at 2"
        );
        let text = serde_json::to_string(&moved).unwrap();
        assert_eq!(
            text,
            r#"{"refusal":"moved","id":"DEC-0001","expected":1,"current":2}"#
        );
        assert_eq!(serde_json::from_str::<Refusal>(&text).unwrap(), moved);
    }

    #[test]
    fn a_bundle_reads_back_and_a_cut_one_is_refused() {
        let bundle = Bundle {
            files: vec![
                BundleFile {
                    path: "notes/a.md".to_owned(),
                    bytes: b"# A\n".to_vec(),
                },
                BundleFile {
                    path: "empty.md".to_owned(),
                    bytes: Vec::new(),
                },
            ],
        };
        let bytes = bundle.encode().unwrap();
        assert_eq!(Bundle::decode(&bytes).unwrap(), bundle);
        assert_eq!(Bundle::decode(b"").unwrap_err(), BundleError::Magic);
        let cut = bytes.get(..bytes.len() - 1).unwrap();
        assert_eq!(
            Bundle::decode(cut).unwrap_err(),
            BundleError::Truncated { index: 1 }
        );
        assert_eq!(Bundle::decode(b"MFB1").unwrap(), Bundle::default());
    }
}
