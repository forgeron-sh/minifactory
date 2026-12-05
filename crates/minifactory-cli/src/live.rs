//! What `run` and `orchestrate` show while they work, in the human form (DEC-0041): the
//! mission, one line per phase, and under the running one the last lines of its session
//! log, redrawn in place. Only on a terminal; every other reader gets one plain line per
//! phase as it ends (see `orchestrate`).

use unicode_width::UnicodeWidthChar;

use crate::ui::{Tone, paint_with};

/// The session log lines shown under the running phase.
pub const TAIL_LINES: usize = 3;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhaseState {
    Done {
        session: String,
        seconds: u64,
    },
    Running {
        session: String,
        seconds: u64,
    },
    /// A session that did not exit 0: `how` is its ending in words (`interrupted`).
    Stopped {
        session: String,
        seconds: u64,
        how: String,
    },
    /// A phase that ended before this call and has no time to show: `merge`.
    Settled,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub label: String,
    pub state: PhaseState,
}

/// Everything one drawing needs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frame {
    pub id: String,
    pub title: String,
    /// Difficulty and model, as one dimmed line.
    pub meta: String,
    pub phases: Vec<Phase>,
    pub tail: Vec<String>,
}

/// The phases a mission already went through, from its recorded sessions of any state:
/// oldest first, one for each session that ended or is stale at `now`, and `merge` when the
/// mission was merged before this call. A stale session (no end, no heartbeat for too
/// long) is a crash the launch records as lost later: it is drawn as lost, to the last
/// heartbeat. A running one is not past: it is the running line.
pub fn history(
    sessions: &[minifactory_model::Session],
    merged: bool,
    now: minifactory_model::Timestamp,
) -> Vec<Phase> {
    let mut past: Vec<&minifactory_model::Session> = sessions
        .iter()
        .filter(|session| {
            session.end.is_some() || session.state(now) == minifactory_model::SessionState::Stale
        })
        .collect();
    past.sort_by_key(|session| session.id);
    let mut phases: Vec<Phase> = past
        .into_iter()
        .map(|session| {
            // No end recorded: it lasted until its last sign of life.
            let until = session
                .end
                .map_or(session.last_heartbeat, minifactory_model::SessionEnd::at);
            let seconds = until
                .as_unix_seconds()
                .saturating_sub(session.started_at.as_unix_seconds());
            let how = if session.end.is_some() {
                crate::shown::session_words(session)
            } else {
                "lost".to_owned()
            };
            let id = session.id.to_string();
            Phase {
                label: session.role.to_string(),
                state: if how == "exited 0" {
                    PhaseState::Done {
                        session: id,
                        seconds,
                    }
                } else {
                    PhaseState::Stopped {
                        session: id,
                        seconds,
                        how,
                    }
                },
            }
        })
        .collect();
    if merged {
        phases.push(Phase {
            label: "merge".to_owned(),
            state: PhaseState::Settled,
        });
    }
    phases
}

/// The phases of a mission's `sessions`, for a screen that is not `run`'s: those
/// [`history`] gives, then one running phase for each session live at `now`, oldest first,
/// and `merge` last when `merged`. The caller keeps the sessions of one mission.
pub fn phases(
    sessions: &[minifactory_model::Session],
    merged: bool,
    now: minifactory_model::Timestamp,
) -> Vec<Phase> {
    let mut phases = history(sessions, false, now);
    let mut running: Vec<&minifactory_model::Session> = sessions
        .iter()
        .filter(|session| session.state(now) == minifactory_model::SessionState::Running)
        .collect();
    running.sort_by_key(|session| session.id);
    phases.extend(running.into_iter().map(|session| {
        Phase {
            label: session.role.to_string(),
            state: PhaseState::Running {
                session: session.id.to_string(),
                seconds: now
                    .as_unix_seconds()
                    .saturating_sub(session.started_at.as_unix_seconds()),
            },
        }
    }));
    if merged {
        phases.push(Phase {
            label: "merge".to_owned(),
            state: PhaseState::Settled,
        });
    }
    phases
}

/// `frame` with the phases still to come after those it has: `checks` and `merge`, and
/// before them the `reviewer` while the last phase is a coder or a fixer, whose work a
/// review follows. They stay on the screen as `○` until the merge ends it.
pub fn with_pending(mut frame: Frame) -> Frame {
    // Merged already: nothing is left to come.
    if frame
        .phases
        .last()
        .is_some_and(|phase| phase.label == "merge" && phase.state == PhaseState::Settled)
    {
        return frame;
    }
    let reviewed = frame
        .phases
        .last()
        .is_some_and(|phase| matches!(phase.label.as_str(), "coder" | "fixer"));
    let to_come: &[&str] = if reviewed {
        &["reviewer", "checks", "merge"]
    } else {
        &["checks", "merge"]
    };
    for pending in to_come {
        frame.phases.push(Phase {
            label: (*pending).to_owned(),
            state: PhaseState::Pending,
        });
    }
    frame
}

/// `4m12s` for a finished phase, `0:48` for one that runs.
pub fn elapsed(seconds: u64, running: bool) -> String {
    if running {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    } else if seconds >= 60 {
        format!("{}m{:02}s", seconds / 60, seconds % 60)
    } else {
        format!("{seconds}s")
    }
}

/// `text` as one run of visible characters: escape sequences are dropped whole (the
/// ones a tool prints for colour, a cursor move or a window title), a tab becomes a
/// space and every other control character goes. What a session's log holds is the
/// agent's own bytes: left as they are they move the cursor and break the redraw.
pub fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                // CSI: parameters, then a final byte 0x40 to 0x7e.
                Some('[') => {
                    for end in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&end) {
                            break;
                        }
                    }
                }
                // OSC: up to a BEL or the two-character ST.
                Some(']') => {
                    while let Some(end) = chars.next() {
                        if end == '\u{7}' {
                            break;
                        }
                        if end == '\u{1b}' {
                            chars.next_if_eq(&'\\');
                            break;
                        }
                    }
                }
                // Any other escape is the character after it, dropped with it.
                Some(_) | None => {}
            },
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// `line` cut to `columns` display columns, ending in `…` when it was cut. The colour
/// codes of this module's own painting are kept whole and do not count, and a reset
/// follows a cut so no colour leaks into the next row. A double-width character counts as
/// two columns and is never split: it is dropped whole when only one column is left.
pub fn clip(line: &str, columns: usize) -> String {
    let width = |c: char| UnicodeWidthChar::width(c).unwrap_or(0);
    let visible = |text: &str| {
        let mut count = 0;
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\u{1b}' {
                for end in chars.by_ref() {
                    if end == 'm' {
                        break;
                    }
                }
            } else {
                count += width(c);
            }
        }
        count
    };
    if visible(line) <= columns {
        return line.to_owned();
    }
    let keep = columns.saturating_sub(1);
    let mut out = String::new();
    let mut count = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            out.push(c);
            for end in chars.by_ref() {
                out.push(end);
                if end == 'm' {
                    break;
                }
            }
        } else if count + width(c) <= keep {
            out.push(c);
            count += width(c);
        } else {
            break;
        }
    }
    if columns > 0 {
        out.push('…');
    }
    if line.contains('\u{1b}') {
        out.push_str("\u{1b}[0m");
    }
    out
}

/// The lines of one drawing, each one terminal row of `columns` at most. The running
/// phase has the tail under it, dimmed.
pub fn render(frame: &Frame, colour: bool, columns: usize) -> Vec<String> {
    let dim = |text: &str| paint_with(colour, Tone::Dim, &plain(text));
    let mut lines = vec![format!("{}  {}", plain(&frame.id), plain(&frame.title))];
    if !frame.meta.is_empty() {
        lines.push(dim(&frame.meta));
    }
    lines.push(String::new());
    let width = frame
        .phases
        .iter()
        .map(|phase| phase.label.chars().count())
        .max()
        .unwrap_or(0);
    for phase in &frame.phases {
        let label = format!("{:<width$}", plain(&phase.label));
        match &phase.state {
            PhaseState::Done { session, seconds } => lines.push(format!(
                "  {}  {session}  {}",
                paint_with(colour, Tone::Success, &format!("✓ {label}")),
                elapsed(*seconds, false)
            )),
            PhaseState::Running { session, seconds } => {
                lines.push(format!(
                    "  {}  {session}  {} {}",
                    paint_with(colour, Tone::Warning, &format!("● {label}")),
                    elapsed(*seconds, true),
                    paint_with(colour, Tone::Warning, "running")
                ));
                lines.extend(frame.tail.iter().map(|line| format!("      {}", dim(line))));
            }
            PhaseState::Stopped {
                session,
                seconds,
                how,
            } => lines.push(format!(
                "  {}  {session}  {} {}",
                paint_with(colour, Tone::Danger, &format!("✗ {label}")),
                elapsed(*seconds, false),
                paint_with(colour, Tone::Danger, how)
            )),
            PhaseState::Settled => lines.push(format!(
                "  {}",
                paint_with(colour, Tone::Success, &format!("✓ {label}"))
            )),
            PhaseState::Pending => lines.push(format!("  ○ {}", plain(&phase.label))),
        }
    }
    lines.iter().map(|line| clip(line, columns)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide_frame(tail: &[&str]) -> Frame {
        Frame {
            id: "MIS-0001".to_owned(),
            title: "T".repeat(200),
            meta: "m".repeat(200),
            phases: vec![Phase {
                label: "coder".to_owned(),
                state: PhaseState::Running {
                    session: "SES-0001".to_owned(),
                    seconds: 3,
                },
            }],
            tail: tail.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    /// The text of a drawn line without the screen's own colour codes.
    fn visible(line: &str) -> String {
        let mut out = String::new();
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            if c == '\u{1b}' {
                for end in chars.by_ref() {
                    if end == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn no_drawn_line_is_wider_than_the_terminal() {
        let long = "x".repeat(300);
        let lines = render(&wide_frame(&[&long, "short"]), true, 80);
        assert_eq!(lines.len(), 6, "{lines:?}");
        for line in &lines {
            assert!(visible(line).chars().count() <= 80, "{line:?}");
        }
        assert!(visible(&lines[0]).starts_with("MIS-0001  TTT"));
    }

    #[test]
    fn a_line_of_double_width_characters_takes_at_most_the_columns() {
        use unicode_width::UnicodeWidthStr;
        let wide = "日本語".repeat(20);
        let lines = render(&wide_frame(&[&wide]), true, 40);
        for line in &lines {
            let width = UnicodeWidthStr::width(visible(line).as_str());
            assert!(width <= 40, "{width} columns: {line:?}");
        }
        // Cut, not dropped: the line still shows its start and that it went on.
        let tail = visible(lines.last().unwrap());
        assert!(tail.contains("日本語") && tail.contains('…'), "{tail:?}");
    }

    #[test]
    fn clip_counts_a_wide_character_as_two_columns_and_never_splits_one() {
        use unicode_width::UnicodeWidthStr;
        // Room for 9 columns then the ellipsis: four wide characters (8), not five.
        let cut = clip(&"日".repeat(30), 10);
        assert_eq!(UnicodeWidthStr::width(cut.as_str()), 9, "{cut:?}");
        assert_eq!(cut, format!("{}…", "日".repeat(4)));
        // A line that fits is returned whole.
        assert_eq!(clip("日日日", 6), "日日日");
    }

    #[test]
    fn a_tail_line_loses_its_control_characters_and_keeps_its_words() {
        let nasty =
            "\u{1b}[32mgreen\u{1b}[0m and a\rcarriage\tx\u{7}bell\u{1b}]0;title\u{7}!\u{7f}";
        let lines = render(&wide_frame(&[nasty]), false, 80);
        let tail = lines.last().unwrap();
        assert!(!tail.chars().any(char::is_control), "{tail:?}");
        for word in ["green", "and a", "carriage", "bell", "!"] {
            assert!(tail.contains(word), "{word} in {tail:?}");
        }
        assert!(
            !tail.contains("title"),
            "the window-title sequence is dropped: {tail:?}"
        );
    }

    #[test]
    fn a_title_with_control_characters_is_one_clean_line() {
        let mut frame = wide_frame(&[]);
        frame.title = "a\rb\u{1b}[31mc".to_owned();
        let lines = render(&frame, false, 80);
        assert_eq!(lines[0], "MIS-0001  abc");
    }

    #[test]
    fn a_narrow_terminal_still_gets_one_row_for_each_line() {
        let lines = render(&wide_frame(&["y".repeat(50).as_str()]), false, 20);
        for line in &lines {
            assert!(line.chars().count() <= 20, "{line:?}");
        }
    }

    #[test]
    fn a_session_that_did_not_exit_0_is_drawn_with_the_cross_and_its_ending() {
        let frame = Frame {
            phases: vec![Phase {
                label: "coder".to_owned(),
                state: PhaseState::Stopped {
                    session: "SES-0001".to_owned(),
                    seconds: 3,
                    how: "interrupted".to_owned(),
                },
            }],
            ..Frame::default()
        };
        let lines = render(&frame, false, 80);
        assert_eq!(
            lines.last().map(String::as_str),
            Some("  ✗ coder  SES-0001  3s interrupted")
        );
    }

    mod history_tests {
        use minifactory_model::Timestamp;

        use super::super::*;

        /// Long after every session of these tests started: a heartbeat before it is stale.
        const NOW: Timestamp = Timestamp::from_unix_seconds(100_000);

        #[test]
        fn no_session_is_no_phase() {
            assert!(history(&[], false, NOW).is_empty());
        }
    }
}
