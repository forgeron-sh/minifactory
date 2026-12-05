//! The Forgeron look of the human form (DEC-0041): monochrome, with colour only for a
//! state, always beside its glyph and its word. The terminal's 16 ANSI colours, so the
//! user's theme applies.

use minifactory_model::{
    DecisionStatus, FixState, MilestoneState, MissionState, QuestionState, SessionState, Timestamp,
};

use crate::form::reader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Success,
    Warning,
    Danger,
    /// Secondary text.
    Dim,
}

impl Tone {
    const fn code(self) -> &'static str {
        match self {
            Tone::Success => "32",
            Tone::Warning => "33",
            Tone::Danger => "31",
            Tone::Dim => "2",
        }
    }
}

/// The style of a tone in the full-screen views: none without colour, which leaves the
/// glyph and the word to carry the state. Selection and bold are not colour and are set
/// by the caller.
pub fn style(colour: bool, tone: Tone) -> ratatui::style::Style {
    use ratatui::style::{Color, Modifier, Style};
    if !colour {
        return Style::new();
    }
    match tone {
        Tone::Success => Style::new().fg(Color::Green),
        Tone::Warning => Style::new().fg(Color::Yellow),
        Tone::Danger => Style::new().fg(Color::Red),
        Tone::Dim => Style::new().add_modifier(Modifier::DIM),
    }
}

/// The style of secondary text.
pub fn dim(colour: bool) -> ratatui::style::Style {
    style(colour, Tone::Dim)
}

/// Key hints on a line: each key in normal text and its word secondary, two spaces apart.
pub fn hints(colour: bool, hints: &[(String, String)]) -> Vec<ratatui::text::Span<'static>> {
    use ratatui::text::Span;
    let mut spans = Vec::new();
    for (index, (key, what)) in hints.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::raw(key.clone()));
        spans.push(Span::styled(format!(" {what}"), dim(colour)));
    }
    spans
}

/// `text` in `tone` when `colour` is on, else as it is.
pub fn paint_with(colour: bool, tone: Tone, text: &str) -> String {
    if colour {
        format!("\u{1b}[{}m{text}\u{1b}[0m", tone.code())
    } else {
        text.to_owned()
    }
}

/// `text` in `tone`, if this process's reader takes colour.
pub fn paint(tone: Tone, text: &str) -> String {
    paint_with(reader().colour, tone, text)
}

/// A glyph and the tone it is painted in, if any.
pub type Mark = (&'static str, Option<Tone>);

const IDLE: Mark = ("○", None);

const fn of_mission(state: MissionState) -> Mark {
    match state {
        MissionState::Running => ("●", Some(Tone::Warning)),
        MissionState::Checks => ("◔", Some(Tone::Warning)),
        MissionState::Review => ("◎", Some(Tone::Warning)),
        MissionState::Human => ("◍", Some(Tone::Warning)),
        MissionState::Done => ("✓", Some(Tone::Success)),
        MissionState::Problem => ("✗", Some(Tone::Danger)),
        MissionState::Draft => ("◌", None),
        MissionState::Held => ("‖", None),
        MissionState::Abandoned => ("⊘", None),
        MissionState::Ready => IDLE,
    }
}

const fn of_session(state: SessionState) -> Mark {
    match state {
        SessionState::Running | SessionState::Stale => ("●", Some(Tone::Warning)),
        SessionState::Ended => ("✓", Some(Tone::Success)),
        SessionState::Lost => ("✗", Some(Tone::Danger)),
    }
}

const fn of_question(state: QuestionState) -> Mark {
    match state {
        QuestionState::Open => ("◆", None),
        QuestionState::Answered => ("✓", Some(Tone::Success)),
        QuestionState::Assumed => ("≈", None),
    }
}

const fn of_decision(status: DecisionStatus) -> Mark {
    match status {
        DecisionStatus::Proposed | DecisionStatus::Draft => ("◆", None),
        DecisionStatus::Accepted => ("✓", Some(Tone::Success)),
        DecisionStatus::Rejected | DecisionStatus::Superseded => ("⊘", None),
    }
}

/// A milestone under way keeps the idle mark, as `board` has always shown it.
const fn of_milestone(state: &MilestoneState) -> Mark {
    match state {
        MilestoneState::Done { .. } => ("✓", Some(Tone::Success)),
        MilestoneState::Planned
        | MilestoneState::Started
        | MilestoneState::TestsWritten
        | MilestoneState::ImplementationDone => IDLE,
    }
}

const fn of_fix(state: &FixState) -> Mark {
    match state {
        FixState::Done { .. } => ("✓", Some(Tone::Success)),
        FixState::Pending | FixState::Started => IDLE,
    }
}

/// The glyph and tone of a state word, whatever the entity: what runs or reviews is
/// warning, what is done is success, what is wrong is danger, the rest has no colour. The
/// word is looked up in the state enums, each matched without a wildcard, so a new state
/// is a compile error here.
pub fn mark(state: &str) -> Mark {
    let at = Timestamp::from_unix_seconds(0);
    let milestones = [
        MilestoneState::Planned,
        MilestoneState::Started,
        MilestoneState::TestsWritten,
        MilestoneState::ImplementationDone,
        MilestoneState::Done { at },
    ];
    let fixes = [FixState::Pending, FixState::Started, FixState::Done { at }];
    let decisions = [
        DecisionStatus::Proposed,
        DecisionStatus::Accepted,
        DecisionStatus::Rejected,
        DecisionStatus::Superseded,
    ];
    MissionState::ALL
        .into_iter()
        .find(|candidate| candidate.as_str() == state)
        .map(of_mission)
        .or_else(|| {
            SessionState::ALL
                .into_iter()
                .find(|candidate| candidate.as_str() == state)
                .map(of_session)
        })
        .or_else(|| {
            QuestionState::ALL
                .into_iter()
                .find(|candidate| candidate.as_str() == state)
                .map(of_question)
        })
        .or_else(|| {
            decisions
                .into_iter()
                .find(|candidate| candidate.as_str() == state)
                .map(of_decision)
        })
        .or_else(|| {
            milestones
                .iter()
                .find(|candidate| candidate.name() == state)
                .map(of_milestone)
        })
        .or_else(|| {
            fixes
                .iter()
                .find(|candidate| candidate.name() == state)
                .map(of_fix)
        })
        .unwrap_or(match state {
            // The results of a check are words of no state enum.
            "passed" => ("✓", Some(Tone::Success)),
            "failed" => ("✗", Some(Tone::Danger)),
            _ => IDLE,
        })
}

/// The plain form's word for the kind of an entity, from its identifier.
pub fn kind_word(id: &str) -> &'static str {
    match id.split('-').next() {
        Some("DEC") => "decision",
        Some("MIS") => "mission",
        Some("MIL") => "milestone",
        Some("FIX") => "fix",
        Some("DRV") => "drive",
        Some("SES") => "session",
        Some("QST") => "question",
        Some("DBT") => "debt",
        Some("DEF") => "defect",
        Some("RSK") => "risk",
        Some("NTE") => "note",
        Some("TRP") => "trap",
        Some("ALR") => "alert",
        Some("DLV") => "delivery",
        Some("TSK") => "task",
        Some("REQ") => "request",
        Some("INI") => "initiative",
        Some("NB") => "note",
        _ => "entity",
    }
}

/// Text on one token, for a plain field that is not the last of its line.
pub fn token(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join("-")
}

/// The width a state takes with its glyph.
pub fn state_width(state: &str) -> usize {
    format!("{} {state}", mark(state).0).chars().count()
}

/// A state as the human form writes it, padded to `width` columns after the colour.
pub fn state_cell_with(colour: bool, state: &str, width: usize) -> String {
    let used = state_width(state);
    format!(
        "{}{}",
        state_with(colour, state),
        " ".repeat(width.saturating_sub(used))
    )
}

pub fn state_cell(state: &str, width: usize) -> String {
    state_cell_with(reader().colour, state, width)
}

/// A state as the human form writes it: `● running`, glyph, word, colour on both.
pub fn state_with(colour: bool, state: &str) -> String {
    let (glyph, tone) = mark(state);
    let text = format!("{glyph} {state}");
    match tone {
        Some(tone) => paint_with(colour, tone, &text),
        None => text,
    }
}

/// `◆`, what waits on the human.
pub fn waits() -> &'static str {
    "◆"
}

/// A section heading: capitals, secondary, with an optional count.
pub fn heading(title: &str, count: Option<&str>) -> String {
    let text = match count {
        Some(count) => format!("{} {count}", title.to_uppercase()),
        None => title.to_uppercase(),
    };
    paint(Tone::Dim, &text)
}

/// The human form of a plain line that has no human form of its own: a write's one
/// line becomes `✓ <id> …`, a `next` line the `→` line, any other line stays.
pub fn humanize(line: &str) -> String {
    const KINDS: [&str; 7] = [
        "drive",
        "decision",
        "mission",
        "milestone",
        "fix",
        "review",
        "question",
    ];
    if let Some(command) = line.strip_prefix("next ") {
        return next(command);
    }
    if let Some(text) = line.strip_prefix("note ") {
        return note(text);
    }
    if let Some(authority) = line.strip_prefix("unsent ") {
        return note(&format!("not sent to {authority}"));
    }
    match line.split_once(' ') {
        Some((kind, rest)) if KINDS.contains(&kind) => ok(rest),
        Some(_) | None => line.to_owned(),
    }
}

/// `✓ text` in success.
pub fn ok(text: &str) -> String {
    paint(Tone::Success, &format!("✓ {text}"))
}

/// An indented line of secondary text: a detail of the line above it.
pub fn note(text: &str) -> String {
    format!("  {}", paint(Tone::Dim, text))
}

/// `✗ text` in danger.
pub fn fail(text: &str) -> String {
    paint(Tone::Danger, &format!("✗ {text}"))
}

/// `! text` in warning.
pub fn warn(text: &str) -> String {
    paint(Tone::Warning, &format!("! {text}"))
}

/// `  → command`, the next step, secondary.
pub fn next(command: &str) -> String {
    format!("  {}", paint(Tone::Dim, &format!("→ {command}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_off_leaves_the_text_alone() {
        assert_eq!(paint_with(false, Tone::Danger, "x"), "x");
        assert_eq!(state_with(false, "running"), "● running");
    }

    #[test]
    fn colour_on_uses_the_16_colour_codes_and_resets() {
        assert_eq!(paint_with(true, Tone::Danger, "x"), "\u{1b}[31mx\u{1b}[0m");
        assert_eq!(state_with(true, "done"), "\u{1b}[32m✓ done\u{1b}[0m");
        assert!(!paint_with(true, Tone::Warning, "x").contains("38;"));
    }

    #[test]
    fn only_running_review_done_and_problem_are_coloured() {
        for state in ["ready", "draft", "held", "abandoned"] {
            assert!(!state_with(true, state).contains('\u{1b}'), "{state}");
        }
        for state in ["running", "review", "done", "problem"] {
            assert!(state_with(true, state).contains('\u{1b}'), "{state}");
        }
    }

    #[test]
    fn each_state_has_its_glyph_and_its_word() {
        for (word, glyph) in [
            ("running", "●"),
            ("review", "◎"),
            ("done", "✓"),
            ("problem", "✗"),
            ("ready", "○"),
            ("draft", "◌"),
            ("held", "‖"),
            ("abandoned", "⊘"),
        ] {
            assert_eq!(state_with(false, word), format!("{glyph} {word}"));
        }
    }

    #[test]
    fn every_state_of_every_enum_has_its_mark() {
        use minifactory_model::{
            DecisionStatus, FixState, MilestoneState, MissionState, QuestionState, SessionState,
            Timestamp,
        };
        let done = Timestamp::from_unix_seconds(0);
        let mut expected: Vec<(&str, &str)> = Vec::new();
        for state in MissionState::ALL {
            let glyph = match state {
                MissionState::Draft => "◌",
                MissionState::Ready => "○",
                MissionState::Running => "●",
                MissionState::Checks => "◔",
                MissionState::Review => "◎",
                MissionState::Human => "◍",
                MissionState::Done => "✓",
                MissionState::Problem => "✗",
                MissionState::Abandoned => "⊘",
                MissionState::Held => "‖",
            };
            expected.push((state.as_str(), glyph));
        }
        for state in SessionState::ALL {
            let glyph = match state {
                SessionState::Running | SessionState::Stale => "●",
                SessionState::Ended => "✓",
                SessionState::Lost => "✗",
            };
            expected.push((state.as_str(), glyph));
        }
        for state in QuestionState::ALL {
            let glyph = match state {
                QuestionState::Open => "◆",
                QuestionState::Answered => "✓",
                QuestionState::Assumed => "≈",
            };
            expected.push((state.as_str(), glyph));
        }
        for status in [
            // `draft` is also a mission's state and reads as one by name, so it is left out.
            DecisionStatus::Proposed,
            DecisionStatus::Accepted,
            DecisionStatus::Rejected,
            DecisionStatus::Superseded,
        ] {
            let glyph = match status {
                DecisionStatus::Proposed | DecisionStatus::Draft => "◆",
                DecisionStatus::Accepted => "✓",
                DecisionStatus::Rejected | DecisionStatus::Superseded => "⊘",
            };
            expected.push((status.as_str(), glyph));
        }
        // Milestones and fixes keep the idle mark while under way, as `board` shows them.
        for state in [
            MilestoneState::Planned,
            MilestoneState::Started,
            MilestoneState::TestsWritten,
            MilestoneState::ImplementationDone,
        ] {
            expected.push((state.name(), "○"));
        }
        expected.push((MilestoneState::Done { at: done }.name(), "✓"));
        for state in [FixState::Pending, FixState::Started] {
            expected.push((state.name(), "○"));
        }
        for (state, glyph) in expected {
            assert_eq!(mark(state).0, glyph, "{state}");
        }
        // Only a state that is running, stale or in review is warning; done states success.
        assert_eq!(mark("stale").1, Some(Tone::Warning));
        assert_eq!(mark("lost").1, Some(Tone::Danger));
        assert_eq!(mark("ended").1, Some(Tone::Success));
        // A word no state enum owns is idle.
        assert_eq!(mark("-"), ("○", None));
    }
}
