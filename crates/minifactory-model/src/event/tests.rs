use serde_json::{Value, json};

use super::time::{day_of, format_rfc3339, parse_day, parse_rfc3339};
use super::*;
use crate::EntityKind;

const ID: &str = "01JE0000000000000000000000";

fn valid() -> Value {
    json!({
        "specversion": "1.0",
        "id": ID,
        "source": "minifactory://cli/host",
        "type": "dev.minifactory.mission.recorded.v1",
        "time": "2026-12-04T10:00:00Z",
    })
}

fn parse(value: Value) -> Envelope<Value> {
    serde_json::from_value(value).expect("an envelope")
}

#[test]
fn a_complete_event_is_valid() {
    assert_eq!(parse(valid()).validate(), Ok(()));
}

#[test]
fn each_missing_required_attribute_is_named() {
    for attribute in ["id", "source", "type", "time", "specversion"] {
        let mut value = valid();
        value
            .as_object_mut()
            .expect("an object")
            .remove(attribute)
            .expect("present");
        assert_eq!(
            parse(value).validate(),
            Err(EnvelopeIssue::Missing { attribute }),
            "{attribute}"
        );
    }
}

#[test]
fn an_unregistered_type_from_a_minifactory_source_is_refused() {
    let mut value = valid();
    value["type"] = json!("dev.minifactory.mission.unknown.v1");
    let issue = parse(value).validate().expect_err("refused");
    assert!(matches!(issue, EnvelopeIssue::Unregistered { .. }));
    assert!(issue.to_string().contains("`type`"), "{issue}");
}

#[test]
fn another_producers_type_stays_its_own() {
    let mut value = valid();
    value["source"] = json!("claude-code://session-1");
    value["type"] = json!("claude_code.tool_result");
    assert_eq!(parse(value).validate(), Ok(()));
}

#[test]
fn a_bad_id_or_time_is_named() {
    let mut value = valid();
    value["id"] = json!("not-a-ulid");
    assert!(matches!(
        parse(value).validate(),
        Err(EnvelopeIssue::Id { .. })
    ));
    let mut value = valid();
    value["time"] = json!("yesterday");
    assert!(matches!(
        parse(value).validate(),
        Err(EnvelopeIssue::Time {
            attribute: "time",
            ..
        })
    ));
    let mut value = valid();
    value["recordedtime"] = json!("2026-13-01T00:00:00Z");
    assert!(matches!(
        parse(value).validate(),
        Err(EnvelopeIssue::Time {
            attribute: "recordedtime",
            ..
        })
    ));
}

#[test]
fn every_registered_type_has_a_schema_and_a_version() {
    assert!(!REGISTRY.is_empty());
    for known in REGISTRY {
        assert!(
            registry::version_of(known.name).is_some(),
            "{} has no .vN suffix",
            known.name
        );
        let schema: Value = serde_json::from_str(known.schema)
            .unwrap_or_else(|err| panic!("the schema of {} is not JSON: {err}", known.name));
        assert_eq!(schema["$id"], json!(known.name), "{}", known.name);
        assert_eq!(schema["type"], json!("object"), "{}", known.name);
    }
    let mut names: Vec<_> = REGISTRY.iter().map(|known| known.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), REGISTRY.len(), "a type is registered twice");
}

#[test]
fn the_checks_run_and_job_types_are_registered() {
    for name in [registry::CHECKS_RUN, registry::CHECKS_JOB] {
        assert!(registered(name).is_some(), "{name}");
    }
    let mut value = valid();
    value["source"] = json!("minifactory://server/host");
    value["type"] = json!(registry::CHECKS_RUN);
    assert_eq!(parse(value).validate(), Ok(()));
}

#[test]
fn every_entity_kind_has_its_recorded_type() {
    for kind in EntityKind::ALL {
        assert!(
            registered(registry::recorded_type(kind)).is_some(),
            "{kind:?}"
        );
    }
}

#[test]
fn the_version_suffix_is_read() {
    assert_eq!(registry::version_of("a.b.v12"), Some(12));
    assert_eq!(registry::version_of("a.b.v"), None);
    assert_eq!(registry::version_of("a.b"), None);
}

#[test]
fn an_envelope_round_trips_without_its_empty_extensions() {
    let mut envelope: Envelope<Value> = Envelope::new(
        Ulid::from_parts(1, 2),
        "minifactory://cli/host",
        ALERT_KIND,
        "2026-12-04T10:00:00.000Z",
    );
    envelope.actor = Some(Actor::Cli);
    let text = serde_json::to_string(&envelope).expect("serializes");
    assert!(!text.contains("subject"), "{text}");
    assert!(text.contains("\"type\":"), "{text}");
    assert!(text.contains("\"actor\":\"cli\""), "{text}");
    let back: Envelope<Value> = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, envelope);
}

const ALERT_KIND: &str = registry::ALERT_FIRED;

#[test]
fn ulids_round_trip_and_sort_by_time() {
    let early = Ulid::from_parts(1_000, u128::MAX);
    let late = Ulid::from_parts(1_001, 0);
    assert!(early.to_string() < late.to_string());
    assert_eq!(Ulid::parse(&early.to_string()), Ok(early));
    assert_eq!(early.ms(), 1_000);
    assert_eq!(Ulid::parse(&early.to_string().to_lowercase()), Ok(early));
    assert_eq!(
        Ulid::parse("8ZZZZZZZZZZZZZZZZZZZZZZZZZ"),
        Err(UlidError::Overflow)
    );
    assert_eq!(Ulid::parse("01JE"), Err(UlidError::Length(4)));
    assert!(matches!(
        Ulid::parse("01JE000000000000000000000U"),
        Err(UlidError::Character('U'))
    ));
}

#[test]
fn times_round_trip_through_rfc_3339() {
    for ms in [0, 1, 951_782_400_000, 1_764_844_200_123, 4_102_444_799_999] {
        assert_eq!(parse_rfc3339(&format_rfc3339(ms)), Some(ms), "{ms}");
    }
    assert_eq!(format_rfc3339(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(
        parse_rfc3339("2026-12-04T10:00:00+01:00"),
        parse_rfc3339("2026-12-04T09:00:00Z")
    );
    assert_eq!(
        parse_rfc3339("2026-12-04T10:00:00.5Z"),
        Some(parse_rfc3339("2026-12-04T10:00:00Z").expect("a time") + 500)
    );
    assert_eq!(parse_rfc3339("2026-02-30T00:00:00Z"), None);
    assert_eq!(parse_rfc3339("2026-12-04 10:00:00Z"), None);
    assert_eq!(parse_rfc3339("2026-12-04T10:00:00"), None);
    assert_eq!(day_of(1_764_844_200_123), "2025-12-04");
    assert_eq!(parse_day("2024-02-29"), Some(19_782));
    assert_eq!(parse_day("2023-02-29"), None);
}
