//! The views of Production on a fixture warehouse whose answers are worked out by hand.
//!
//! Ten missions are merged in the last 30 days, each validated at noon UTC `2 * i` days
//! ago (so a week and a day of the merge never depend on the hour the test runs), plus
//! MIS-0011, started and not merged. Minutes at each station, from validation to merge:
//!
//! | mission    | queue | coding | checks | review | human | merging | why                              |
//! |------------|-------|--------|--------|--------|-------|---------|----------------------------------|
//! | MIS-0001/2 | 10    | 75     | 30     | 30     | 120   | 5       | checks failed once, then passed  |
//! | MIS-0003   | 10    | 80     | 30     | 50     | 120   | 5       | first verdict not valid          |
//! | MIS-0004   | 10    | 60     | 20     | 30     | 120   | 5       | held 100 minutes while queued    |
//! | MIS-0005-10| 10    | 60     | 20     | 30     | 120   | 5       |                                  |

#[expect(
    dead_code,
    reason = "the views need only the warehouse; the events are the fixture's own"
)]
mod common;

use minifactory_events::views::PRODUCTION;
use minifactory_events::write::Writer;
use minifactory_events::{Envelope, Event, Ulid, Warehouse};
use minifactory_model::event::time::format_rfc3339;
use serde_json::{Value, json};

const DAY_MS: i64 = 86_400_000;
const MINUTE_MS: i64 = 60_000;
const MISSION: &str = "dev.minifactory.mission.recorded.v1";
const QUESTION: &str = "dev.minifactory.question.recorded.v1";

struct Fixture {
    warehouse: Warehouse,
    writer: Writer,
    now_ms: i64,
    noon_ms: i64,
    next: u64,
}

impl Fixture {
    fn new(warehouse: &Warehouse) -> Self {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| i64::try_from(elapsed.as_millis()).expect("a time"))
            .expect("after 1970");
        Self {
            warehouse: warehouse.clone(),
            writer: Writer::new(warehouse, "fixture"),
            now_ms,
            noon_ms: now_ms.div_euclid(DAY_MS) * DAY_MS + DAY_MS / 2,
            next: 1,
        }
    }

    fn push(&mut self, kind: &str, at_ms: i64, mission: Option<&str>, subject: &str, data: Value) {
        let mut event: Event = Envelope::new(
            Ulid::from_parts(
                u64::try_from(at_ms).expect("after 1970"),
                u128::from(self.next),
            ),
            "test://fixture",
            kind,
            &format_rfc3339(at_ms),
        );
        self.next += 1;
        event.mission = mission.map(str::to_owned);
        event.subject = Some(subject.to_owned());
        event.data = Some(data);
        self.writer.append(&event, self.now_ms).expect("appended");
    }

    /// One event of a mission, `minutes` after its start.
    fn mission(&mut self, id: &str, start_ms: i64, minutes: i64, event: &str, body: Value) {
        let data = json!({
            "entity": id, "event": event, "head": "0",
            "record": {"event": {event: body}},
        });
        self.push(MISSION, start_ms + minutes * MINUTE_MS, Some(id), id, data);
    }

    /// A mission through every station in the minutes of the table above, then merged.
    fn merged(&mut self, n: i64) {
        let id = format!("MIS-{n:04}");
        let start = self.noon_ms - 2 * n * DAY_MS;
        let body = json!({"mission": id});
        let step = |this: &mut Self, at: i64, event: &str| {
            this.mission(&id, start, at, event, body.clone());
        };
        let verdict = |this: &mut Self, at: i64, verdict: &str| {
            this.mission(
                &id,
                start,
                at,
                "verdict",
                json!({"mission": id, "verdict": verdict}),
            );
        };
        step(self, 0, "validated");
        match n {
            4 => {
                step(self, 5, "held");
                step(self, 105, "released");
                step(self, 110, "started");
                self.coding_to_merge(&id, start, 110);
            }
            1 | 2 => {
                step(self, 10, "started");
                step(self, 70, "review_requested");
                step(self, 70, "change_opened");
                step(self, 90, "checks_failed");
                step(self, 105, "review_requested");
                step(self, 105, "change_opened");
                step(self, 115, "checks_passed");
                verdict(self, 145, "valid");
                step(self, 145, "human_requested");
                step(self, 265, "human_approved");
                step(self, 270, "merged");
            }
            3 => {
                step(self, 10, "started");
                step(self, 70, "review_requested");
                step(self, 70, "change_opened");
                step(self, 90, "checks_passed");
                verdict(self, 120, "not_valid");
                step(self, 140, "review_requested");
                step(self, 140, "change_opened");
                step(self, 150, "checks_passed");
                verdict(self, 170, "valid");
                step(self, 170, "human_requested");
                step(self, 290, "human_approved");
                step(self, 295, "merged");
            }
            _ => {
                step(self, 10, "started");
                self.coding_to_merge(&id, start, 10);
            }
        }
    }

    /// Coding of 60 minutes, then the base path to merge: 20 minutes of checks, 30 of
    /// review, 120 at the human gate and 5 to merge.
    fn coding_to_merge(&mut self, id: &str, start: i64, started: i64) {
        let body = json!({"mission": id});
        let at = started + 60;
        for (offset, event) in [
            (0, "review_requested"),
            (0, "change_opened"),
            (20, "checks_passed"),
            (50, "human_requested"),
            (170, "human_approved"),
            (175, "merged"),
        ] {
            self.mission(id, start, at + offset, event, body.clone());
        }
        self.mission(
            id,
            start,
            at + 50,
            "verdict",
            json!({"mission": id, "verdict": "valid"}),
        );
    }

    fn question(&mut self, id: &str, asked_day: i64, minutes: i64, answer: &str) {
        let start = self.noon_ms - asked_day * DAY_MS;
        for (at, event) in [(0, "created"), (minutes, answer)] {
            let data = json!({"entity": id, "event": event, "head": "0", "record": {}});
            self.push(QUESTION, start + at * MINUTE_MS, None, id, data);
        }
    }

    /// A session seen on the day `days_ago` days back.
    fn session(&mut self, id: &str, days_ago: i64) {
        let at = self.noon_ms - days_ago * DAY_MS;
        let mut event: Event = Envelope::new(
            Ulid::from_parts(
                u64::try_from(at).expect("after 1970"),
                u128::from(self.next),
            ),
            "test://fixture",
            "test.event.v1",
            &format_rfc3339(at),
        );
        self.next += 1;
        event.session = Some(id.to_owned());
        event.data = Some(json!({}));
        self.writer.append(&event, self.now_ms).expect("appended");
    }

    fn view(&self, name: &str) -> Vec<Vec<Value>> {
        let (_, sql) = PRODUCTION
            .iter()
            .find(|(known, _)| *known == name)
            .expect("a view");
        self.warehouse.query(sql).expect("the view answers").rows
    }
}

fn fixture(warehouse: &Warehouse) -> Fixture {
    let mut fixture = Fixture::new(warehouse);
    for n in 1..=10 {
        fixture.merged(n);
    }
    // Started three hours ago, not merged: it is no part of the line.
    let started = fixture.now_ms - 3 * 60 * MINUTE_MS;
    fixture.mission(
        "MIS-0011",
        started,
        0,
        "validated",
        json!({"mission": "MIS-0011"}),
    );
    fixture.mission(
        "MIS-0011",
        started,
        10,
        "started",
        json!({"mission": "MIS-0011"}),
    );
    fixture.question("QST-0001", 3, 60, "answered");
    fixture.question("QST-0002", 4, 30, "answered_from_record");
    fixture.question("QST-0003", 5, 120, "assumed");
    // Sessions a day: 1, 2, 3 and 4 on the last four days.
    for (days_ago, count) in [(0, 1), (1, 2), (2, 3), (3, 4)] {
        for k in 0..count {
            fixture.session(&format!("SES-{days_ago}-{k}"), days_ago);
        }
    }
    fixture
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

fn near(value: &Value, expected: f64) {
    assert!(
        (number(value) - expected).abs() < 1e-6,
        "{value} is not {expected}"
    );
}

#[test]
fn the_line_has_the_medians_yields_and_bottleneck_worked_out_by_hand() {
    let (_dir, warehouse) = common::warehouse();
    let rows = fixture(&warehouse).view("production_line");
    // station, ord, missions, median minutes, first-try yield, what met it, bottleneck.
    let expected = [
        ("queue", 10.0, 10.0, 0.9, 1, false),
        ("coding", 10.0, 60.0, 1.0, 0, false),
        ("checks", 10.0, 20.0, 0.8, 2, false),
        ("review", 10.0, 30.0, 0.9, 1, false),
        ("human", 10.0, 120.0, 1.0, 0, true),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, (station, missions, median, yield_, met, bottleneck)) in rows.iter().zip(expected) {
        assert_eq!(row[0], json!(station));
        near(&row[2], missions);
        near(&row[3], median);
        near(&row[4], yield_);
        assert_eq!(row[5], json!(met), "{station}");
        assert_eq!(row[6], json!(bottleneck), "{station}");
    }
}

#[test]
fn a_step_that_failed_once_then_passed_counts_against_the_first_try() {
    let (_dir, warehouse) = common::warehouse();
    let rows = fixture(&warehouse).view("production_line");
    // MIS-0001 and MIS-0002 passed their checks in the end, and still count against them.
    let checks = rows
        .iter()
        .find(|row| row[0] == json!("checks"))
        .expect("checks");
    near(&checks[4], 0.8);
    // MIS-0003 was sent back by its review and passed on the second try.
    let review = rows
        .iter()
        .find(|row| row[0] == json!("review"))
        .expect("review");
    near(&review[4], 0.9);
}

#[test]
fn the_first_pass_yield_is_the_missions_merged_with_every_step_right_the_first_time() {
    let (_dir, warehouse) = common::warehouse();
    let rows = fixture(&warehouse).view("production_summary");
    // Merged 10, started 11 (MIS-0011 too); MIS-0001 to MIS-0004 went back once: 6 of 10.
    assert_eq!(rows[0][0], json!(10));
    assert_eq!(rows[0][1], json!(11));
    near(&rows[0][2], 0.6);
}

#[test]
fn the_time_by_phase_is_a_share_of_the_minutes_of_the_line() {
    let (_dir, warehouse) = common::warehouse();
    let rows = fixture(&warehouse).view("production_time");
    // 100 + 650 + 230 + 320 + 1200 = 2500 minutes.
    let expected = [
        ("queue", 100.0),
        ("coding", 650.0),
        ("checks", 230.0),
        ("review", 320.0),
        ("human", 1200.0),
    ];
    for (row, (phase, minutes)) in rows.iter().zip(expected) {
        assert_eq!(row[0], json!(phase));
        near(&row[2], minutes);
        near(&row[3], minutes / 2500.0);
    }
    let missions = fixture_missions(&warehouse);
    assert_eq!(missions.len(), 10);
    // MIS-0003: queue, coding, checks, review, human.
    let third = &missions[2];
    assert_eq!(third[0], json!("MIS-0003"));
    for (cell, minutes) in third[1..].iter().zip([10.0, 80.0, 30.0, 50.0, 120.0]) {
        near(cell, minutes);
    }
}

fn fixture_missions(warehouse: &Warehouse) -> Vec<Vec<Value>> {
    Fixture::new(warehouse).view("production_missions")
}

#[test]
fn output_and_lead_time_are_counted_by_week_of_the_merge() {
    let (_dir, warehouse) = common::warehouse();
    let fixture = fixture(&warehouse);
    let output = fixture.view("production_output");
    assert_eq!(output.len(), 12);
    // Merged 2, 4, 6 days ago, then 8, 10, 12, then 14, 16, 18, 20.
    let weekly = [3, 3, 4];
    for (row, merged) in output.iter().zip(weekly.into_iter().chain([0; 9])) {
        assert_eq!(row[1], json!(merged));
    }
    near(&output[0][2], 2.5);
    let lead = fixture.view("production_lead_time");
    // Medians of the minutes from validation to merge: 270, 270, 295 then 345, 245, 245,
    // then 245 four times; a week with no merge has none.
    near(&lead[0][1], 270.0 / 60.0);
    near(&lead[1][1], 245.0 / 60.0);
    near(&lead[2][1], 245.0 / 60.0);
    assert!(lead[3][1].is_null());
}

#[test]
fn activity_is_the_sessions_a_day_in_four_steps() {
    let (_dir, warehouse) = common::warehouse();
    let rows = fixture(&warehouse).view("production_activity");
    assert_eq!(rows.len(), 84);
    let levels: Vec<(Value, Value)> = rows[..5]
        .iter()
        .map(|row| (row[1].clone(), row[2].clone()))
        .collect();
    assert_eq!(
        levels,
        vec![
            (json!(1), json!(1)),
            (json!(2), json!(2)),
            (json!(3), json!(3)),
            (json!(4), json!(4)),
            (json!(0), json!(0)),
        ]
    );
}

#[test]
fn stoppages_say_what_stopped_a_mission_and_who_answered_the_questions() {
    let (_dir, warehouse) = common::warehouse();
    let fixture = fixture(&warehouse);
    let stoppages = fixture.view("production_stoppages");
    // cause, how often, hours lost: the largest first.
    let expected = [
        ("waiting on the human gate", 10, 20.0),
        ("questions to the human", 3, 3.5),
        ("sent back by the checks", 2, 0.5),
        ("fix rounds", 1, 20.0 / 60.0),
        ("assumed answers contradicted", 0, 0.0),
    ];
    assert_eq!(stoppages.len(), expected.len());
    for (row, (cause, count, hours)) in stoppages.iter().zip(expected) {
        assert_eq!(row[0], json!(cause));
        assert_eq!(row[1], json!(count), "{cause}");
        near(&row[2], hours);
    }
    let answers = fixture.view("production_answers");
    let counts: Vec<(Value, Value)> = answers
        .iter()
        .map(|row| (row[0].clone(), row[1].clone()))
        .collect();
    assert_eq!(
        counts,
        vec![
            (json!("agent"), json!(1)),
            (json!("human"), json!(1)),
            (json!("nobody"), json!(1)),
        ]
    );
}

#[test]
fn an_empty_warehouse_answers_every_view_without_failing() {
    let (_dir, warehouse) = common::warehouse();
    for (name, sql) in PRODUCTION {
        warehouse
            .query(sql)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

#[test]
fn every_view_is_one_select_the_server_accepts() {
    let (_dir, warehouse) = common::warehouse();
    for (name, sql) in PRODUCTION {
        warehouse
            .query_readonly(sql, std::time::Duration::from_secs(30))
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}
