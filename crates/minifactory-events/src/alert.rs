//! Alert rules (DEC-0090): one rule per file in `rules/alerts/*.toml`, evaluated over the
//! warehouse. A rule fires when its value passes the threshold in both its long and its
//! short window, over at least `min_count` events, for `for`; it resolves once it has
//! not held for `keep_firing_for`. A fired or a resolved alert is itself an event.

use std::collections::BTreeMap;
use std::path::Path;

use minifactory_model::event::registry::{ALERT_FIRED, ALERT_RESOLVED};
use minifactory_model::event::time::format_rfc3339;
use minifactory_model::event::{Actor, Envelope};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Event, EventsError, Warehouse, new_id};

/// Where an alert goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Reaches the human now.
    Inbox,
    /// Waits for the next inspection.
    Inspection,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Severity::Inbox => "inbox",
            Severity::Inspection => "inspection",
        }
    }
}

/// A rule as written in its file. Durations are a number and a unit: `30s`, `10m`,
/// `2h`, `1d`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleFile {
    name: String,
    query: String,
    threshold: f64,
    window: String,
    #[serde(default)]
    short_window: Option<String>,
    #[serde(default, rename = "for")]
    hold: Option<String>,
    #[serde(default)]
    keep_firing_for: Option<String>,
    #[serde(default)]
    min_count: u64,
    severity: Severity,
    #[serde(default)]
    annotation: String,
}

/// A rule, read and checked.
///
/// `query` reads the view `events` and returns one row per group with the columns
/// `grp`, `value` and `n` (how many events the value is over). It holds `{since}`
/// where the start of the window goes, as a `timestamptz` literal.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub name: String,
    pub query: String,
    pub threshold: f64,
    pub window_ms: i64,
    pub short_window_ms: Option<i64>,
    pub for_ms: i64,
    pub keep_firing_for_ms: i64,
    pub min_count: u64,
    pub severity: Severity,
    pub annotation: String,
}

/// A duration in milliseconds.
pub fn parse_duration(text: &str) -> Option<i64> {
    let text = text.trim();
    let split = text.find(|c: char| !c.is_ascii_digit())?;
    let (number, unit) = text.split_at(split);
    let number: i64 = number.parse().ok()?;
    let unit_ms = match unit {
        "ms" => 1,
        "s" => 1_000,
        "m" => 60_000,
        "h" => 3_600_000,
        "d" => 86_400_000,
        _ => return None,
    };
    number.checked_mul(unit_ms)
}

impl Rule {
    pub fn parse(text: &str, path: &Path) -> Result<Self, EventsError> {
        let fail = |cause: String| EventsError::Config {
            path: path.to_path_buf(),
            cause,
        };
        let file: RuleFile = toml::from_str(text).map_err(|err| fail(err.message().to_owned()))?;
        let duration = |field: &str, value: &str| {
            parse_duration(value).ok_or_else(|| {
                fail(format!(
                    "`{field}` is {value:?}, not a duration such as 30s, 10m, 2h or 1d"
                ))
            })
        };
        if file.name.trim().is_empty() {
            return Err(fail("`name` is empty".to_owned()));
        }
        if !file.query.contains("{since}") {
            return Err(fail(
                "`query` has no {since}, where the window starts".to_owned(),
            ));
        }
        let window_ms = duration("window", &file.window)?;
        let short_window_ms = file
            .short_window
            .as_deref()
            .map(|value| duration("short_window", value))
            .transpose()?;
        if short_window_ms.is_some_and(|short| short > window_ms) {
            return Err(fail("`short_window` is longer than `window`".to_owned()));
        }
        Ok(Self {
            name: file.name,
            query: file.query,
            threshold: file.threshold,
            window_ms,
            short_window_ms,
            for_ms: file
                .hold
                .as_deref()
                .map(|v| duration("for", v))
                .transpose()?
                .unwrap_or(0),
            keep_firing_for_ms: file
                .keep_firing_for
                .as_deref()
                .map(|v| duration("keep_firing_for", v))
                .transpose()?
                .unwrap_or(0),
            min_count: file.min_count,
            severity: file.severity,
            annotation: file.annotation,
        })
    }

    /// The rules of `dir`, one per `.toml` file, in file name order; none when the
    /// directory does not exist.
    pub fn read_dir(dir: &Path) -> Result<Vec<Self>, EventsError> {
        let mut rules = Vec::new();
        for file in Warehouse::files_in(dir, ".toml")? {
            let text = std::fs::read_to_string(&file).map_err(EventsError::io("read", &file))?;
            rules.push(Self::parse(&text, &file)?);
        }
        Ok(rules)
    }
}

/// The value of one group over one window.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub value: f64,
    pub count: u64,
}

/// A rule's groups over its long and its short window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Observed {
    pub long: BTreeMap<String, Observation>,
    pub short: BTreeMap<String, Observation>,
}

/// Where one group of one rule stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum GroupState {
    /// The condition holds since `since`, not yet for `for`.
    Pending { since: i64 },
    /// Fired; the condition last held at `last_held`.
    Firing { since: i64, last_held: i64 },
}

/// The state of every rule, kept between evaluations: rule, then group.
pub type AlertState = BTreeMap<String, BTreeMap<String, GroupState>>;

#[derive(Debug, Clone, PartialEq)]
pub enum Transition {
    Fired {
        group: String,
        value: f64,
        count: u64,
        since: i64,
    },
    Resolved {
        group: String,
        value: f64,
        count: u64,
        since: i64,
    },
}

impl Rule {
    /// One evaluation at `now_ms`: the new state of the rule's groups and what changed.
    pub fn step(
        &self,
        observed: &Observed,
        state: &BTreeMap<String, GroupState>,
        now_ms: i64,
    ) -> (BTreeMap<String, GroupState>, Vec<Transition>) {
        let holds = |group: &str| -> bool {
            let Some(long) = observed.long.get(group) else {
                return false;
            };
            let short_holds = match self.short_window_ms {
                Some(_) => observed
                    .short
                    .get(group)
                    .is_some_and(|short| short.value > self.threshold),
                None => true,
            };
            long.count >= self.min_count && long.value > self.threshold && short_holds
        };
        let observation = |group: &str| {
            observed.long.get(group).cloned().unwrap_or(Observation {
                value: 0.0,
                count: 0,
            })
        };
        let mut groups: Vec<&String> = observed.long.keys().chain(state.keys()).collect();
        groups.sort();
        groups.dedup();
        let mut next = BTreeMap::new();
        let mut transitions = Vec::new();
        for group in groups {
            let held = holds(group);
            let seen = observation(group);
            match (state.get(group).copied(), held) {
                (None, false) => {}
                (None, true) => {
                    if self.for_ms == 0 {
                        transitions.push(Transition::Fired {
                            group: group.clone(),
                            value: seen.value,
                            count: seen.count,
                            since: now_ms,
                        });
                        next.insert(
                            group.clone(),
                            GroupState::Firing {
                                since: now_ms,
                                last_held: now_ms,
                            },
                        );
                    } else {
                        next.insert(group.clone(), GroupState::Pending { since: now_ms });
                    }
                }
                (Some(GroupState::Pending { .. }), false) => {}
                (Some(GroupState::Pending { since }), true) => {
                    if now_ms - since >= self.for_ms {
                        transitions.push(Transition::Fired {
                            group: group.clone(),
                            value: seen.value,
                            count: seen.count,
                            since,
                        });
                        next.insert(
                            group.clone(),
                            GroupState::Firing {
                                since,
                                last_held: now_ms,
                            },
                        );
                    } else {
                        next.insert(group.clone(), GroupState::Pending { since });
                    }
                }
                (Some(GroupState::Firing { since, .. }), true) => {
                    next.insert(
                        group.clone(),
                        GroupState::Firing {
                            since,
                            last_held: now_ms,
                        },
                    );
                }
                (Some(GroupState::Firing { since, last_held }), false) => {
                    if now_ms - last_held >= self.keep_firing_for_ms {
                        transitions.push(Transition::Resolved {
                            group: group.clone(),
                            value: seen.value,
                            count: seen.count,
                            since,
                        });
                    } else {
                        next.insert(group.clone(), GroupState::Firing { since, last_held });
                    }
                }
            }
        }
        (next, transitions)
    }

    /// What the rule's query returns over the window that ends at `now_ms`.
    pub fn observe(
        &self,
        engine: &crate::engine::Engine,
        now_ms: i64,
    ) -> Result<Observed, EventsError> {
        let window = |length: i64| -> Result<BTreeMap<String, Observation>, EventsError> {
            let since = format!("cast('{}' as timestamptz)", format_rfc3339(now_ms - length));
            let sql = self.query.replace("{since}", &since);
            let table = engine.table(&format!(
                "select cast(grp as varchar) as grp, cast(value as double) as value, cast(n as bigint) as n from ({sql})"
            ))?;
            let mut groups = BTreeMap::new();
            for row in table.rows {
                let cell = |index: usize| row.get(index).cloned().unwrap_or(Value::Null);
                groups.insert(
                    cell(0).as_str().unwrap_or_default().to_owned(),
                    Observation {
                        value: cell(1).as_f64().unwrap_or(0.0),
                        count: cell(2).as_u64().unwrap_or(0),
                    },
                );
            }
            Ok(groups)
        };
        let long = window(self.window_ms)?;
        let short = match self.short_window_ms {
            Some(length) => window(length)?,
            None => BTreeMap::new(),
        };
        Ok(Observed { long, short })
    }

    /// The event a transition is written as.
    pub fn event_of(
        &self,
        transition: &Transition,
        source: &str,
        now_ms: i64,
    ) -> Result<Event, EventsError> {
        let (kind, group, value, count, since) = match transition {
            Transition::Fired {
                group,
                value,
                count,
                since,
            } => (ALERT_FIRED, group, value, count, since),
            Transition::Resolved {
                group,
                value,
                count,
                since,
            } => (ALERT_RESOLVED, group, value, count, since),
        };
        let mut event: Event =
            Envelope::new(new_id(now_ms)?, source, kind, &format_rfc3339(now_ms));
        event.subject = Some(self.name.clone());
        event.actor = Some(Actor::Cli);
        event.recordedtime = Some(format_rfc3339(now_ms));
        event.data = Some(json!({
            "rule": self.name,
            "group": group,
            "value": value,
            "threshold": self.threshold,
            "count": count,
            "severity": self.severity.as_str(),
            "annotation": self.annotation,
            "since": format_rfc3339(*since),
        }));
        Ok(event)
    }
}

/// Reads the state kept in `path`; empty when there is none.
pub fn read_state(path: &Path) -> Result<AlertState, EventsError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(AlertState::new()),
        Err(err) => Err(EventsError::io("read", path)(err)),
    }
}

/// Writes the state to `path`, through a file renamed into place.
pub fn write_state(path: &Path, state: &AlertState) -> Result<(), EventsError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(EventsError::io("create", dir))?;
    }
    let aside = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(state)?;
    std::fs::write(&aside, text).map_err(EventsError::io("write", &aside))?;
    std::fs::rename(&aside, path).map_err(EventsError::io("rename", &aside))
}

/// Evaluates every rule at `now_ms`, appends the events of the transitions with
/// `writer`, then keeps the new state, and returns those events. The state is written
/// last: an append that fails leaves the old state, so the transition comes again.
pub fn evaluate(
    warehouse: &Warehouse,
    rules: &[Rule],
    source: &str,
    now_ms: i64,
    writer: &mut crate::write::Writer,
) -> Result<Vec<Event>, EventsError> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    let engine = warehouse.connect()?;
    let path = warehouse.alert_state();
    let mut state = read_state(&path)?;
    let mut events = Vec::new();
    for rule in rules {
        let observed = rule.observe(&engine, now_ms)?;
        let current = state.remove(&rule.name).unwrap_or_default();
        let (next, transitions) = rule.step(&observed, &current, now_ms);
        for transition in &transitions {
            events.push(rule.event_of(transition, source, now_ms)?);
        }
        if !next.is_empty() {
            state.insert(rule.name.clone(), next);
        }
    }
    // Rules removed since the last evaluation drop their state.
    state.retain(|name, _| rules.iter().any(|rule| &rule.name == name));
    for event in &events {
        writer.append(event, now_ms)?;
    }
    write_state(&path, &state)?;
    Ok(events)
}

/// One line for a transition's event.
pub fn describe(event: &Event) -> String {
    let field = |name: &str| {
        event
            .data
            .as_ref()
            .and_then(|data| data.get(name))
            .cloned()
            .unwrap_or(Value::Null)
    };
    format!(
        "{} {} {} value {}",
        if event.kind == ALERT_FIRED {
            "fired"
        } else {
            "resolved"
        },
        field("rule").as_str().unwrap_or_default(),
        field("group").as_str().unwrap_or_default(),
        field("value")
    )
}
