//! MIS-0087: the rule file's refusals, the facts of each note type, the selection and
//! the proposals of a rule set.

use super::*;
use crate::flow::{MissionSnapshot, MissionState};
use crate::id::{
    EntityId, MilestoneId, MissionId, NoteId, QuestionId, SessionId, TicketId, TrapId,
};
use crate::note::{NoteAuthor, NoteLink};
use crate::plain_note::Note;
use crate::progress::Timestamp;
use crate::question::Question;
use crate::role::{HumanForm, Role};
use crate::session::{Ending, Session, SessionEnd};
use crate::ticket::{Properties, Source, Ticket, TicketStatus, TicketType};
use crate::trap::Trap;

// ---------------------------------------------------------------------------------
// Milestone 1: parsing.

const EXAMPLE: &str = r#"
[[rule]]
name = "small-debts-on-one-file"
types = ["debt"]
status = ["open"]
effort = ["XS", "S"]
group = "file"
at_least = 5

[rule.propose]
title = "Harden a file where small debts gather"
difficulty = "low"
model = "sonnet"

[[rule]]
name = "critical-defect-or-risk"
types = ["defect", "risk"]
status = ["open"]
severity = ["critical"]
at_least = 1

[rule.alert]
title = "A critical defect or risk is open"
level = "critical"

[[rule]]
name = "question-left-open"
types = ["question"]
status = ["open"]
blocking = false
missions_since = 10
at_least = 1

[rule.inbox]
title = "A question has waited ten missions"
"#;

/// One rule's text: the defaults a test overrides key by key. `"-"` removes a key, and
/// the key `action` replaces the action table.
fn text(overrides: &[(&str, &str)]) -> String {
    let mut keys: Vec<(String, String)> = [
        ("name", "\"r\""),
        ("types", "[\"debt\"]"),
        ("status", "[\"open\"]"),
        ("at_least", "1"),
    ]
    .iter()
    .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
    .collect();
    let mut action = "[rule.inbox]\ntitle = \"T\"\n".to_owned();
    for (key, value) in overrides {
        if *key == "action" {
            action = (*value).to_owned();
            continue;
        }
        keys.retain(|(k, _)| k != key);
        if *value != "-" {
            keys.push(((*key).to_owned(), (*value).to_owned()));
        }
    }
    let mut out = String::from("[[rule]]\n");
    for (key, value) in keys {
        out.push_str(&format!("{key} = {value}\n"));
    }
    out.push_str(&action);
    out
}

fn ok(overrides: &[(&str, &str)]) -> Rule {
    let text = text(overrides);
    let set = parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(set.rules.len(), 1);
    set.rules.into_iter().next().unwrap()
}

fn name(text: &str) -> RuleName {
    text.parse().unwrap()
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn the_example_rules_parse_into_the_values_written() {
    let set = parse(EXAMPLE).unwrap();
    assert_eq!(set.rules.len(), 3);
    let [debts, critical, question] = &set.rules[..] else {
        panic!("three rules");
    };

    assert_eq!(debts.name, name("small-debts-on-one-file"));
    assert_eq!(debts.types, [NoteType::Debt]);
    assert_eq!(debts.status, ["open"]);
    assert_eq!(debts.effort, [Effort::Xs, Effort::S]);
    assert_eq!(debts.group, Some(Grouping::File));
    assert_eq!(debts.at_least.get(), 5);
    assert_eq!(debts.missions_since, None);
    assert_eq!(debts.blocking, None);
    assert!(debts.scope.is_empty() && debts.files.is_empty());
    assert!(debts.priority.is_empty() && debts.severity.is_empty());
    assert_eq!(
        debts.action,
        Action::Propose {
            title: "Harden a file where small debts gather".to_owned(),
            difficulty: Difficulty::Low,
            model: "sonnet".parse().unwrap(),
        }
    );

    assert_eq!(critical.name, name("critical-defect-or-risk"));
    assert_eq!(critical.types, [NoteType::Defect, NoteType::Risk]);
    assert_eq!(critical.severity, [Severity::Critical]);
    assert_eq!(critical.group, None);
    assert_eq!(critical.at_least.get(), 1);
    assert_eq!(
        critical.action,
        Action::Alert {
            title: "A critical defect or risk is open".to_owned(),
            level: Level::Critical,
        }
    );

    assert_eq!(question.name, name("question-left-open"));
    assert_eq!(question.types, [NoteType::Question]);
    assert_eq!(question.blocking, Some(false));
    assert_eq!(question.missions_since.map(NonZeroU32::get), Some(10));
    assert_eq!(
        question.action,
        Action::Inbox {
            title: "A question has waited ten missions".to_owned()
        }
    );
}

#[test]
fn a_file_of_comments_and_an_empty_file_hold_no_rules() {
    assert_eq!(parse("# nothing yet\n# [[rule]]\n").unwrap().rules, []);
    assert_eq!(parse("").unwrap().rules, []);
}

#[test]
fn a_rule_using_every_optional_key_a_type_set_allows_parses() {
    // No type set has every property (a defect has no priority, a debt no severity), so
    // the properties are split over the two sets that carry the most.
    let rule = ok(&[
        ("types", "[\"defect\"]"),
        ("status", "[\"open\", \"done\"]"),
        ("scope", "[\"project\", \"initiative\", \"mission\"]"),
        ("severity", "[\"critical\", \"high\"]"),
        ("effort", "[\"XS\"]"),
        ("evidence", "[\"reproduced\", \"read only\"]"),
        ("actor", "[\"crafted\"]"),
        ("files", "[\"src/**\", \"*.rs\"]"),
        ("missions_since", "3"),
        ("group", "\"file\""),
        ("at_least", "4"),
        (
            "action",
            "[rule.propose]\ntitle = \"T\"\ndifficulty = \"high\"\nmodel = \"opus\"\n",
        ),
    ]);
    assert_eq!(rule.types, [NoteType::Defect]);
    assert_eq!(rule.status, ["open", "done"]);
    assert_eq!(
        rule.scope,
        [
            ScopeKind::Project,
            ScopeKind::Initiative,
            ScopeKind::Mission
        ]
    );
    assert_eq!(rule.severity, [Severity::Critical, Severity::High]);
    assert_eq!(rule.effort, [Effort::Xs]);
    assert_eq!(rule.evidence, [Evidence::Reproduced, Evidence::ReadOnly]);
    assert_eq!(rule.actor, [Actor::Crafted]);
    assert_eq!(rule.files, ["src/**", "*.rs"]);
    assert_eq!(rule.missions_since.map(NonZeroU32::get), Some(3));
    assert_eq!(rule.group, Some(Grouping::File));
    assert_eq!(rule.at_least.get(), 4);
    assert!(matches!(rule.action, Action::Propose { .. }));

    let debt = ok(&[("priority", "[\"urgent\"]"), ("effort", "[\"M\"]")]);
    assert_eq!(debt.priority, [Priority::Urgent]);
    let alert = ok(&[
        ("types", "[\"alert\"]"),
        ("status", "[\"triage\"]"),
        ("level", "[\"warning\"]"),
    ]);
    assert_eq!(alert.level, [Level::Warning]);
    let question = ok(&[
        ("types", "[\"question\"]"),
        ("status", "[\"open\"]"),
        ("blocking", "true"),
    ]);
    assert_eq!(question.blocking, Some(true));
}

#[test]
fn a_status_may_belong_to_only_one_listed_type_and_a_property_is_shared_by_all() {
    let rule = ok(&[
        ("types", "[\"debt\", \"trap\"]"),
        ("status", "[\"open\", \"active\"]"),
    ]);
    assert_eq!(rule.types, [NoteType::Debt, NoteType::Trap]);
    ok(&[("types", "[\"debt\", \"defect\"]"), ("effort", "[\"S\"]")]);
    ok(&[
        ("types", "[\"defect\", \"risk\"]"),
        ("severity", "[\"low\"]"),
    ]);
    ok(&[
        ("types", "[\"debt\", \"defect\"]"),
        (
            "action",
            "[rule.propose]\ntitle = \"T\"\ndifficulty = \"low\"\nmodel = \"sonnet\"\n",
        ),
    ]);
}

/// A refusal's rule and key, whatever the variant.
fn refusal(input: &str) -> (Option<String>, String) {
    match parse(input).expect_err(input) {
        RuleError::NotToml { .. } => panic!("not TOML: {input}"),
        RuleError::NotAList { .. } => panic!("not a list: {input}"),
        RuleError::UnknownKey { rule, key } => (rule.map(|r| r.to_string()), key),
        RuleError::Steward { key, .. } => (None, key),
        RuleError::Refused { rule, key, .. } => (Some(rule.to_string()), key),
    }
}

fn refused(input: &str, rule: &str, key: &str) {
    let (found_rule, found_key) = refusal(input);
    assert_eq!(found_rule.as_deref(), Some(rule), "{input}");
    assert_eq!(found_key, key, "{input}");
    let message = parse(input).unwrap_err().to_string();
    assert!(message.contains(rule) && message.contains(key), "{message}");
    assert!(!message.contains('\n'), "{message}");
}

macro_rules! refuses {
    ($test:ident, $input:expr, $rule:expr, $key:expr) => {
        #[test]
        fn $test() {
            refused(&$input, $rule, $key);
        }
    };
}

#[test]
fn text_that_is_not_toml_is_refused() {
    let err = parse("[[rule]\nname =").unwrap_err();
    assert!(matches!(err, RuleError::NotToml { .. }), "{err}");
    assert!(!err.to_string().is_empty());
}

#[test]
fn a_rule_table_that_is_not_an_array_of_tables_is_refused() {
    assert!(parse("rule = 3\n").is_err());
}

#[test]
fn a_rule_that_is_no_list_says_what_it_is() {
    let table = parse("[rule]\nname = \"a\"\n").unwrap_err();
    assert_eq!(
        table,
        RuleError::NotAList {
            found: "a [rule] table"
        }
    );
    let text = table.to_string();
    assert!(
        text.contains("[[rule]]") && text.contains("a [rule] table"),
        "{text}"
    );
    let single = parse("rule = 3\n").unwrap_err();
    assert_eq!(
        single,
        RuleError::NotAList {
            found: "a single value"
        }
    );
    assert!(single.to_string().contains("a single value"), "{single}");
    assert!(single.to_string().contains("[[rule]]"), "{single}");
    let not_toml = parse("[[rule]\nname =").unwrap_err();
    assert!(matches!(not_toml, RuleError::NotToml { .. }), "{not_toml}");
}

#[test]
fn an_unknown_key_at_the_top_is_refused() {
    let err = parse(&format!("colour = 1\n{}", text(&[]))).unwrap_err();
    assert_eq!(
        err,
        RuleError::UnknownKey {
            rule: None,
            key: "colour".to_owned()
        }
    );
    assert!(err.to_string().contains("colour"));
}

refuses!(
    an_unknown_key_in_a_rule,
    text(&[("colour", "1")]),
    "rule r",
    "colour"
);
refuses!(
    an_unknown_key_in_propose,
    text(&[(
        "action",
        "[rule.propose]\ntitle = \"T\"\ndifficulty = \"low\"\nmodel = \"sonnet\"\ncolour = 1\n"
    )]),
    "rule r",
    "propose.colour"
);
refuses!(
    an_unknown_key_in_alert,
    text(&[(
        "action",
        "[rule.alert]\ntitle = \"T\"\nlevel = \"warning\"\ncolour = 1\n"
    )]),
    "rule r",
    "alert.colour"
);
refuses!(
    an_unknown_key_in_inbox,
    text(&[("action", "[rule.inbox]\ntitle = \"T\"\ncolour = 1\n")]),
    "rule r",
    "inbox.colour"
);

refuses!(a_name_missing, text(&[("name", "-")]), "rule 1", "name");
refuses!(an_empty_name, text(&[("name", "\"\"")]), "rule 1", "name");
refuses!(
    a_name_of_41_characters,
    text(&[("name", &format!("\"{}\"", "a".repeat(41)))]),
    "rule 1",
    "name"
);
refuses!(
    a_name_with_an_uppercase_letter,
    text(&[("name", "\"Abc\"")]),
    "rule 1",
    "name"
);
refuses!(
    a_name_starting_with_a_dash,
    text(&[("name", "\"-a\"")]),
    "rule 1",
    "name"
);
refuses!(
    a_name_used_twice,
    format!("{}{}", text(&[]), text(&[])),
    "rule 2",
    "name"
);

#[test]
fn a_name_of_40_characters_is_accepted() {
    let long = "a".repeat(40);
    let rule = ok(&[("name", &format!("\"{long}\""))]);
    assert_eq!(rule.name.as_str(), long);
}

refuses!(types_missing, text(&[("types", "-")]), "rule r", "types");
refuses!(types_empty, text(&[("types", "[]")]), "rule r", "types");
refuses!(
    types_holding_mission,
    text(&[("types", "[\"mission\"]")]),
    "rule r",
    "types"
);

refuses!(status_missing, text(&[("status", "-")]), "rule r", "status");
refuses!(status_empty, text(&[("status", "[]")]), "rule r", "status");
refuses!(
    status_fixed_for_a_risk,
    text(&[("types", "[\"risk\"]"), ("status", "[\"fixed\"]")]),
    "rule r",
    "status"
);

refuses!(scope_empty, text(&[("scope", "[]")]), "rule r", "scope");
refuses!(
    scope_holding_repository,
    text(&[("scope", "[\"repository\"]")]),
    "rule r",
    "scope"
);

refuses!(
    severity_over_a_debt,
    text(&[("severity", "[\"critical\"]")]),
    "rule r",
    "severity"
);
refuses!(
    effort_over_a_defect_and_a_risk,
    text(&[("types", "[\"defect\", \"risk\"]"), ("effort", "[\"XS\"]")]),
    "rule r",
    "effort"
);
refuses!(
    effort_xxl,
    text(&[("effort", "[\"XXL\"]")]),
    "rule r",
    "effort"
);
refuses!(
    blocking_over_a_debt,
    text(&[("blocking", "true")]),
    "rule r",
    "blocking"
);
refuses!(
    blocking_that_is_not_a_boolean,
    text(&[
        ("types", "[\"question\"]"),
        ("status", "[\"open\"]"),
        ("blocking", "\"no\"")
    ]),
    "rule r",
    "blocking"
);

#[test]
fn an_empty_property_list_is_refused_for_each_property() {
    for (types, status, key) in [
        ("debt", "open", "priority"),
        ("defect", "open", "severity"),
        ("debt", "open", "effort"),
        ("defect", "open", "evidence"),
        ("defect", "open", "actor"),
        ("alert", "triage", "level"),
    ] {
        let input = text(&[
            ("types", &format!("[\"{types}\"]")),
            ("status", &format!("[\"{status}\"]")),
            (key, "[]"),
        ]);
        refused(&input, "rule r", key);
    }
}

#[test]
fn a_property_value_outside_its_list_is_refused_for_each_property() {
    for (types, status, key) in [
        ("debt", "open", "priority"),
        ("defect", "open", "severity"),
        ("defect", "open", "evidence"),
        ("defect", "open", "actor"),
        ("alert", "triage", "level"),
    ] {
        let input = text(&[
            ("types", &format!("[\"{types}\"]")),
            ("status", &format!("[\"{status}\"]")),
            (key, "[\"nonsense\"]"),
        ]);
        refused(&input, "rule r", key);
    }
}

refuses!(files_empty, text(&[("files", "[]")]), "rule r", "files");
refuses!(
    files_holding_an_empty_glob,
    text(&[("files", "[\"\"]")]),
    "rule r",
    "files"
);
refuses!(
    files_holding_a_blank_glob,
    text(&[("files", "[\"a\", \"  \"]")]),
    "rule r",
    "files"
);
refuses!(
    missions_since_zero,
    text(&[("missions_since", "0")]),
    "rule r",
    "missions_since"
);
refuses!(
    missions_since_negative,
    text(&[("missions_since", "-1")]),
    "rule r",
    "missions_since"
);
refuses!(
    group_by_directory,
    text(&[("group", "\"directory\"")]),
    "rule r",
    "group"
);
refuses!(
    at_least_missing,
    text(&[("at_least", "-")]),
    "rule r",
    "at_least"
);
refuses!(
    at_least_zero,
    text(&[("at_least", "0")]),
    "rule r",
    "at_least"
);
refuses!(
    at_least_negative,
    text(&[("at_least", "-1")]),
    "rule r",
    "at_least"
);

refuses!(no_action_table, text(&[("action", "")]), "rule r", "action");
refuses!(
    two_action_tables,
    text(&[(
        "action",
        "[rule.inbox]\ntitle = \"T\"\n[rule.alert]\ntitle = \"T\"\nlevel = \"warning\"\n"
    )]),
    "rule r",
    "action"
);

const PROPOSE_OK: &str =
    "[rule.propose]\ntitle = \"T\"\ndifficulty = \"low\"\nmodel = \"sonnet\"\n";

refuses!(
    propose_over_a_debt_and_a_question,
    text(&[
        ("types", "[\"debt\", \"question\"]"),
        ("status", "[\"open\"]"),
        ("action", PROPOSE_OK)
    ]),
    "rule r",
    "propose"
);
refuses!(
    propose_missing_a_key,
    text(&[(
        "action",
        "[rule.propose]\ntitle = \"T\"\ndifficulty = \"low\"\n"
    )]),
    "rule r",
    "propose.model"
);
// MIS-0124: missions have no lane (DEC-0085), so a rule that still gives one is told
// so, like any unknown key.
refuses!(
    a_lane_is_an_unknown_key_in_propose,
    text(&[("action", &format!("{PROPOSE_OK}lane = \"light\"\n"))]),
    "rule r",
    "propose.lane"
);
refuses!(
    a_difficulty_outside_its_list,
    text(&[("action", &PROPOSE_OK.replace("low", "trivial"))]),
    "rule r",
    "propose.difficulty"
);
refuses!(
    a_model_that_is_not_a_model_name,
    text(&[("action", &PROPOSE_OK.replace("sonnet", "-bad"))]),
    "rule r",
    "propose.model"
);
refuses!(
    a_level_outside_its_list,
    text(&[("action", "[rule.alert]\ntitle = \"T\"\nlevel = \"fatal\"\n")]),
    "rule r",
    "alert.level"
);
refuses!(
    an_alert_missing_its_level,
    text(&[("action", "[rule.alert]\ntitle = \"T\"\n")]),
    "rule r",
    "alert.level"
);

/// The three action tables with the title replaced.
fn actions_titled(title: &str) -> [(String, &'static str); 3] {
    [
        (
            format!("[rule.propose]\ntitle = {title}\ndifficulty = \"low\"\nmodel = \"sonnet\"\n"),
            "propose.title",
        ),
        (
            format!("[rule.alert]\ntitle = {title}\nlevel = \"warning\"\n"),
            "alert.title",
        ),
        (format!("[rule.inbox]\ntitle = {title}\n"), "inbox.title"),
    ]
}

#[test]
fn a_blank_title_is_refused_in_each_action() {
    for (action, key) in actions_titled("\"  \"") {
        refused(&text(&[("action", &action)]), "rule r", key);
    }
}

#[test]
fn a_title_of_121_characters_is_refused_in_each_action() {
    for (action, key) in actions_titled(&format!("\"{}\"", "a".repeat(121))) {
        refused(&text(&[("action", &action)]), "rule r", key);
    }
}

#[test]
fn a_title_of_120_characters_is_accepted() {
    for (action, _) in actions_titled(&format!("\"{}\"", "a".repeat(120))) {
        ok(&[("action", &action)]);
    }
}

#[test]
fn a_title_holding_a_line_break_is_refused_in_each_action() {
    for (action, key) in actions_titled("\"a\\nb\"") {
        refused(&text(&[("action", &action)]), "rule r", key);
    }
}

#[test]
fn a_refusal_names_the_rule_by_name_when_the_name_is_valid() {
    let input = format!(
        "{}{}",
        text(&[]),
        text(&[("name", "\"second\""), ("at_least", "0")])
    );
    let (rule, key) = refusal(&input);
    assert_eq!(rule.as_deref(), Some("rule second"));
    assert_eq!(key, "at_least");
}

#[test]
fn the_whole_file_is_checked_before_anything_is_returned() {
    let input = format!(
        "{}{}",
        text(&[]),
        text(&[("name", "\"b\""), ("at_least", "0")])
    );
    assert!(parse(&input).is_err());
}

#[test]
fn the_defaults_helper_alone_is_accepted() {
    // Guards the fixtures: every refusal above differs from this by one key.
    ok(&[]);
}

// ---------------------------------------------------------------------------------
// Milestone 2: the facts of each note type.

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn human() -> NoteAuthor {
    NoteAuthor {
        role: Role::Human(HumanForm::Terminal),
        session: None,
    }
}

fn code(path: &str) -> NoteLink {
    NoteLink::Code {
        path: path.to_owned(),
        commit: "abcdef1".to_owned(),
    }
}

fn entity_link(text: &str) -> NoteLink {
    NoteLink::Entity(text.parse().unwrap())
}

fn eid(text: &str) -> EntityId {
    text.parse().unwrap()
}

fn scope_of(mission: u32) -> NoteScope {
    NoteScope::Mission(MissionId::new(mission))
}

/// A ticket `n` of `ticket_type` written by the human, at the project scope.
fn ticket_with(
    properties: Properties,
    n: u32,
    title: &str,
    links: Vec<NoteLink>,
    priority: Priority,
    written_at: u64,
) -> Ticket {
    Ticket::write(
        TicketId::new(properties.ticket_type(), n),
        title,
        "Why.",
        NoteScope::Project,
        human(),
        None,
        links,
        priority,
        Source::Human,
        properties,
        at(written_at),
    )
    .unwrap()
}

#[test]
fn the_facts_of_a_debt_hold_its_own_properties_and_no_other() {
    let debt = ticket_with(
        Properties::Debt { effort: Effort::S },
        4,
        "Tidy the parser",
        vec![code("a.rs"), entity_link("MIS-0001"), code("b.rs")],
        Priority::High,
        500,
    );
    let facts = NoteFacts::of_ticket(&debt);
    assert_eq!(facts.id, eid("DBT-0004"));
    assert_eq!(facts.note_type, NoteType::Debt);
    assert_eq!(facts.title, "Tidy the parser");
    assert_eq!(facts.status, "backlog");
    assert_eq!(facts.scope, NoteScope::Project);
    assert_eq!(facts.priority, Some(Priority::High));
    assert_eq!(facts.effort, Some(Effort::S));
    assert_eq!(
        (
            facts.severity,
            facts.evidence,
            facts.actor,
            facts.level,
            facts.blocking
        ),
        (None, None, None, None, None)
    );
    assert_eq!(facts.code_paths, ["a.rs", "b.rs"]);
    assert_eq!(facts.written_at, at(500));
    assert_eq!((facts.rule, facts.open), (None, true));
}

#[test]
fn a_ticket_that_is_done_or_wont_do_is_not_open() {
    let mut debt = ticket_with(
        Properties::Debt { effort: Effort::S },
        5,
        "Old",
        vec![],
        Priority::Low,
        1,
    );
    for (status, open) in [
        (TicketStatus::Triage, true),
        (TicketStatus::Backlog, true),
        (TicketStatus::Shaping, true),
        (TicketStatus::Planned, true),
        (TicketStatus::InProgress, true),
        (TicketStatus::Done, false),
        (TicketStatus::WontDo, false),
    ] {
        debt.status = status;
        let facts = NoteFacts::of_ticket(&debt);
        assert_eq!(facts.status, status.as_str());
        assert_eq!(facts.open, open, "{status:?}");
    }
}

#[test]
fn the_facts_of_a_defect_hold_its_own_properties_and_no_other() {
    let defect = ticket_with(
        Properties::Bug {
            severity: Severity::Critical,
            effort: Effort::M,
            evidence: Evidence::ReadOnly,
            actor: Actor::Crafted,
        },
        2,
        "Crash",
        vec![code("src/x.rs")],
        Priority::Low,
        600,
    );
    let facts = NoteFacts::of_ticket(&defect);
    assert_eq!(facts.id, eid("DEF-0002"));
    assert_eq!(facts.note_type, NoteType::Defect);
    assert_eq!(facts.status, "backlog");
    assert_eq!(facts.severity, Some(Severity::Critical));
    assert_eq!(facts.effort, Some(Effort::M));
    assert_eq!(facts.evidence, Some(Evidence::ReadOnly));
    assert_eq!(facts.actor, Some(Actor::Crafted));
    assert_eq!((facts.level, facts.blocking), (None, None));
    assert_eq!(facts.code_paths, ["src/x.rs"]);
    assert_eq!(facts.written_at, at(600));
}

#[test]
fn the_facts_of_a_risk_hold_its_own_properties_and_no_other() {
    let risk = ticket_with(
        Properties::Risk {
            severity: Severity::High,
            actor: Actor::PlausibleMisuse,
        },
        3,
        "Leak",
        vec![],
        Priority::Low,
        700,
    );
    let facts = NoteFacts::of_ticket(&risk);
    assert_eq!(facts.id, eid("RSK-0003"));
    assert_eq!(facts.note_type, NoteType::Risk);
    assert_eq!(facts.severity, Some(Severity::High));
    assert_eq!(facts.actor, Some(Actor::PlausibleMisuse));
    assert_eq!(
        (facts.effort, facts.evidence, facts.level, facts.blocking),
        (None, None, None, None)
    );
    assert_eq!(facts.written_at, at(700));
}

fn alert_with(links: Vec<NoteLink>, rule: Option<&str>) -> Ticket {
    let mut alert = ticket_with(
        Properties::Incident {
            level: Level::Critical,
        },
        1,
        "Look",
        links,
        Priority::High,
        1_000,
    );
    alert.rule = rule.map(name);
    alert
}

#[test]
fn the_facts_of_an_alert_give_its_level_rule_links_and_whether_it_is_open() {
    let mut alert = alert_with(
        vec![
            entity_link("DBT-0002"),
            code("a.rs"),
            entity_link("DBT-0001"),
        ],
        Some("rule-a"),
    );
    for (status, open) in [
        (TicketStatus::Triage, true),
        (TicketStatus::Backlog, true),
        (TicketStatus::Done, false),
    ] {
        alert.status = status;
        let facts = NoteFacts::of_ticket(&alert);
        assert_eq!(facts.id, eid("ALR-0001"));
        assert_eq!(facts.note_type, NoteType::Alert);
        assert_eq!(facts.status, status.as_str());
        assert_eq!(facts.open, open, "{status:?}");
        assert_eq!(facts.level, Some(Level::Critical));
        assert_eq!(facts.rule, Some(name("rule-a")));
        assert_eq!(facts.links, [eid("DBT-0002"), eid("DBT-0001")]);
        assert_eq!(facts.code_paths, ["a.rs"]);
        assert_eq!(facts.written_at, at(1_000));
        assert_eq!(
            (facts.severity, facts.effort, facts.blocking),
            (None, None, None)
        );
    }
}

#[test]
fn the_facts_of_an_alert_with_no_rule_give_none() {
    let facts = NoteFacts::of_ticket(&alert_with(vec![entity_link("DBT-0001")], None));
    assert_eq!(facts.rule, None);
}

#[test]
fn a_rule_selects_the_open_tickets_of_its_type_by_the_word_open() {
    let debt = ticket_with(
        Properties::Debt { effort: Effort::S },
        1,
        "d",
        vec![],
        Priority::High,
        100,
    );
    let mut r = rule();
    r.status = vec!["open".to_owned()];
    let mut facts_of = NoteFacts::of_ticket(&debt);
    assert_eq!(counted(r.clone(), &facts(vec![facts_of.clone()])).len(), 1);
    let mut many = Vec::new();
    for n in 1..=5 {
        let mut one = facts_of.clone();
        one.id = EntityId::Ticket(TicketId::new(TicketType::Debt, n));
        many.push(one);
    }
    assert_eq!(counted(r.clone(), &facts(many.clone())).len(), 5);
    facts_of.open = false;
    facts_of.status = "done";
    many[0] = facts_of;
    assert_eq!(counted(r, &facts(many)).len(), 4);
}

#[test]
fn the_facts_of_a_plain_note_hold_no_property() {
    let note = Note::write(
        NoteId::new(6),
        "Remember",
        "",
        NoteScope::Project,
        human(),
        None,
        vec![code("n.rs")],
        at(800),
    )
    .unwrap();
    let facts = NoteFacts::of_note(&note);
    assert_eq!(facts.id, eid("NTE-0006"));
    assert_eq!(facts.note_type, NoteType::Note);
    assert_eq!(facts.status, "open");
    assert_eq!(
        (
            facts.priority,
            facts.severity,
            facts.effort,
            facts.evidence,
            facts.actor,
            facts.level,
            facts.blocking
        ),
        (None, None, None, None, None, None, None)
    );
    assert_eq!(facts.code_paths, ["n.rs"]);
    assert_eq!(facts.written_at, at(800));
}

#[test]
fn the_facts_of_a_trap_hold_no_property() {
    let trap = Trap::write(
        TrapId::new(9),
        "Careful",
        "",
        NoteScope::Project,
        human(),
        None,
        vec![],
        at(900),
    )
    .unwrap();
    let facts = NoteFacts::of_trap(&trap);
    assert_eq!(facts.id, eid("TRP-0009"));
    assert_eq!(facts.note_type, NoteType::Trap);
    assert_eq!(facts.status, "active");
    assert_eq!(facts.written_at, at(900));
    assert_eq!(
        (facts.severity, facts.level, facts.blocking),
        (None, None, None)
    );
}

fn question_with(blocking: bool, links: Vec<NoteLink>, rule: Option<&str>) -> Question {
    let mut question = Question::write(
        QuestionId::new(3),
        human(),
        None,
        NoteScope::Project,
        false,
        links,
        "Which one?\n\nDetails.",
        vec![],
        at(2_000),
    )
    .unwrap();
    question.blocking = blocking;
    question.rule = rule.map(name);
    question
}

#[test]
fn the_facts_of_a_question_give_blocking_rule_links_time_and_whether_it_is_open() {
    let mut question = question_with(
        false,
        vec![entity_link("DBT-0001"), code("q.rs")],
        Some("rule-q"),
    );
    let open = NoteFacts::of_question(&question);
    assert_eq!(open.id, eid("QST-0003"));
    assert_eq!(open.note_type, NoteType::Question);
    assert_eq!(open.title, "Which one?");
    assert_eq!(open.status, "open");
    assert!(open.open);
    assert_eq!(open.blocking, Some(false));
    assert_eq!(open.scope, NoteScope::Project);
    assert_eq!(open.rule, Some(name("rule-q")));
    assert_eq!(open.links, [eid("DBT-0001")]);
    assert_eq!(open.code_paths, ["q.rs"]);
    assert_eq!(open.written_at, at(2_000));
    assert_eq!(
        (open.priority, open.severity, open.effort, open.level),
        (None, None, None, None)
    );

    question.answer = Some(crate::question::Answer {
        text: "that".to_owned(),
        at: at(2_100),
        by: crate::question::Answerer::Human,
        reference: None,
    });
    let answered = NoteFacts::of_question(&question);
    assert_eq!(answered.status, "answered");
    assert!(!answered.open);

    let blocking = NoteFacts::of_question(&question_with(true, vec![], None));
    assert_eq!(blocking.blocking, Some(true));
}

fn snapshot(state: MissionState, rule: Option<&str>, links: &[&str]) -> MissionSnapshot {
    let mut mission = crate::entity::Mission::new(MissionId::new(12), "M");
    mission.rule = rule.map(name);
    mission.links = links.iter().map(|l| eid(l)).collect();
    let mut snapshot = MissionSnapshot::new(mission);
    snapshot.state = state;
    snapshot
}

#[test]
fn the_facts_of_a_mission_give_its_state_done_time_rule_and_links() {
    let facts = MissionFacts::new(
        &snapshot(
            MissionState::Done,
            Some("rule-a"),
            &["DBT-0001", "DBT-0002"],
        ),
        Some(at(77)),
    );
    assert_eq!(facts.id, MissionId::new(12));
    assert_eq!(facts.state, MissionState::Done);
    assert_eq!(facts.done_at, Some(at(77)));
    assert_eq!(facts.rule, Some(name("rule-a")));
    assert_eq!(facts.links, [eid("DBT-0001"), eid("DBT-0002")]);

    let running = MissionFacts::new(&snapshot(MissionState::Running, None, &[]), None);
    assert_eq!(running.state, MissionState::Running);
    assert_eq!(
        (running.done_at, running.rule, running.links),
        (None, None, vec![])
    );
}

// ---------------------------------------------------------------------------------
// Milestone 3: evaluation.

fn rule() -> Rule {
    Rule {
        name: name("r"),
        types: vec![NoteType::Debt],
        status: strings(&["open"]),
        scope: vec![],
        priority: vec![],
        severity: vec![],
        effort: vec![],
        evidence: vec![],
        actor: vec![],
        level: vec![],
        blocking: None,
        files: vec![],
        missions_since: None,
        group: None,
        at_least: NonZeroU32::MIN,
        action: Action::Inbox {
            title: "T".to_owned(),
        },
    }
}

/// An open debt `DBT-000n` written at 100 on `a.rs`.
fn note(n: u32) -> NoteFacts {
    NoteFacts {
        id: EntityId::Ticket(TicketId::new(TicketType::Debt, n)),
        note_type: NoteType::Debt,
        title: format!("debt {n}"),
        status: "open",
        scope: NoteScope::Project,
        priority: Some(Priority::High),
        severity: None,
        effort: Some(Effort::S),
        evidence: None,
        actor: None,
        level: None,
        blocking: None,
        code_paths: strings(&["a.rs"]),
        written_at: at(100),
        rule: None,
        links: vec![],
        open: false,
    }
}

fn facts(notes: Vec<NoteFacts>) -> Facts {
    Facts {
        notes,
        missions: vec![],
    }
}

fn run(rule: Rule, facts: &Facts) -> Vec<Proposal> {
    evaluate(
        &RuleSet {
            rules: vec![rule],
            steward: None,
        },
        facts,
    )
}

/// The notes counted by one proposal, or none.
fn counted(rule: Rule, facts: &Facts) -> Vec<EntityId> {
    let mut proposals = run(rule, facts);
    assert!(proposals.len() <= 1, "{proposals:?}");
    proposals.pop().map(|p| p.notes).unwrap_or_default()
}

fn debts(ns: &[u32]) -> Vec<EntityId> {
    ns.iter()
        .map(|n| EntityId::Ticket(TicketId::new(TicketType::Debt, *n)))
        .collect()
}

#[test]
fn a_note_passing_every_filter_is_counted() {
    let mut r = rule();
    r.scope = vec![ScopeKind::Project];
    r.priority = vec![Priority::High];
    r.effort = vec![Effort::S];
    r.files = strings(&["*.rs"]);
    assert_eq!(counted(r, &facts(vec![note(1)])), debts(&[1]));
}

/// An open alert or question `n`, written at 100 and carrying no rule.
fn written_by_a_person(note_type: NoteType, n: u32) -> NoteFacts {
    let mut note = note(n);
    note.note_type = note_type;
    note.id = match note_type {
        NoteType::Alert => EntityId::Ticket(TicketId::new(TicketType::Incident, n)),
        NoteType::Question => EntityId::Question(crate::id::QuestionId::new(n)),
        NoteType::Debt
        | NoteType::Defect
        | NoteType::Risk
        | NoteType::Note
        | NoteType::Trap
        | NoteType::Task
        | NoteType::Request => EntityId::Ticket(TicketId::new(TicketType::Debt, n)),
    };
    note.status = "open";
    note
}

#[test]
fn a_note_a_rule_wrote_is_never_selected_by_a_rule() {
    for note_type in [NoteType::Alert, NoteType::Question] {
        let mut r = rule();
        r.types = vec![note_type];
        let by_a_person = written_by_a_person(note_type, 1);
        let mut by_a_rule = written_by_a_person(note_type, 2);
        by_a_rule.rule = Some(name("r"));
        let mut by_another = written_by_a_person(note_type, 3);
        by_another.rule = Some(name("other"));
        let notes = facts(vec![by_a_person.clone(), by_a_rule, by_another]);
        assert_eq!(counted(r, &notes), vec![by_a_person.id], "{note_type}");
    }
}

#[test]
fn a_note_of_an_unlisted_type_is_not_counted() {
    let mut other = note(2);
    other.note_type = NoteType::Defect;
    assert_eq!(counted(rule(), &facts(vec![note(1), other])), debts(&[1]));
}

#[test]
fn a_note_of_an_unlisted_status_is_not_counted() {
    let mut other = note(2);
    other.status = "fixed";
    assert_eq!(counted(rule(), &facts(vec![note(1), other])), debts(&[1]));
}

#[test]
fn a_note_of_an_unlisted_scope_kind_is_not_counted() {
    let mut r = rule();
    r.scope = vec![ScopeKind::Project, ScopeKind::Initiative];
    let mut mission = note(2);
    mission.scope = scope_of(1);
    let mut initiative = note(3);
    initiative.scope = NoteScope::Initiative(crate::id::InitiativeId::new(1));
    assert_eq!(
        counted(r, &facts(vec![note(1), mission, initiative])),
        debts(&[1, 3])
    );
}

#[test]
fn a_priority_not_listed_is_not_counted() {
    let mut r = rule();
    r.priority = vec![Priority::High];
    let mut other = note(2);
    other.priority = Some(Priority::Low);
    assert_eq!(counted(r, &facts(vec![note(1), other])), debts(&[1]));
}

#[test]
fn a_severity_not_listed_is_not_counted() {
    let mut r = rule();
    r.types = vec![NoteType::Defect];
    r.severity = vec![Severity::Critical];
    let (mut a, mut b) = (note(1), note(2));
    (a.note_type, b.note_type) = (NoteType::Defect, NoteType::Defect);
    a.severity = Some(Severity::Critical);
    b.severity = Some(Severity::Low);
    assert_eq!(counted(r, &facts(vec![a, b])), debts(&[1]));
}

#[test]
fn an_effort_not_listed_is_not_counted() {
    let mut r = rule();
    r.effort = vec![Effort::Xs, Effort::S];
    let mut other = note(2);
    other.effort = Some(Effort::L);
    assert_eq!(counted(r, &facts(vec![note(1), other])), debts(&[1]));
}

#[test]
fn an_evidence_not_listed_is_not_counted() {
    let mut r = rule();
    r.evidence = vec![Evidence::Reproduced];
    let (mut a, mut b) = (note(1), note(2));
    a.evidence = Some(Evidence::Reproduced);
    b.evidence = Some(Evidence::ReadOnly);
    assert_eq!(counted(r, &facts(vec![a, b])), debts(&[1]));
}

#[test]
fn an_actor_not_listed_is_not_counted() {
    let mut r = rule();
    r.actor = vec![Actor::Crafted];
    let (mut a, mut b) = (note(1), note(2));
    a.actor = Some(Actor::Crafted);
    b.actor = Some(Actor::NormalUse);
    assert_eq!(counted(r, &facts(vec![a, b])), debts(&[1]));
}

#[test]
fn a_level_not_listed_is_not_counted() {
    let mut r = rule();
    r.level = vec![Level::Critical];
    let (mut a, mut b) = (note(1), note(2));
    a.level = Some(Level::Critical);
    b.level = Some(Level::Warning);
    assert_eq!(counted(r, &facts(vec![a, b])), debts(&[1]));
}

#[test]
fn an_empty_property_never_matches() {
    for fill in [
        (|r: &mut Rule| r.priority = vec![Priority::High]) as fn(&mut Rule),
        |r| r.effort = vec![Effort::S],
        |r| r.severity = vec![Severity::High],
        |r| r.evidence = vec![Evidence::Reproduced],
        |r| r.actor = vec![Actor::Crafted],
        |r| r.level = vec![Level::Warning],
    ] {
        let mut r = rule();
        fill(&mut r);
        let mut present = note(1);
        present.priority = Some(Priority::High);
        present.effort = Some(Effort::S);
        present.severity = Some(Severity::High);
        present.evidence = Some(Evidence::Reproduced);
        present.actor = Some(Actor::Crafted);
        present.level = Some(Level::Warning);
        let mut empty = note(2);
        (empty.priority, empty.effort) = (None, None);
        assert_eq!(counted(r, &facts(vec![present, empty])), debts(&[1]));
    }
}

#[test]
fn a_question_of_the_other_blocking_is_not_counted() {
    let mut r = rule();
    r.types = vec![NoteType::Question];
    r.blocking = Some(false);
    let (mut a, mut b, mut c) = (note(1), note(2), note(3));
    for n in [&mut a, &mut b, &mut c] {
        n.note_type = NoteType::Question;
    }
    a.blocking = Some(false);
    b.blocking = Some(true);
    c.blocking = None;
    assert_eq!(counted(r, &facts(vec![a, b, c])), debts(&[1]));
}

#[test]
fn a_note_whose_code_links_match_no_glob_is_not_counted() {
    let mut r = rule();
    r.files = strings(&["src/**", "docs/*.md"]);
    let (mut a, mut b, mut c, mut d) = (note(1), note(2), note(3), note(4));
    a.code_paths = strings(&["lib.rs", "src/x/y.rs"]);
    b.code_paths = strings(&["docs/a.md"]);
    c.code_paths = strings(&["other/a.rs"]);
    d.code_paths = vec![];
    assert_eq!(counted(r, &facts(vec![a, b, c, d])), debts(&[1, 2]));
}

#[test]
fn a_note_with_no_code_link_is_counted_without_a_files_filter() {
    let mut a = note(1);
    a.code_paths = vec![];
    assert_eq!(counted(rule(), &facts(vec![a])), debts(&[1]));
}

fn done_at(n: u32, seconds: u64) -> MissionFacts {
    MissionFacts {
        id: MissionId::new(n),
        state: MissionState::Done,
        done_at: Some(at(seconds)),
        rule: None,
        links: vec![],
    }
}

fn mission_in(n: u32, state: MissionState) -> MissionFacts {
    MissionFacts {
        id: MissionId::new(n),
        state,
        done_at: None,
        rule: None,
        links: vec![],
    }
}

fn aged(missions: Vec<MissionFacts>) -> Vec<EntityId> {
    let mut r = rule();
    r.missions_since = NonZeroU32::new(2);
    counted(
        r,
        &Facts {
            notes: vec![note(1)],
            missions,
        },
    )
}

#[test]
fn a_note_is_counted_when_two_missions_are_done_after_it_was_written() {
    assert_eq!(
        aged(vec![done_at(1, 101), done_at(2, 500), done_at(3, 50)]),
        debts(&[1])
    );
}

#[test]
fn a_note_is_not_counted_when_one_mission_is_done_after_it_and_one_at_the_same_second() {
    assert_eq!(aged(vec![done_at(1, 101), done_at(2, 100)]), []);
}

#[test]
fn a_note_is_not_counted_when_the_missions_after_it_are_running_or_abandoned() {
    assert_eq!(
        aged(vec![
            done_at(1, 101),
            mission_in(2, MissionState::Running),
            mission_in(3, MissionState::Abandoned),
        ]),
        []
    );
}

#[test]
fn with_three_notes_and_at_least_three_one_proposal_lists_them_in_id_order() {
    let mut r = rule();
    r.at_least = NonZeroU32::new(3).unwrap();
    let proposals = run(r.clone(), &facts(vec![note(3), note(1), note(2)]));
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].notes, debts(&[1, 2, 3]));
    assert!(run(r, &facts(vec![note(3), note(1)])).is_empty());
}

// Acting once per set of notes.

fn linked_to(mission: MissionFacts, notes: &[u32], rule: Option<&str>) -> MissionFacts {
    MissionFacts {
        links: debts(notes),
        rule: rule.map(name),
        ..mission
    }
}

fn with_missions(missions: Vec<MissionFacts>) -> Facts {
    Facts {
        notes: vec![note(1), note(2)],
        missions,
    }
}

macro_rules! taken_by_mission {
    ($test:ident, $state:expr) => {
        #[test]
        fn $test() {
            let missions = vec![linked_to(mission_in(5, $state), &[1], Some("r"))];
            assert_eq!(counted(rule(), &with_missions(missions)), debts(&[2]));
        }
    };
}

taken_by_mission!(
    a_note_linked_to_a_draft_mission_of_the_rule_is_not_counted,
    MissionState::Draft
);
taken_by_mission!(
    a_note_linked_to_a_ready_mission_of_the_rule_is_not_counted,
    MissionState::Ready
);
taken_by_mission!(
    a_note_linked_to_a_running_mission_of_the_rule_is_not_counted,
    MissionState::Running
);
taken_by_mission!(
    a_note_linked_to_a_mission_in_review_of_the_rule_is_not_counted,
    MissionState::Review
);
taken_by_mission!(
    a_note_linked_to_a_mission_in_problem_of_the_rule_is_not_counted,
    MissionState::Problem
);
taken_by_mission!(
    a_note_linked_to_a_held_mission_of_the_rule_is_not_counted,
    MissionState::Held
);

macro_rules! freed_by_mission {
    ($test:ident, $state:expr) => {
        #[test]
        fn $test() {
            let missions = vec![linked_to(mission_in(5, $state), &[1], Some("r"))];
            assert_eq!(counted(rule(), &with_missions(missions)), debts(&[1, 2]));
        }
    };
}

freed_by_mission!(
    a_note_linked_to_a_done_mission_of_the_rule_is_counted,
    MissionState::Done
);
freed_by_mission!(
    a_note_linked_to_an_abandoned_mission_of_the_rule_is_counted,
    MissionState::Abandoned
);

#[test]
fn a_note_linked_to_an_open_mission_of_another_rule_or_of_no_rule_is_counted() {
    let missions = vec![
        linked_to(mission_in(5, MissionState::Running), &[1], Some("other")),
        linked_to(mission_in(6, MissionState::Running), &[2], None),
    ];
    assert_eq!(counted(rule(), &with_missions(missions)), debts(&[1, 2]));
}

/// An alert or a question of the facts, linked to debt 1.
fn proposal_note(
    note_type: NoteType,
    n: u32,
    status: &'static str,
    open: bool,
    rule: Option<&str>,
) -> NoteFacts {
    let id = match note_type {
        NoteType::Alert => EntityId::Ticket(TicketId::new(TicketType::Incident, n)),
        _ => EntityId::Question(QuestionId::new(n)),
    };
    NoteFacts {
        id,
        note_type,
        status,
        open,
        rule: rule.map(name),
        links: debts(&[1]),
        ..note(n)
    }
}

fn with_proposal(proposal: NoteFacts) -> Facts {
    facts(vec![note(1), note(2), proposal])
}

macro_rules! taken_by_proposal {
    ($test:ident, $type:expr, $status:expr) => {
        #[test]
        fn $test() {
            let facts = with_proposal(proposal_note($type, 9, $status, true, Some("r")));
            assert_eq!(counted(rule(), &facts), debts(&[2]));
        }
    };
}

taken_by_proposal!(
    a_note_linked_to_a_raised_alert_of_the_rule_is_not_counted,
    NoteType::Alert,
    "raised"
);
taken_by_proposal!(
    a_note_linked_to_an_acknowledged_alert_of_the_rule_is_not_counted,
    NoteType::Alert,
    "acknowledged"
);
taken_by_proposal!(
    a_note_linked_to_an_open_question_of_the_rule_is_not_counted,
    NoteType::Question,
    "open"
);

#[test]
fn a_note_linked_to_a_closed_alert_or_an_answered_question_of_the_rule_is_counted() {
    for (kind, status) in [
        (NoteType::Alert, "closed"),
        (NoteType::Question, "answered"),
    ] {
        let facts = with_proposal(proposal_note(kind, 9, status, false, Some("r")));
        assert_eq!(counted(rule(), &facts), debts(&[1, 2]), "{status}");
    }
}

#[test]
fn a_note_linked_to_an_open_alert_or_question_of_another_rule_or_of_no_rule_is_counted() {
    for kind in [NoteType::Alert, NoteType::Question] {
        for rule_name in [Some("other"), None] {
            let status = if kind == NoteType::Alert {
                "raised"
            } else {
                "open"
            };
            let facts = with_proposal(proposal_note(kind, 9, status, true, rule_name));
            assert_eq!(
                counted(rule(), &facts),
                debts(&[1, 2]),
                "{kind} {rule_name:?}"
            );
        }
    }
}

// Grouping on a file.

fn grouped(at_least: u32) -> Rule {
    let mut r = rule();
    r.group = Some(Grouping::File);
    r.at_least = NonZeroU32::new(at_least).unwrap();
    r
}

fn on(n: u32, paths: &[&str]) -> NoteFacts {
    NoteFacts {
        code_paths: strings(paths),
        ..note(n)
    }
}

fn per_file(proposals: &[Proposal]) -> Vec<(Option<&str>, Vec<EntityId>)> {
    proposals
        .iter()
        .map(|p| (p.file.as_deref(), p.notes.clone()))
        .collect()
}

#[test]
fn grouping_gives_one_proposal_per_file_with_enough_notes_in_path_order() {
    let notes = vec![
        on(1, &["b.rs"]),
        on(2, &["a.rs"]),
        on(3, &["b.rs"]),
        on(4, &["a.rs"]),
        on(5, &["c.rs"]),
    ];
    let proposals = run(grouped(2), &facts(notes));
    assert_eq!(
        per_file(&proposals),
        [
            (Some("a.rs"), debts(&[2, 4])),
            (Some("b.rs"), debts(&[1, 3]))
        ]
    );
}

#[test]
fn a_note_with_code_links_to_two_files_is_in_the_group_of_the_first_path_only() {
    // Path order, not link order: a.rs is taken first and keeps the note.
    let notes = vec![on(1, &["b.rs", "a.rs"]), on(2, &["a.rs"]), on(3, &["b.rs"])];
    let proposals = run(grouped(2), &facts(notes));
    assert_eq!(per_file(&proposals), [(Some("a.rs"), debts(&[1, 2]))]);
}

#[test]
fn a_group_of_one_note_gives_nothing() {
    let notes = vec![on(1, &["a.rs"]), on(2, &["a.rs"]), on(3, &["c.rs"])];
    let proposals = run(grouped(2), &facts(notes));
    assert_eq!(per_file(&proposals), [(Some("a.rs"), debts(&[1, 2]))]);
}

#[test]
fn a_note_with_no_code_link_is_in_no_group() {
    let notes = vec![on(1, &[]), on(2, &[]), on(3, &[])];
    assert!(run(grouped(1), &facts(notes)).is_empty());
}

#[test]
fn a_group_below_the_threshold_consumes_nothing() {
    // 1 is on a.rs and b.rs; a.rs holds only it, so it stays for b.rs.
    let notes = vec![on(1, &["a.rs", "b.rs"]), on(2, &["b.rs"])];
    let proposals = run(grouped(2), &facts(notes));
    assert_eq!(per_file(&proposals), [(Some("b.rs"), debts(&[1, 2]))]);
}

#[test]
fn grouped_notes_taken_by_an_open_proposal_are_left_out_before_grouping() {
    let missions = vec![linked_to(
        mission_in(5, MissionState::Ready),
        &[1],
        Some("r"),
    )];
    let facts = Facts {
        notes: vec![on(1, &["a.rs"]), on(2, &["a.rs"])],
        missions,
    };
    assert!(run(grouped(2), &facts).is_empty());
}

#[test]
fn rules_are_evaluated_in_file_order() {
    let mut first = rule();
    first.name = name("zzz");
    let mut second = rule();
    second.name = name("aaa");
    let proposals = evaluate(
        &RuleSet {
            rules: vec![first, second],
            steward: None,
        },
        &facts(vec![note(1)]),
    );
    let names: Vec<&str> = proposals.iter().map(|p| p.rule.as_str()).collect();
    assert_eq!(names, ["zzz", "aaa"]);
}

#[test]
fn a_proposal_carries_the_title_the_action_and_the_code_paths_of_its_notes() {
    let mut r = rule();
    r.action = Action::Alert {
        title: "Look here".to_owned(),
        level: Level::Warning,
    };
    let proposals = run(
        r.clone(),
        &facts(vec![on(1, &["b.rs", "a.rs"]), on(2, &["a.rs"])]),
    );
    let p = &proposals[0];
    assert_eq!(p.rule, name("r"));
    assert_eq!(p.title, "Look here");
    assert_eq!(p.action, r.action);
    assert_eq!(p.touches, ["a.rs", "b.rs"]);
    assert_eq!(p.file, None);
}

// The body.

#[test]
fn a_proposal_body_starts_with_the_rule_and_lists_the_notes_of_a_mission() {
    let mut r = rule();
    r.action = propose();
    let proposals = run(r, &facts(vec![note(2), note(1)]));
    assert_eq!(
        proposals[0].body,
        "Proposed by rule r of .minifactory/rules.toml.\n- DBT-0001 debt 1\n- DBT-0002 debt 2"
    );
}

#[test]
fn a_grouped_proposal_body_names_the_file() {
    let mut r = grouped(1);
    r.action = propose();
    let proposals = run(r, &facts(vec![on(1, &["src/a.rs"])]));
    assert_eq!(
        proposals[0].body,
        "Proposed by rule r of .minifactory/rules.toml.\nFile: src/a.rs\n- DBT-0001 debt 1"
    );
}

#[test]
fn the_body_of_an_alert_or_an_inbox_proposal_does_not_list_the_notes() {
    for action in [
        Action::Alert {
            title: "T".to_owned(),
            level: Level::Warning,
        },
        Action::Inbox {
            title: "T".to_owned(),
        },
    ] {
        let mut r = grouped(1);
        r.action = action;
        let proposals = run(r, &facts(vec![on(1, &["a.rs"])]));
        assert_eq!(
            proposals[0].body,
            "Proposed by rule r of .minifactory/rules.toml.\nFile: a.rs"
        );
    }
    let mut r = rule();
    let proposals = run(r.clone(), &facts(vec![note(1)]));
    assert_eq!(
        proposals[0].body,
        "Proposed by rule r of .minifactory/rules.toml."
    );
    r.action = Action::Inbox {
        title: "T".to_owned(),
    };
}

// Building a mission and its milestone.

fn propose() -> Action {
    Action::Propose {
        title: "Harden a file".to_owned(),
        difficulty: Difficulty::Low,
        model: "sonnet".parse().unwrap(),
    }
}

fn proposal_of(action: Action) -> Proposal {
    let mut r = rule();
    r.action = action;
    run(
        r,
        &facts(vec![on(2, &["z.rs", "a.rs"]), on(1, &["a.rs", "m.rs"])]),
    )
    .remove(0)
}

#[test]
fn a_proposal_builds_a_mission_with_the_rules_fields_and_the_notes_as_links() {
    let proposal = proposal_of(propose());
    let milestones = vec![MilestoneId::new(40)];
    let mission = proposal
        .mission(MissionId::new(30), milestones.clone())
        .unwrap();
    assert_eq!(mission.id, MissionId::new(30));
    assert_eq!(mission.title, "Harden a file");
    assert_eq!(mission.body, proposal.body);
    assert_eq!(mission.difficulty, Some(Difficulty::Low));
    assert_eq!(mission.model, Some("sonnet".parse().unwrap()));
    assert_eq!(mission.touches, ["a.rs", "m.rs", "z.rs"]);
    assert_eq!(mission.rule, Some(name("r")));
    assert_eq!(mission.links, debts(&[1, 2]));
    assert_eq!(mission.milestones, milestones);
    assert_eq!((mission.drive, mission.initiative), (None, None));
    assert!(mission.decided.is_empty() && mission.drives.is_empty());
}

#[test]
fn a_proposal_builds_its_one_milestone_at_position_one() {
    let proposal = proposal_of(propose());
    let milestone = proposal
        .milestone(MilestoneId::new(40), MissionId::new(30))
        .unwrap();
    assert_eq!(milestone.id, MilestoneId::new(40));
    assert_eq!(milestone.mission, MissionId::new(30));
    assert_eq!(milestone.position.get(), 1);
    assert_eq!(milestone.title, "Fix the linked notes, tests first");
    assert_eq!(milestone.body, proposal.body);
}

#[test]
fn a_proposal_of_another_action_builds_no_mission_nor_milestone() {
    for action in [
        Action::Alert {
            title: "T".to_owned(),
            level: Level::Warning,
        },
        Action::Inbox {
            title: "T".to_owned(),
        },
    ] {
        let proposal = proposal_of(action);
        assert!(matches!(
            proposal.mission(MissionId::new(1), vec![]),
            Err(ProposalError::WrongAction {
                expected: "propose",
                ..
            })
        ));
        assert!(matches!(
            proposal.milestone(MilestoneId::new(1), MissionId::new(1)),
            Err(ProposalError::WrongAction {
                expected: "propose",
                ..
            })
        ));
    }
}

// ---------------------------------------------------------------------------------
// MIS-0092: the `[steward]` table and when a steward is due.

fn every(text: &str) -> u32 {
    parse(text)
        .expect(text)
        .steward()
        .expect("a steward table")
        .every
        .get()
}

#[test]
fn a_steward_table_is_read_beside_the_rules_in_any_position() {
    let rule = "[[rule]]\nname = \"r\"\ntypes = [\"debt\"]\nstatus = [\"open\"]\nat_least = 1\n[rule.inbox]\ntitle = \"T\"\n";
    let table = "[steward]\nevery = 3\n";
    for text in [
        format!("{table}\n{rule}"),
        format!("{rule}\n{table}"),
        format!(
            "{rule}\n[steward]\nevery = 3\n\n{rule_two}",
            rule_two = rule.replace("\"r\"", "\"s\"")
        ),
    ] {
        let set = parse(&text).expect(&text);
        assert_eq!(every(&text), 3, "{text}");
        assert!(!set.rules().is_empty(), "{text}");
    }
}

#[test]
fn a_file_with_only_a_steward_table_has_no_rules_and_a_steward() {
    let set = parse("[steward]\nevery = 1\n").unwrap();
    assert!(set.rules().is_empty());
    assert_eq!(every("[steward]\nevery = 1\n"), 1);
    assert_eq!(every("[steward]\nevery = 4294967295\n"), u32::MAX);
}

#[test]
fn a_file_without_a_steward_table_has_no_steward() {
    assert_eq!(parse("").unwrap().steward(), None);
    assert_eq!(parse(EXAMPLE).unwrap().steward(), None);
    assert_eq!(parse(EXAMPLE).unwrap().rules().len(), 3);
}

fn steward_refusal(input: &str) -> (String, String) {
    match parse(input).expect_err(input) {
        RuleError::Steward { key, cause } => (key, cause),
        other => panic!("{input}: {other:?}"),
    }
}

#[test]
fn a_steward_that_is_not_a_table_is_refused() {
    for input in ["steward = 3\n", "[[steward]]\nevery = 2\n"] {
        let (key, cause) = steward_refusal(input);
        assert_eq!(
            (key.as_str(), cause.as_str()),
            ("steward", "is not a table")
        );
    }
    assert_eq!(
        parse("steward = 3\n").unwrap_err().to_string(),
        "steward is not a table"
    );
}

#[test]
fn a_steward_table_without_every_is_refused() {
    let (key, cause) = steward_refusal("[steward]\n");
    assert_eq!(
        (key.as_str(), cause.as_str()),
        ("steward.every", "is missing")
    );
}

#[test]
fn an_every_that_is_not_an_integer_from_one_is_refused() {
    for value in ["0", "-1", "1.5", "\"3\"", "4294967296"] {
        let input = format!("[steward]\nevery = {value}\n");
        let (key, cause) = steward_refusal(&input);
        assert_eq!(key, "steward.every", "{input}");
        assert!(
            cause == "is not an integer" || cause.ends_with("not an integer from 1"),
            "{input}: {cause}"
        );
        assert!(!parse(&input).unwrap_err().to_string().contains('\n'));
    }
    assert_eq!(
        steward_refusal("[steward]\nevery = 0\n").1,
        "is 0, not an integer from 1"
    );
}

#[test]
fn another_key_of_the_steward_table_is_an_unknown_key() {
    let error = parse("[steward]\nevery = 2\ncolour = 1\n").unwrap_err();
    assert_eq!(
        error,
        RuleError::UnknownKey {
            rule: None,
            key: "steward.colour".to_owned()
        }
    );
}

fn steward_session(number: u32, started: u64, end: Option<SessionEnd>) -> Session {
    let mut session =
        Session::for_steward(SessionId::new(number), "host", at(started), 60).unwrap();
    session.end = end;
    session
}

fn ended(seconds: u64) -> Option<SessionEnd> {
    Some(SessionEnd::Ended {
        at: at(seconds),
        how: Ending::Exited { code: 0 },
    })
}

fn due(every: u32, missions: &[MissionFacts], sessions: &[Session], now: u64) -> StewardDue {
    let steward = Steward {
        every: NonZeroU32::new(every).unwrap(),
    };
    steward_due(&steward, missions, sessions, at(now))
}

#[test]
fn without_a_steward_session_every_done_mission_counts() {
    let missions = [
        done_at(1, 10),
        done_at(2, 20),
        mission_in(3, MissionState::Running),
    ];
    let result = due(2, &missions, &[], 100);
    assert_eq!(
        result,
        StewardDue {
            done: 2,
            running: None,
            launch: true
        }
    );
}

#[test]
fn a_mission_done_in_the_second_of_the_end_is_not_counted_and_the_next_second_is() {
    let sessions = [steward_session(1, 50, ended(100))];
    let missions = [done_at(1, 99), done_at(2, 100), done_at(3, 101)];
    assert_eq!(due(1, &missions, &sessions, 200).done, 1);
}

#[test]
fn a_lost_session_is_a_base_at_its_lost_time() {
    let sessions = [steward_session(
        1,
        50,
        Some(SessionEnd::Lost { at: at(100) }),
    )];
    let missions = [done_at(1, 90), done_at(2, 110)];
    assert_eq!(due(1, &missions, &sessions, 200).done, 1);
}

#[test]
fn the_base_is_the_latest_end_among_steward_sessions() {
    let sessions = [
        steward_session(2, 150, ended(200)),
        steward_session(1, 50, ended(100)),
    ];
    let missions = [done_at(1, 150), done_at(2, 250)];
    assert_eq!(due(1, &missions, &sessions, 300).done, 1);
}

#[test]
fn a_coder_session_that_ends_later_does_not_move_the_base() {
    let mut coder = Session::start(
        SessionId::new(2),
        MissionId::new(1),
        Role::Coder,
        "host",
        at(100),
        60,
    )
    .unwrap();
    coder.end = ended(500);
    let sessions = [steward_session(1, 50, ended(100)), coder];
    let missions = [done_at(1, 200), done_at(2, 300)];
    assert_eq!(due(2, &missions, &sessions, 600).done, 2);
}

#[test]
fn a_running_steward_blocks_the_launch_whatever_the_count() {
    let sessions = [
        steward_session(3, 190, None),
        steward_session(2, 190, None),
        steward_session(1, 50, ended(100)),
    ];
    let missions = [done_at(1, 150), done_at(2, 160), done_at(3, 170)];
    let result = due(2, &missions, &sessions, 200);
    assert_eq!(result.done, 3);
    assert_eq!(result.running, Some(SessionId::new(2)));
    assert!(!result.launch);
}

#[test]
fn a_stale_steward_neither_blocks_nor_is_a_base() {
    // Started at 10, interval 60: silent for more than three intervals at 300.
    let sessions = [steward_session(1, 10, None)];
    let missions = [done_at(1, 20), done_at(2, 30)];
    let result = due(2, &missions, &sessions, 300);
    assert_eq!(
        result,
        StewardDue {
            done: 2,
            running: None,
            launch: true
        }
    );
}

#[test]
fn the_launch_is_false_one_below_every_and_true_at_every() {
    let missions = [done_at(1, 10), done_at(2, 20), done_at(3, 30)];
    assert!(!due(4, &missions, &[], 100).launch);
    assert!(due(3, &missions, &[], 100).launch);
    assert!(due(2, &missions, &[], 100).launch);
    assert_eq!(due(4, &missions, &[], 100).done, 3);
}

#[test]
fn an_incident_a_rule_raises_waits_in_triage_whoever_ran_the_rule() {
    use crate::ticket::TicketStatus;
    let proposal = proposal_of(Action::Alert {
        title: "T".to_owned(),
        level: Level::Critical,
    });
    // The human ran the rule, and a ticket the human writes goes to the backlog: this one
    // is a rule's proposal, which the human still has to accept (DEC-0050).
    let ticket = Ticket::raise_by_rule(
        TicketId::new(TicketType::Incident, 1),
        &proposal,
        human(),
        Timestamp::from_unix_seconds(5),
    )
    .unwrap();
    assert_eq!(ticket.status, TicketStatus::Triage);
    assert_eq!(ticket.rule, Some(name("r")));
}
