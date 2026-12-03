//! What `run` and `orchestrate` show while they work, in the human form (DEC-0041): the
//! mission, one line per phase, and under the running one the last lines of its session
//! log, redrawn in place. Only on a terminal; every other reader gets one plain line per
//! phase as it ends (see `orchestrate`).

use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

use unicode_width::UnicodeWidthChar;

use crate::form::{Form, reader};
use crate::ui::{Tone, paint_with};

/// The session log lines shown under the running phase.
pub const TAIL_LINES: usize = 3;
/// How often the screen is redrawn.
pub const REFRESH: Duration = Duration::from_millis(500);
/// Set on a session `run` launches while the caller draws the screen, so the agent's
/// output goes to its log only: the screen shows its last lines.
pub const QUIET_VAR: &str = "MINIFACTORY_QUIET_AGENT";

/// Whether the screen is drawn: the human form, with stderr on a terminal that moves the
/// cursor. A `dumb` terminal prints the cursor sequences as text, so it gets the plain
/// form, as a pipe does (NB-0198).
pub fn enabled() -> bool {
    let term = std::env::var("TERM").ok();
    redraws(
        reader().form,
        std::io::stderr().is_terminal(),
        term.as_deref(),
    )
}

/// [`enabled`] for a given form, stderr and `TERM`.
fn redraws(form: Form, stderr_is_terminal: bool, term: Option<&str>) -> bool {
    form == Form::Human && stderr_is_terminal && term != Some("dumb")
}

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
    /// A phase with no session that ended well: `checks` or `merge`.
    Passed {
        seconds: u64,
    },
    /// A phase with no session that failed: `checks` or `merge`.
    Failed {
        seconds: u64,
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
    /// Lane, difficulty and model, as one dimmed line.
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

/// How `checks` or `merge` ended, for the screen that stays when `run` ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Passed(u64),
    Failed(u64),
    NotRun,
}

/// `frame` with `checks` and `merge` as they ended: the final screen keeps them.
pub fn with_ending(mut frame: Frame, checks: Ended, merge: Ended) -> Frame {
    // A merge shown from before this call is the one now ending: not drawn twice.
    if frame
        .phases
        .last()
        .is_some_and(|phase| phase.label == "merge" && phase.state == PhaseState::Settled)
    {
        frame.phases.pop();
    }
    for (label, ended) in [("checks", checks), ("merge", merge)] {
        frame.phases.push(Phase {
            label: label.to_owned(),
            state: match ended {
                Ended::Passed(seconds) => PhaseState::Passed { seconds },
                Ended::Failed(seconds) => PhaseState::Failed { seconds },
                Ended::NotRun => PhaseState::Pending,
            },
        });
    }
    frame
}

/// What the screen leaves under its last drawing: one blank line, then the summary.
pub fn closing(line: &str) -> String {
    format!("\n{line}")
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
            PhaseState::Passed { seconds } => lines.push(format!(
                "  {}  {}",
                paint_with(colour, Tone::Success, &format!("✓ {label}")),
                elapsed(*seconds, false)
            )),
            PhaseState::Failed { seconds } => lines.push(format!(
                "  {}  {}",
                paint_with(colour, Tone::Danger, &format!("✗ {label}")),
                elapsed(*seconds, false)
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

/// The width of the terminal on stderr, where the screen is drawn; 80 when it cannot be
/// read.
fn columns() -> usize {
    crossterm::terminal::size().map_or(80, |(columns, _)| usize::from(columns))
}

/// Draws frames in place on stderr: each drawing first erases the previous one.
pub struct Screen {
    frame: Frame,
    drawn: usize,
    last: Option<Instant>,
    /// The lines of the last drawing, so an equal one is not written again.
    last_lines: Option<Vec<String>>,
}

impl Screen {
    pub fn new(frame: Frame) -> Self {
        Self {
            frame,
            drawn: 0,
            last: None,
            last_lines: None,
        }
    }

    pub fn frame_mut(&mut self) -> &mut Frame {
        &mut self.frame
    }

    /// Whether the refresh time has passed since the last drawing.
    pub fn due(&self) -> bool {
        self.last.is_none_or(|last| last.elapsed() >= REFRESH)
    }

    /// Redraws the screen's own frame when the refresh time has passed, or `force`.
    pub fn draw(&mut self, force: bool) {
        if force || self.due() {
            let frame = self.frame.clone();
            self.draw_frame(&frame);
        }
    }

    /// Draws `frame` in place of the last drawing.
    pub fn draw_frame(&mut self, frame: &Frame) {
        let mut stderr = std::io::stderr().lock();
        self.draw_to(
            &mut stderr,
            frame,
            reader().colour,
            columns().saturating_sub(1).max(1),
        );
    }

    /// [`Screen::draw_frame`] on `out`, with the colour and width given.
    fn draw_to(&mut self, out: &mut impl Write, frame: &Frame, colour: bool, columns: usize) {
        self.last = Some(Instant::now());
        let lines = render(frame, colour, columns);
        // What is on the screen already is not written again: the refresh redraws a stopped
        // frame every half second, and a terminal flickers on each erase.
        if self.last_lines.as_ref() == Some(&lines) {
            return;
        }
        let mut text = String::new();
        if self.drawn > 0 {
            text.push_str(&format!("\u{1b}[{}A\u{1b}[J", self.drawn));
        }
        for line in &lines {
            text.push_str(line);
            text.push('\n');
        }
        self.drawn = lines.len();
        self.last_lines = Some(lines);
        // Nowhere left to say it: a closed terminal. The run goes on.
        out.write_all(text.as_bytes())
            .and_then(|()| out.flush())
            .ok();
    }

    /// Leaves the last drawing on the screen and prints `line` under it.
    pub fn finish(&mut self, line: &str) {
        self.draw(true);
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr, "{}", closing(line))
            .and_then(|()| stderr.flush())
            .ok();
        self.drawn = 0;
        self.last_lines = None;
    }

    /// Leaves the last drawing on the screen, drawn first when nothing was, and one blank
    /// line under it: the stop the caller prints next has the blank line before its `✗`
    /// as a success has before its `✓`. A drawing already there is left as it is: it may
    /// hold what the frame does not (a merge that failed).
    pub fn stop(&mut self) {
        if self.last_lines.is_none() {
            let frame = with_pending(self.frame.clone());
            self.draw_frame(&frame);
        }
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr).and_then(|()| stderr.flush()).ok();
        self.drawn = 0;
        self.last_lines = None;
    }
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
    fn a_frame_drawn_again_unchanged_is_written_once() {
        let mut screen = Screen::new(Frame::default());
        let mut out = Vec::new();
        let frame = wide_frame(&["a tail line"]);
        screen.draw_to(&mut out, &frame, false, 80);
        let once = out.len();
        assert!(once > 0);
        screen.draw_to(&mut out, &frame, false, 80);
        screen.draw_to(&mut out, &frame, false, 80);
        assert_eq!(out.len(), once, "an unchanged frame was written again");
    }

    #[test]
    fn a_frame_that_changed_is_written_in_place_of_the_last() {
        let mut screen = Screen::new(Frame::default());
        let mut out = Vec::new();
        screen.draw_to(&mut out, &wide_frame(&["one"]), false, 80);
        let once = out.len();
        screen.draw_to(&mut out, &wide_frame(&["two"]), false, 80);
        let text = String::from_utf8(out.split_off(once)).unwrap();
        // Erases the five lines drawn before, then draws the new ones.
        assert!(text.starts_with("\u{1b}[5A\u{1b}[J"), "{text:?}");
        assert!(text.contains("two") && !text.contains("one"), "{text:?}");
    }

    #[test]
    fn a_frame_after_the_screen_was_finished_is_written_even_when_equal() {
        let mut screen = Screen::new(Frame::default());
        let mut out = Vec::new();
        let frame = wide_frame(&[]);
        screen.draw_to(&mut out, &frame, false, 80);
        screen.drawn = 0;
        screen.last_lines = None;
        let once = out.len();
        screen.draw_to(&mut out, &frame, false, 80);
        assert!(
            out.len() > once,
            "a drawing below a finished one was skipped"
        );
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
        use minifactory_model::{
            Ending, MissionId, Role, Session, SessionEnd, SessionId, Timestamp,
        };

        use super::super::*;

        /// Long after every session of these tests started: a heartbeat before it is stale.
        const NOW: Timestamp = Timestamp::from_unix_seconds(100_000);

        fn session(n: u32, role: Role, start: u64, end: Option<SessionEnd>) -> Session {
            Session {
                id: SessionId::new(n),
                mission: Some(MissionId::new(1)),
                role,
                host: "h".to_owned(),
                started_at: Timestamp::from_unix_seconds(start),
                interval_seconds: 10,
                last_heartbeat: Timestamp::from_unix_seconds(start),
                end,
                agent_session: None,
                resumed: None,
                round: None,
            }
        }

        fn ended(at: u64, how: Ending) -> Option<SessionEnd> {
            Some(SessionEnd::Ended {
                at: Timestamp::from_unix_seconds(at),
                how,
            })
        }

        fn lines(phases: Vec<Phase>) -> Vec<String> {
            render(
                &Frame {
                    phases,
                    ..Frame::default()
                },
                false,
                80,
            )
            .into_iter()
            .skip(2)
            .map(|line| line.trim().to_owned())
            .collect()
        }

        fn done(n: u32, role: Role, start: u64, end: u64) -> Session {
            session(n, role, start, ended(end, Ending::Exited { code: 0 }))
        }

        #[test]
        fn no_session_is_no_phase() {
            assert!(history(&[], false, NOW).is_empty());
        }

        #[test]
        fn a_coder_that_is_done_is_one_line_with_its_duration() {
            let phases = history(&[done(4, Role::Coder, 100, 158)], false, NOW);
            assert_eq!(lines(phases), ["✓ coder  SES-0004  58s"]);
        }

        #[test]
        fn a_coder_a_reviewer_a_fixer_and_a_reviewer_come_oldest_first() {
            // Given out of order: the order is the sessions', not the slice's.
            let phases = history(
                &[
                    done(4, Role::Reviewer, 400, 430),
                    done(1, Role::Coder, 0, 58),
                    done(3, Role::Fixer, 300, 372),
                    done(2, Role::Reviewer, 100, 130),
                ],
                false,
                NOW,
            );
            assert_eq!(
                lines(phases),
                [
                    "✓ coder     SES-0001  58s",
                    "✓ reviewer  SES-0002  30s",
                    "✓ fixer     SES-0003  1m12s",
                    "✓ reviewer  SES-0004  30s",
                ]
            );
        }

        #[test]
        fn a_merge_round_shows_as_the_sessions_of_the_round() {
            let phases = history(
                &[
                    done(1, Role::Coder, 0, 10),
                    done(2, Role::Reviewer, 10, 20),
                    done(3, Role::Coder, 30, 45),
                    done(4, Role::Reviewer, 50, 60),
                ],
                false,
                NOW,
            );
            assert_eq!(
                phases.iter().map(|p| p.label.as_str()).collect::<Vec<_>>(),
                ["coder", "reviewer", "coder", "reviewer"]
            );
        }

        #[test]
        fn a_session_still_live_is_not_a_past_phase() {
            let phases = history(
                &[
                    done(1, Role::Coder, 0, 10),
                    silent(2, Role::Reviewer, 20, NOW.as_unix_seconds() - 1),
                ],
                false,
                NOW,
            );
            assert_eq!(lines(phases), ["✓ coder  SES-0001  10s"]);
        }

        #[test]
        fn a_session_that_ended_waiting_is_crossed_with_the_word_waiting() {
            let phases = history(
                &[session(15, Role::Coder, 0, ended(21, Ending::Waiting))],
                false,
                NOW,
            );
            assert_eq!(lines(phases), ["✗ coder  SES-0015  21s waiting"]);
        }

        #[test]
        fn every_ending_but_exit_0_is_crossed_with_its_words() {
            for (how, words) in [
                (Ending::Exited { code: 2 }, "exited 2"),
                (Ending::TimedOut, "timed-out"),
                (Ending::Interrupted, "interrupted"),
                (Ending::Failed, "failed"),
            ] {
                let phases = history(&[session(1, Role::Coder, 0, ended(5, how))], false, NOW);
                assert_eq!(lines(phases), [format!("✗ coder  SES-0001  5s {words}")]);
            }
            let lost = session(
                1,
                Role::Coder,
                0,
                Some(SessionEnd::Lost {
                    at: Timestamp::from_unix_seconds(7),
                }),
            );
            assert_eq!(
                lines(history(&[lost], false, NOW)),
                ["✗ coder  SES-0001  7s lost"]
            );
        }

        /// No end and a heartbeat at `beat`: what a killed agent leaves.
        fn silent(n: u32, role: Role, start: u64, beat: u64) -> Session {
            let mut session = session(n, role, start, None);
            session.last_heartbeat = Timestamp::from_unix_seconds(beat);
            session
        }

        #[test]
        fn a_stale_coder_is_crossed_as_lost_in_its_place_in_the_order() {
            let phases = history(
                &[
                    done(2, Role::Reviewer, 500, 530),
                    silent(1, Role::Coder, 100, 160),
                ],
                false,
                NOW,
            );
            assert_eq!(
                lines(phases),
                [
                    "✗ coder     SES-0001  1m00s lost",
                    "✓ reviewer  SES-0002  30s"
                ]
            );
        }

        #[test]
        fn a_stale_reviewer_and_a_stale_fixer_are_crossed_as_lost_too() {
            for role in [Role::Reviewer, Role::Fixer] {
                let phases = history(&[silent(3, role, 100, 145)], false, NOW);
                assert_eq!(lines(phases), [format!("✗ {role}  SES-0003  45s lost")]);
            }
        }

        #[test]
        fn a_running_session_with_a_fresh_heartbeat_is_not_a_past_phase() {
            let beat = NOW.as_unix_seconds() - 1;
            let phases = history(&[silent(1, Role::Coder, 99_000, beat)], false, NOW);
            assert!(phases.is_empty(), "{phases:?}");
        }

        #[test]
        fn a_merge_done_before_the_call_is_the_last_line() {
            let phases = history(&[done(1, Role::Coder, 0, 10)], true, NOW);
            assert_eq!(lines(phases), ["✓ coder  SES-0001  10s", "✓ merge"]);
        }

        #[test]
        fn phases_of_no_session_is_empty() {
            assert!(phases(&[], false, NOW).is_empty());
        }

        #[test]
        fn phases_gives_a_session_exited_0_as_done_and_one_interrupted_as_stopped() {
            let both = phases(
                &[
                    done(1, Role::Coder, 0, 58),
                    session(2, Role::Reviewer, 100, ended(130, Ending::Interrupted)),
                ],
                false,
                NOW,
            );
            assert_eq!(
                both,
                [
                    Phase {
                        label: "coder".to_owned(),
                        state: PhaseState::Done {
                            session: "SES-0001".to_owned(),
                            seconds: 58
                        }
                    },
                    Phase {
                        label: "reviewer".to_owned(),
                        state: PhaseState::Stopped {
                            session: "SES-0002".to_owned(),
                            seconds: 30,
                            how: "interrupted".to_owned()
                        }
                    },
                ]
            );
        }

        #[test]
        fn phases_gives_a_stale_session_as_lost_and_never_as_running() {
            let phases = phases(&[silent(1, Role::Coder, 100, 160)], false, NOW);
            assert_eq!(
                phases,
                [Phase {
                    label: "coder".to_owned(),
                    state: PhaseState::Stopped {
                        session: "SES-0001".to_owned(),
                        seconds: 60,
                        how: "lost".to_owned()
                    }
                }]
            );
        }

        #[test]
        fn phases_ends_with_each_running_session_in_identifier_order() {
            let beat = NOW.as_unix_seconds() - 1;
            let start = NOW.as_unix_seconds() - 90;
            let phases = phases(
                &[
                    silent(4, Role::Reviewer, start, beat),
                    done(1, Role::Coder, 0, 10),
                    silent(3, Role::Fixer, start - 10, beat),
                ],
                false,
                NOW,
            );
            assert_eq!(
                lines(phases),
                [
                    "✓ coder     SES-0001  10s",
                    "● fixer     SES-0003  1:40 running",
                    "● reviewer  SES-0004  1:30 running",
                ]
            );
        }

        #[test]
        fn phases_of_a_merged_mission_ends_with_the_merge_after_the_past_phases() {
            let phases = phases(&[done(1, Role::Coder, 0, 10)], true, NOW);
            assert_eq!(lines(phases), ["✓ coder  SES-0001  10s", "✓ merge"]);
        }

        #[test]
        fn a_frame_after_the_history_has_this_calls_phases_then_the_pending_ones() {
            let mut frame = Frame {
                phases: history(&[done(1, Role::Coder, 0, 10)], false, NOW),
                ..Frame::default()
            };
            frame.phases.push(Phase {
                label: "reviewer".to_owned(),
                state: PhaseState::Running {
                    session: "SES-0002".to_owned(),
                    seconds: 1,
                },
            });
            assert_eq!(
                lines(with_pending(frame).phases),
                [
                    "✓ coder     SES-0001  10s",
                    "● reviewer  SES-0002  0:01 running",
                    "○ checks",
                    "○ merge",
                ]
            );
        }

        #[test]
        fn a_history_that_ends_in_a_coder_leaves_the_reviewer_pending() {
            let frame = Frame {
                phases: history(&[done(1, Role::Coder, 0, 10)], false, NOW),
                ..Frame::default()
            };
            assert_eq!(
                lines(with_pending(frame).phases),
                [
                    "✓ coder     SES-0001  10s",
                    "○ reviewer",
                    "○ checks",
                    "○ merge",
                ]
            );
        }

        #[test]
        fn a_merge_ending_now_replaces_the_one_from_before_instead_of_repeating_it() {
            let frame = Frame {
                phases: history(&[done(1, Role::Coder, 0, 10)], true, NOW),
                ..Frame::default()
            };
            assert_eq!(
                lines(with_ending(frame, Ended::Passed(0), Ended::Passed(1)).phases),
                ["✓ coder   SES-0001  10s", "✓ checks  0s", "✓ merge   1s"]
            );
        }

        #[test]
        fn a_merged_history_gets_no_pending_phase() {
            let frame = Frame {
                phases: history(&[done(1, Role::Coder, 0, 10)], true, NOW),
                ..Frame::default()
            };
            assert_eq!(
                lines(with_pending(frame).phases),
                ["✓ coder  SES-0001  10s", "✓ merge"]
            );
        }
    }

    fn ran(label: &str) -> Phase {
        Phase {
            label: label.to_owned(),
            state: PhaseState::Done {
                session: "SES-0001".to_owned(),
                seconds: 6,
            },
        }
    }

    fn labels(frame: Frame) -> Vec<String> {
        frame.phases.into_iter().map(|phase| phase.label).collect()
    }

    #[test]
    fn a_reviewer_is_pending_after_a_coder_or_a_fixer_whether_it_runs_or_is_done() {
        for role in ["coder", "fixer"] {
            let done = Frame {
                phases: vec![ran(role)],
                ..Frame::default()
            };
            assert_eq!(
                labels(with_pending(done)),
                [role, "reviewer", "checks", "merge"]
            );
            let running = Frame {
                phases: vec![Phase {
                    label: role.to_owned(),
                    state: PhaseState::Running {
                        session: "SES-0002".to_owned(),
                        seconds: 1,
                    },
                }],
                ..Frame::default()
            };
            assert_eq!(
                labels(with_pending(running)),
                [role, "reviewer", "checks", "merge"]
            );
        }
    }

    #[test]
    fn no_reviewer_is_pending_while_the_last_phase_is_a_reviewer_or_there_is_none() {
        let reviewing = Frame {
            phases: vec![ran("coder"), ran("reviewer")],
            ..Frame::default()
        };
        assert_eq!(
            labels(with_pending(reviewing)),
            ["coder", "reviewer", "checks", "merge"]
        );
        assert_eq!(labels(with_pending(Frame::default())), ["checks", "merge"]);
    }

    #[test]
    fn a_merge_round_coder_shows_its_reviewer_still_to_come() {
        let round = Frame {
            phases: vec![ran("coder"), ran("reviewer"), ran("coder")],
            ..Frame::default()
        };
        let lines = render(&with_pending(round), false, 80);
        let tail: Vec<&str> = lines.iter().rev().take(3).map(String::as_str).collect();
        assert_eq!(tail, ["  ○ merge", "  ○ checks", "  ○ reviewer"]);
    }

    fn ended(checks: Ended, merge: Ended) -> Vec<String> {
        let frame = Frame {
            phases: vec![ran("coder"), ran("reviewer")],
            ..Frame::default()
        };
        render(&with_ending(frame, checks, merge), false, 80)
            .into_iter()
            .skip(2)
            .collect()
    }

    #[test]
    fn the_final_screen_keeps_checks_and_merge_with_their_duration() {
        assert_eq!(
            ended(Ended::Passed(12), Ended::Passed(1)),
            [
                "  ✓ coder     SES-0001  6s",
                "  ✓ reviewer  SES-0001  6s",
                "  ✓ checks    12s",
                "  ✓ merge     1s",
            ]
        );
    }

    #[test]
    fn a_failing_check_is_crossed_and_the_merge_stays_pending() {
        let lines = ended(Ended::Failed(7), Ended::NotRun);
        assert_eq!(lines[2], "  ✗ checks    7s");
        assert_eq!(lines[3], "  ○ merge");
    }

    #[test]
    fn a_failing_merge_is_crossed_after_checks_that_passed() {
        let lines = ended(Ended::Passed(7), Ended::Failed(2));
        assert_eq!(lines[2], "  ✓ checks    7s");
        assert_eq!(lines[3], "  ✗ merge     2s");
    }

    #[test]
    fn the_summary_comes_after_one_blank_line() {
        assert_eq!(closing("done"), "\ndone");
    }

    #[test]
    fn the_phases_to_come_stay_after_the_phases_that_ran() {
        let done = Frame {
            phases: vec![Phase {
                label: "coder".to_owned(),
                state: PhaseState::Done {
                    session: "SES-0001".to_owned(),
                    seconds: 6,
                },
            }],
            ..Frame::default()
        };
        let labels: Vec<String> = with_pending(done)
            .phases
            .into_iter()
            .map(|phase| phase.label)
            .collect();
        assert_eq!(labels, ["coder", "reviewer", "checks", "merge"]);
    }

    fn frame() -> Frame {
        Frame {
            id: "MIS-0002".to_owned(),
            title: "Counting".to_owned(),
            meta: "lane full · difficulty high · model sonnet".to_owned(),
            phases: vec![
                Phase {
                    label: "coder".to_owned(),
                    state: PhaseState::Done {
                        session: "SES-0005".to_owned(),
                        seconds: 252,
                    },
                },
                Phase {
                    label: "reviewer".to_owned(),
                    state: PhaseState::Running {
                        session: "SES-0006".to_owned(),
                        seconds: 48,
                    },
                },
                Phase {
                    label: "checks".to_owned(),
                    state: PhaseState::Pending,
                },
                Phase {
                    label: "merge".to_owned(),
                    state: PhaseState::Pending,
                },
            ],
            tail: vec!["one".to_owned(), "two".to_owned(), "three".to_owned()],
        }
    }

    #[test]
    fn the_frame_has_the_mission_one_line_per_phase_and_the_tail_under_the_running_one() {
        assert_eq!(
            render(&frame(), false, 80),
            [
                "MIS-0002  Counting",
                "lane full · difficulty high · model sonnet",
                "",
                "  ✓ coder     SES-0005  4m12s",
                "  ● reviewer  SES-0006  0:48 running",
                "      one",
                "      two",
                "      three",
                "  ○ checks",
                "  ○ merge",
            ]
        );
    }

    #[test]
    fn colour_is_for_the_states_and_the_dimmed_text_only() {
        let lines = render(&frame(), true, 80);
        assert!(
            lines[3].contains("\u{1b}[32m✓ coder   \u{1b}[0m"),
            "{}",
            lines[3]
        );
        assert!(
            lines[4].contains("\u{1b}[33m● reviewer\u{1b}[0m"),
            "{}",
            lines[4]
        );
        assert!(lines[5].contains("\u{1b}[2mone\u{1b}[0m"), "{}", lines[5]);
        assert!(!lines[8].contains('\u{1b}'), "{}", lines[8]);
    }

    #[test]
    fn a_phase_that_ran_under_a_minute_is_in_seconds() {
        assert_eq!(elapsed(59, false), "59s");
        assert_eq!(elapsed(60, false), "1m00s");
        assert_eq!(elapsed(5, true), "0:05");
        assert_eq!(elapsed(3725, true), "62:05");
    }

    #[test]
    fn the_tail_is_shown_only_under_a_running_phase() {
        let mut done = frame();
        done.phases.remove(1);
        let lines = render(&done, false, 80);
        assert!(
            !lines.iter().any(|line| line.contains("three")),
            "{lines:?}"
        );
    }
}

#[cfg(test)]
mod merge_round_tests {
    use super::*;

    /// MIS-0064: a merge round shows on the screen's meta line and adds one coder and one
    /// reviewer line, in the coloured and the plain forms.
    #[test]
    fn the_screen_shows_the_merge_round_and_its_coder_and_reviewer() {
        let done = |session: &str| PhaseState::Done {
            session: session.to_owned(),
            seconds: 5,
        };
        let phase = |label: &str, session: &str| Phase {
            label: label.to_owned(),
            state: done(session),
        };
        let frame = Frame {
            id: "MIS-0001".to_owned(),
            title: "Title".to_owned(),
            meta: "lane full · difficulty high · model sonnet · merge round 1".to_owned(),
            phases: vec![
                phase("coder", "SES-0001"),
                phase("reviewer", "SES-0002"),
                phase("coder", "SES-0003"),
                phase("reviewer", "SES-0004"),
            ],
            tail: Vec::new(),
        };
        for colour in [false, true] {
            let lines = render(&with_pending(frame.clone()), colour, 200);
            let text = lines.join("\n");
            assert!(text.contains("merge round 1"), "{text}");
            assert_eq!(text.matches("coder").count(), 2, "{text}");
            assert_eq!(text.matches("reviewer").count(), 2, "{text}");
            let merge = lines
                .iter()
                .position(|l| l.contains("merge") && l.contains('○'));
            assert_eq!(merge, Some(lines.len() - 1), "{text}");
        }
    }
}

#[cfg(test)]
mod dumb_terminal_tests {
    use super::{Form, redraws};

    #[test]
    fn a_dumb_terminal_gets_the_plain_form_and_another_terminal_the_screen() {
        assert!(!redraws(Form::Human, true, Some("dumb")));
        assert!(redraws(Form::Human, true, Some("xterm-256color")));
        assert!(redraws(Form::Human, true, None));
    }

    #[test]
    fn a_pipe_or_another_form_never_gets_the_screen() {
        assert!(!redraws(Form::Human, false, Some("xterm")));
        assert!(!redraws(Form::Plain, true, Some("xterm")));
        assert!(!redraws(Form::Json, true, Some("xterm")));
    }
}
