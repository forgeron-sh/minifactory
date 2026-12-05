//! Draws a ticket of DEC-0060: a large card over the dimmed page, with a breadcrumb, the
//! record's title, tabs, and a card of its properties on the right.

use crate::state::DriveSave;
use minifactory_model::knowledge::Draft;
use minifactory_model::product::{Content, EntryId, Product};
use minifactory_model::{
    Decision, Drive, DriveId, MissionSnapshot, MissionState, Question, Scope, Session, Timestamp,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

use super::app::{App, Mode};
use super::draw::{
    Mark, Pal, Tone, boxed, capitalised, clip, column_mark, decision_tone, initiative_tone,
    keys_of, mission_tone, put, put_hints, rule_of, session_tone, width_of,
};
use super::icons::Icon;
use super::ledger::{bar, initiative_glyph};
use super::model::{Snapshot, how_text, span};
use super::pages::{SessionColumn, mission_glyph, session_column};
use super::ticket::{
    Body, Checked, DriveBody, Kind, MissionBody, Mood, SessionBody, Ticket, counted, gathered,
    initiative_missions, last_findings, mission_sessions, sentence, session_drive,
};
use crate::live;
use crate::read::{NoteLinkView, NoteView, missions_of};
use crate::time::{readable, utc};

/// The width of the properties card when the ticket is wide, and when it is not.
const SIDE_WIDE: u16 = 38;
const SIDE_NARROW: u16 = 28;
/// The inner width from which the properties card is the wide one.
const WIDE: u16 = 110;

/// The card of a ticket in `area`: 4 columns from each side and 1 row from the top and the
/// bottom, 1 and 0 below 100 columns (DEC-0060).
pub(super) fn card_of(area: Rect) -> Rect {
    let (across, down) = if area.width >= 100 { (4, 1) } else { (1, 0) };
    Rect::new(
        area.x + across,
        area.y + down,
        area.width.saturating_sub(2 * across),
        area.height.saturating_sub(2 * down),
    )
}

/// One row of the properties card: a glyph, then the text in a column every row shares.
#[derive(Clone)]
pub(super) struct Prop {
    glyph: Mark,
    glyph_tone: Tone,
    text: String,
    text_tone: Tone,
    /// The text goes on the next line where it does not fit, and is not cut.
    wraps: bool,
}

fn prop(glyph: impl Into<Mark>, glyph_tone: Tone, text: impl Into<String>) -> Prop {
    Prop {
        glyph: glyph.into(),
        glyph_tone,
        text: text.into(),
        text_tone: Tone::Fg,
        wraps: false,
    }
}

/// What the header of a ticket says about its record.
struct Head {
    glyph: Mark,
    tone: Tone,
    title: String,
    props: Vec<Prop>,
    /// The record is no longer in the snapshot.
    gone: bool,
}

fn gone(ticket: &Ticket) -> Head {
    Head {
        glyph: Icon::Dot.into(),
        tone: Tone::Faint,
        title: ticket.id.clone(),
        props: Vec::new(),
        gone: true,
    }
}

fn mission_props(
    snapshot: &Snapshot,
    mission: &MissionSnapshot,
    body: Option<&MissionBody>,
) -> Vec<Prop> {
    let definition = &mission.mission;
    let word = |value: Option<String>| value.unwrap_or_else(|| "none".to_owned());
    let initiative = definition.initiative.map(|id| {
        let title = snapshot
            .ledger
            .initiatives
            .iter()
            .find(|initiative| initiative.id == id)
            .map_or(String::new(), |initiative| initiative.title.clone());
        format!("{id}  {title}")
    });
    let round = if mission.merge_rounds > 0 {
        format!(
            "round {} · merge round {}",
            mission.round, mission.merge_rounds
        )
    } else {
        format!("round {}", mission.round)
    };
    let difficulty = definition
        .difficulty
        .map_or(String::new(), |difficulty| difficulty.to_string());
    let bars = super::draw::bars(&difficulty);
    let mut props = vec![
        prop(
            mission_glyph(mission.state),
            mission_tone(mission.state),
            mission.state.as_str(),
        ),
        prop(
            Mark::Bars(if bars.is_empty() {
                "▯▯▯".to_owned()
            } else {
                bars
            }),
            Tone::Dim,
            word(
                definition
                    .difficulty
                    .map(|difficulty| difficulty.to_string()),
            ),
        ),
        prop(
            Icon::Model,
            Tone::Violet,
            word(definition.model.as_ref().map(ToString::to_string)),
        ),
        prop(Icon::Dot, Tone::Violet, round),
        prop(Icon::Initiative, Tone::Dim, word(initiative)),
        prop(
            Icon::Branch,
            Tone::Dim,
            format!("minifactory/{}", definition.id),
        ),
        prop(
            Icon::Drive,
            Tone::Dim,
            word(definition.drive.map(|drive| drive.to_string())),
        ),
    ];
    // Right after the state: why it is held, and what the reviewer last found.
    let mut after = Vec::new();
    if let Some(hold) = &mission.held {
        after.push(Prop {
            text_tone: Tone::Orange,
            wraps: true,
            ..prop(Icon::Dot, Tone::Orange, format!("held: {}", hold.reason))
        });
    }
    if mission.state == MissionState::Problem
        && let Some(findings) = body.and_then(|body| last_findings(&body.events))
    {
        after.push(Prop {
            text_tone: Tone::Red,
            wraps: true,
            ..prop(
                Icon::Dot,
                Tone::Red,
                format!("verdict not valid · {}", counted(findings.len(), "finding")),
            )
        });
    }
    props.splice(1..1, after);
    props
}

/// A titled card under the properties: the touches or the decisions of a mission.
struct Card {
    title: &'static str,
    rows: Vec<Prop>,
}

/// The cards of a mission's ticket: what it may touch and what it treats as decided.
fn mission_cards(snapshot: &Snapshot, mission: &MissionSnapshot) -> Vec<Card> {
    let definition = &mission.mission;
    let none = || {
        vec![Prop {
            text_tone: Tone::Dim,
            ..prop(Mark::Bars(String::new()), Tone::Dim, "none")
        }]
    };
    let touches: Vec<Prop> = definition
        .touches
        .iter()
        .map(|glob| Prop {
            text_tone: Tone::Dim,
            ..prop(Icon::File, Tone::Faint, glob.as_str())
        })
        .collect();
    let decided: Vec<Prop> = definition
        .decided
        .iter()
        .map(|id| {
            // A decision the ledger lacks stands as its identifier alone.
            let text = snapshot
                .ledger
                .decisions
                .iter()
                .find(|decision| decision.id == *id)
                .map_or_else(
                    || id.to_string(),
                    |decision| format!("{id}  {}", decision.title),
                );
            Prop {
                text_tone: Tone::Dim,
                ..prop(Icon::Decision, Tone::Accent, text)
            }
        })
        .collect();
    vec![
        Card {
            title: "Touches",
            rows: if touches.is_empty() { none() } else { touches },
        },
        Card {
            title: "Decided",
            rows: if decided.is_empty() { none() } else { decided },
        },
    ]
}

/// What a drive belongs to, by its scope (DEC-0047): its lifetime follows from it.
fn bound_to(snapshot: &Snapshot, drive: &Drive) -> String {
    match drive.scope {
        Scope::Project => "bound to the project".to_owned(),
        Scope::Mission => snapshot
            .missions
            .values()
            .find(|mission| mission.mission.drive == Some(drive.id))
            .map_or_else(
                || "bound to no mission".to_owned(),
                |mission| format!("bound to {}", mission.mission.id),
            ),
        Scope::Initiative => drive.initiative.map_or_else(
            || "bound to no initiative".to_owned(),
            |initiative| format!("bound to {initiative}"),
        ),
        Scope::Session => drive.session.map_or_else(
            || "bound to no session".to_owned(),
            |session| format!("bound to {session}"),
        ),
    }
}

fn session_props(snapshot: &Snapshot, session: &Session, now: Timestamp) -> Vec<Prop> {
    let state = session.state(now);
    let at = now.as_unix_seconds();
    let ended = session.end.map_or(at, |end| end.at().as_unix_seconds());
    let (glyph, tone) = session_glyph(session, now);
    let id = session.id.to_string();
    let mission = session.mission.map_or_else(
        || crate::shown::mission_word(None),
        |mission| {
            snapshot.missions.get(&mission.to_string()).map_or_else(
                || mission.to_string(),
                |found| format!("{mission}  {}", found.mission.title),
            )
        },
    );
    let mut props = vec![
        prop(glyph, tone, state.as_str()),
        prop(Icon::Session, Tone::Dim, session.role.to_string()),
        prop(Icon::Running, Tone::Dim, mission),
    ];
    let wrapping = |text: String| Prop {
        wraps: true,
        ..prop(Icon::Dot, Tone::Dim, text)
    };
    if let Some(round) = session.round {
        props.push(prop(Icon::Dot, Tone::Violet, format!("round {round}")));
    }
    if let Some(agent) = &session.agent_session {
        props.push(wrapping(format!("agent {agent}")));
    }
    if let Some(resumed) = &session.resumed {
        // The session of the snapshot that has that agent id, else the id itself.
        let from = snapshot
            .sessions
            .iter()
            .find(|found| found.agent_session.as_ref() == Some(resumed))
            .map_or_else(|| resumed.to_string(), |found| found.id.to_string());
        props.push(wrapping(format!("resumed from {from}")));
    }
    if let Some(drive) = session_drive(snapshot, &id) {
        props.push(prop(Icon::Drive, Tone::Dim, format!("drive {drive}")));
    }
    if let Some(question) = snapshot.asked_by.get(&id) {
        props.push(Prop {
            text_tone: Tone::Accent,
            ..prop(Icon::Wait, Tone::Accent, format!("waits on {question}"))
        });
    }
    props.push(prop(Icon::Host, Tone::Dim, session.host.clone()));
    props.push(prop(
        Icon::Clock,
        Tone::Dim,
        format!("started {}", readable(session.started_at)),
    ));
    if let Some(end) = session.end {
        props.push(prop(
            Icon::Clock,
            Tone::Dim,
            format!("ended {}", readable(end.at())),
        ));
    }
    props.push(prop(
        Icon::Clock,
        Tone::Dim,
        span(ended.saturating_sub(session.started_at.as_unix_seconds())),
    ));
    // How it ended, only once it did.
    if session.end.is_some() {
        props.push(prop(Icon::Dot, Tone::Dim, how_text(session, state)));
    }
    props
}

/// The glyph of a session's column and its tone.
fn session_glyph(session: &Session, now: Timestamp) -> (Mark, Tone) {
    let column = session_column(session, now);
    (column_mark(column), session_tone(column))
}

fn head_of(app: &App, ticket: &Ticket) -> Head {
    let snapshot = &app.snapshot;
    let now = app.now();
    let ledger = &snapshot.ledger;
    let id = ticket.id.as_str();
    match ticket.kind {
        Kind::Mission => snapshot.missions.get(id).map_or_else(
            || gone(ticket),
            |mission| Head {
                glyph: mission_glyph(mission.state).into(),
                tone: mission_tone(mission.state),
                title: mission.mission.title.clone(),
                props: mission_props(
                    snapshot,
                    mission,
                    match &ticket.body {
                        Body::Mission(body) => Some(body),
                        Body::Nothing
                        | Body::Text(_)
                        | Body::Session(_)
                        | Body::Drive(_)
                        | Body::Note(_)
                        | Body::Links(_) => None,
                    },
                ),
                gone: false,
            },
        ),
        Kind::Session => snapshot
            .sessions
            .iter()
            .find(|session| session.id.to_string() == id)
            .map_or_else(
                || gone(ticket),
                |session| {
                    let (glyph, tone) = session_glyph(session, now);
                    let mission = snapshot
                        .missions
                        .get(&crate::shown::mission_word(session.mission))
                        .map_or(String::new(), |found| found.mission.title.clone());
                    Head {
                        glyph,
                        tone,
                        title: format!("{} of {mission}", capitalised(&session.role.to_string())),
                        props: session_props(snapshot, session, now),
                        gone: false,
                    }
                },
            ),
        Kind::Drive => ledger
            .drives
            .iter()
            .find(|info| info.drive.id.to_string() == id)
            .map_or_else(
                || gone(ticket),
                |info| {
                    let drive = &info.drive;
                    let cleaned = drive.cleaned.is_some();
                    let tone = if cleaned { Tone::Faint } else { Tone::Fg };
                    let writers = if drive.writers.is_empty() {
                        "none".to_owned()
                    } else {
                        drive
                            .writers
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    let mut props = vec![
                        prop(
                            Icon::Drive,
                            tone,
                            if cleaned { "cleaned" } else { "active" },
                        ),
                        prop(
                            Icon::Dot,
                            if drive.scope.as_str() == "project" {
                                Tone::Violet
                            } else {
                                Tone::Dim
                            },
                            format!("{} scope", drive.scope),
                        ),
                        prop(Icon::Dot, Tone::Dim, bound_to(snapshot, drive)),
                        prop(
                            Icon::Dot,
                            Tone::Dim,
                            format!("caps {}", crate::drive::caps_text(drive.caps())),
                        ),
                        prop(Icon::Dot, Tone::Dim, format!("{} layout", drive.layout)),
                        prop(Icon::User, Tone::Dim, format!("writers: {writers}")),
                    ];
                    if let Body::Drive(body) = &ticket.body {
                        props.push(match body.saves.last() {
                            Some(save) => prop(
                                Icon::Commit,
                                Tone::Green,
                                format!("head {}", short(&save.head)),
                            ),
                            None => prop(Icon::Dot, Tone::Dim, "never saved"),
                        });
                        props.push(prop(
                            Icon::Dot,
                            Tone::Dim,
                            format!(
                                "{} save{}",
                                body.saves.len(),
                                if body.saves.len() == 1 { "" } else { "s" }
                            ),
                        ));
                    }
                    Head {
                        glyph: Icon::Drive.into(),
                        tone,
                        title: drive.name.clone(),
                        props,
                        gone: false,
                    }
                },
            ),
        Kind::Decision => ledger
            .decisions
            .iter()
            .find(|decision| decision.id.to_string() == id)
            .map_or_else(
                || gone(ticket),
                |decision| {
                    let tone = decision_tone(decision.status);
                    Head {
                        glyph: Icon::Decision.into(),
                        tone,
                        title: decision.title.clone(),
                        props: vec![prop(Icon::Decision, tone, decision.status.as_str())],
                        gone: false,
                    }
                },
            ),
        Kind::Question => ledger
            .questions
            .iter()
            .find(|question| question.id.to_string() == id)
            .map_or_else(|| gone(ticket), |question| question_head(question, now)),
        Kind::Initiative => ledger
            .initiatives
            .iter()
            .find(|initiative| initiative.id.to_string() == id)
            .map_or_else(
                || gone(ticket),
                |initiative| {
                    let tone = initiative_tone(initiative.status);
                    let missions = missions_of(snapshot.missions.values(), initiative.id);
                    let done = missions
                        .iter()
                        .filter(|mission| mission.state == MissionState::Done)
                        .count();
                    let running = missions
                        .iter()
                        .filter(|mission| {
                            snapshot
                                .running
                                .iter()
                                .any(|session| session.mission == Some(mission.mission.id))
                        })
                        .count();
                    let mut props = vec![
                        prop(
                            initiative_glyph(initiative.status),
                            tone,
                            initiative.status.as_str(),
                        ),
                        prop(
                            Icon::Merge,
                            Tone::Green,
                            format!("{done}/{} merged", missions.len()),
                        ),
                        prop(Icon::Running, Tone::Yellow, format!("{running} running")),
                    ];
                    let asked = missions
                        .iter()
                        .filter(|mission| {
                            snapshot.waiting.iter().any(|item| {
                                item.mission == Some(mission.mission.id)
                                    || item.row.id == mission.mission.id.to_string()
                            })
                        })
                        .count();
                    if asked > 0 {
                        props.push(Prop {
                            text_tone: Tone::Accent,
                            ..prop(Icon::Needs, Tone::Accent, format!("{asked} need you"))
                        });
                    }
                    Head {
                        glyph: initiative_glyph(initiative.status).into(),
                        tone,
                        title: initiative.title.clone(),
                        props,
                        gone: false,
                    }
                },
            ),
        Kind::Note => ledger.notes.iter().find(|note| note.id == id).map_or_else(
            || gone(ticket),
            |note| {
                let mut props = vec![
                    prop(Icon::Note, Tone::Dim, note.word),
                    prop(Icon::Dot, Tone::Dim, note.status),
                    prop(Icon::Dot, Tone::Dim, format!("{} scope", note.scope)),
                ];
                if let Body::Note(view) = &ticket.body {
                    props.push(prop(Icon::User, Tone::Dim, format!("by {}", view.author)));
                    props.extend(view.properties.iter().map(|(name, value)| {
                        prop(Icon::Dot, Tone::Dim, format!("{name} {value}"))
                    }));
                }
                props.push(prop(Icon::Clock, Tone::Dim, utc(note.written_at)));
                Head {
                    glyph: Icon::Note.into(),
                    tone: if note.live { Tone::Fg } else { Tone::Dim },
                    title: note.title.clone(),
                    props,
                    gone: false,
                }
            },
        ),
        Kind::Other => Head {
            glyph: Icon::Dot.into(),
            tone: Tone::Dim,
            title: ticket.id.clone(),
            props: Vec::new(),
            gone: false,
        },
    }
}

fn question_head(question: &Question, now: Timestamp) -> Head {
    let open = question.answer.is_none();
    let (glyph, tone) = if open {
        (Icon::Wait, Tone::Accent)
    } else {
        (Icon::Check, Tone::Green)
    };
    let mut props = vec![prop(glyph, tone, if open { "open" } else { "answered" })];
    if question.blocking {
        props.push(prop(Icon::Dot, Tone::Accent, "blocking"));
    }
    props.push(prop(
        Icon::Dot,
        Tone::Dim,
        crate::note::scope_text(question.scope()),
    ));
    props.push(prop(
        Icon::User,
        Tone::Dim,
        format!("asked by the {}", question.role),
    ));
    if let Some(rule) = &question.rule {
        props.push(prop(Icon::Dot, Tone::Dim, format!("rule {rule}")));
    }
    if let Some(session) = question.session {
        props.push(prop(Icon::Session, Tone::Dim, session.to_string()));
    }
    props.push(prop(
        Icon::Clock,
        Tone::Dim,
        format!(
            "{} ago",
            span(
                now.as_unix_seconds()
                    .saturating_sub(question.asked_at.as_unix_seconds())
            )
        ),
    ));
    Head {
        glyph: glyph.into(),
        tone,
        title: question.first_line().to_owned(),
        props,
        gone: false,
    }
}

/// Paints everything of the page outside the card in the one faint colour, so the human
/// keeps their place and nothing behind competes with the ticket.
fn fade(frame: &mut Frame<'_>, area: Rect, card: Rect, pal: Pal) {
    let style = pal.backdrop();
    let buffer = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let inside =
                x >= card.left() && x < card.right() && y >= card.top() && y < card.bottom();
            if inside {
                continue;
            }
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.fg = style.fg.unwrap_or(Color::Reset);
                cell.bg = Color::Reset;
                cell.modifier = style.add_modifier;
            }
        }
    }
}

/// The text of `text` cut into lines of at most `width` columns, at spaces where it can.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        for word in line.split(' ') {
            let mut word = word.to_owned();
            // A word longer than the line is cut where the line ends.
            while word.chars().count() > width {
                let head: String = word.chars().take(width).collect();
                let rest: String = word.chars().skip(width).collect();
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }
                lines.push(head);
                word = rest;
            }
            let joined = if current.is_empty() {
                word.clone()
            } else {
                format!("{current} {word}")
            };
            if joined.chars().count() > width {
                lines.push(std::mem::take(&mut current));
                current = word;
            } else {
                current = joined;
            }
        }
        lines.push(current);
    }
    lines
}

/// The card of properties: its glyphs, then the text of every row from one column, and
/// last the command that settles the record, wrapped on spaces and never cut.
fn draw_props(
    frame: &mut Frame<'_>,
    rect: Rect,
    props: &[Prop],
    next: Option<&str>,
    pal: Pal,
) -> u16 {
    if props.is_empty() || rect.width < 12 {
        return 0;
    }
    let glyphs: Vec<String> = props.iter().map(|prop| prop.glyph.show(&pal)).collect();
    let next_glyph = pal.icon(Icon::Needs).to_owned();
    let gw = glyphs
        .iter()
        .chain(next.map(|_| &next_glyph))
        .map(|glyph| width_of(glyph))
        .max()
        .unwrap_or(1)
        + 2;
    let room = usize::from(rect.width.saturating_sub(gw + 4));
    let wrapped = next.map_or_else(Vec::new, |command| wrap(&format!("next {command}"), room));
    let texts: Vec<Vec<String>> = props
        .iter()
        .map(|row| {
            if row.wraps {
                wrap(&row.text, room)
            } else {
                vec![clip(&row.text, room)]
            }
        })
        .collect();
    let rows: usize = texts.iter().map(Vec::len).sum();
    let height = u16::try_from(rows + wrapped.len() + 2).unwrap_or(u16::MAX);
    let rect = Rect {
        height: height.min(rect.height),
        ..rect
    };
    if rect.height < 3 {
        return 0;
    }
    boxed(frame, rect, pal, pal.faint(), Some("Properties"));
    let mut y = 1;
    for (i, row) in props.iter().enumerate() {
        let glyph = glyphs.get(i).map_or("", String::as_str);
        put(frame, rect, 2, y, glyph, pal.tone(row.glyph_tone));
        for line in texts.get(i).into_iter().flatten() {
            if y + 1 >= rect.height {
                break;
            }
            put(frame, rect, 2 + gw, y, line, pal.tone(row.text_tone));
            y += 1;
        }
    }
    for (i, line) in wrapped.iter().enumerate() {
        if y + 1 >= rect.height {
            break;
        }
        if i == 0 {
            put(frame, rect, 2, y, &next_glyph, pal.accent());
        }
        put(frame, rect, 2 + gw, y, line, pal.dim());
        y += 1;
    }
    rect.height
}

/// A card under the properties in `rect`, which is all the room left: the rows that fit,
/// the last of them replaced by the count left when they do not all fit. Nothing is drawn
/// with less than 3 rows of room. Returns the height used.
fn draw_card(frame: &mut Frame<'_>, rect: Rect, card: &Card, pal: Pal) -> u16 {
    if rect.height < 3 || rect.width < 12 {
        return 0;
    }
    let room = usize::from(rect.height - 2);
    let mut rows = card.rows.clone();
    if rows.len() > room {
        let kept = room.saturating_sub(1);
        let left = rows.len() - kept;
        rows.truncate(kept);
        rows.push(Prop {
            text_tone: Tone::Dim,
            ..prop(
                Mark::Bars(String::new()),
                Tone::Dim,
                format!("+{left} more"),
            )
        });
    }
    let glyphs: Vec<String> = rows.iter().map(|row| row.glyph.show(&pal)).collect();
    let gw = glyphs
        .iter()
        .map(|glyph| width_of(glyph))
        .max()
        .unwrap_or(1)
        .max(1)
        + 2;
    let height = u16::try_from(rows.len() + 2).unwrap_or(u16::MAX);
    let rect = Rect {
        height: height.min(rect.height),
        ..rect
    };
    boxed(frame, rect, pal, pal.faint(), Some(card.title));
    let width = usize::from(rect.width.saturating_sub(gw + 4));
    for (i, row) in rows.iter().enumerate() {
        let Ok(y) = u16::try_from(i + 1) else { break };
        put(
            frame,
            rect,
            2,
            y,
            glyphs.get(i).map_or("", String::as_str),
            pal.tone(row.glyph_tone),
        );
        put(
            frame,
            rect,
            2 + gw,
            y,
            &clip(&row.text, width),
            pal.tone(row.text_tone),
        );
    }
    rect.height
}

/// The tab names with the current one highlighted.
fn draw_tabs(frame: &mut Frame<'_>, inner: Rect, y: u16, ticket: &Ticket, pal: Pal) {
    let mut x = 0;
    for (i, name) in ticket.tabs().iter().enumerate() {
        let text = format!(" {name} ");
        let style = if i == ticket.tab {
            pal.sel().add_modifier(Modifier::BOLD)
        } else {
            pal.dim()
        };
        put(frame, inner, x, y, &text, style);
        x += width_of(&text) + 1;
    }
    put(frame, inner, x + 1, y, "tab ⇧tab", pal.faint());
}

/// Draws the ticket on top of `app`'s stack over the page already drawn in `area`.
pub(super) fn draw_ticket(frame: &mut Frame<'_>, area: Rect, app: &App, pal: Pal) {
    let Some(ticket) = app.tickets.last() else {
        return;
    };
    let card = card_of(area);
    fade(frame, area, card, pal);
    boxed(frame, card, pal, pal.accent(), None);
    // The rule under the breadcrumb joins the card's two sides.
    let rule = rule_of(pal, card.width);
    put(frame, card, 0, 2, &rule, pal.accent());
    let inner = Rect::new(
        card.x + 2,
        card.y + 1,
        card.width.saturating_sub(4),
        card.height.saturating_sub(2),
    );
    let head = head_of(app, ticket);
    draw_crumb(frame, inner, app, ticket, &head, pal);
    put(
        frame,
        inner,
        0,
        3,
        &head.glyph.show(&pal),
        pal.tone(head.tone),
    );
    put(
        frame,
        inner,
        2,
        3,
        &clip(&head.title, usize::from(inner.width.saturating_sub(2))),
        pal.bold(),
    );
    let tabbed = ticket.tabs().len() > 1;
    if tabbed {
        draw_tabs(frame, inner, 5, ticket, pal);
    }
    let top = if tabbed { 7 } else { 5 };
    let side = if inner.width >= WIDE {
        SIDE_WIDE
    } else {
        SIDE_NARROW
    };
    let room = inner.height.saturating_sub(top + 1);
    let props = Rect::new(
        inner.x + inner.width.saturating_sub(side),
        inner.y + top,
        side.min(inner.width),
        room,
    );
    let next = app.snapshot.next_command(&ticket.id);
    let mut used = draw_props(frame, props, &head.props, next.as_deref(), pal);
    let cards = match ticket.kind {
        Kind::Mission => app
            .snapshot
            .missions
            .get(&ticket.id)
            .map(|mission| mission_cards(&app.snapshot, mission))
            .unwrap_or_default(),
        Kind::Session
        | Kind::Drive
        | Kind::Decision
        | Kind::Question
        | Kind::Initiative
        | Kind::Note
        | Kind::Other => Vec::new(),
    };
    for card in &cards {
        let free = Rect {
            y: props.y + used,
            height: props.height.saturating_sub(used),
            ..props
        };
        used += draw_card(frame, free, card, pal);
    }
    let main = Rect::new(
        inner.x,
        inner.y + top,
        inner.width.saturating_sub(side + 2),
        room,
    );
    draw_body(frame, main, app, ticket, &head, pal);
    let hints = keys_of(app);
    put_hints(
        frame,
        area,
        inner.x - area.x,
        inner.y + inner.height - 1 - area.y,
        inner.x + inner.width - area.x,
        &hints,
        pal,
    );
}

/// The project, the page, then the record, and how to leave.
fn draw_crumb(
    frame: &mut Frame<'_>,
    inner: Rect,
    app: &App,
    ticket: &Ticket,
    head: &Head,
    pal: Pal,
) {
    let leave = if app.tickets.len() > 1 {
        "esc back"
    } else {
        "esc close"
    };
    let leave_x = inner.width.saturating_sub(width_of(leave));
    let mut x = 0;
    for (text, style) in [
        (app.project_name().to_owned(), pal.dim()),
        (format!(" {} ", pal.icon(Icon::Arrow)), pal.faint()),
        (ticket.kind.page().to_owned(), pal.dim()),
        (format!(" {} ", pal.icon(Icon::Arrow)), pal.faint()),
    ] {
        put(frame, inner, x, 0, &text, style);
        x += width_of(&text);
    }
    put(
        frame,
        inner,
        x,
        0,
        &head.glyph.show(&pal),
        pal.tone(head.tone),
    );
    let label = format!("{}  {}", ticket.id, head.title);
    let room = usize::from(leave_x.saturating_sub(x + 4));
    put(frame, inner, x + 2, 0, &clip(&label, room), pal.fg());
    put(frame, inner, leave_x, 0, leave, pal.faint());
}

/// One line of a body: pieces in a tone, bold or not, drawn one after the other.
type Line = Vec<(String, Tone, bool)>;

fn text_line(text: impl Into<String>, tone: Tone) -> Line {
    vec![(text.into(), tone, false)]
}

fn heading(text: &str) -> Line {
    vec![(text.to_owned(), Tone::Fg, true)]
}

/// Draws `lines` from the first one `scroll` lines down, and tells the ticket how far it
/// can go.
fn draw_lines(frame: &mut Frame<'_>, main: Rect, lines: &[Line], ticket: &Ticket, pal: Pal) {
    let room = usize::from(main.height);
    ticket.reach.set(lines.len().saturating_sub(room));
    let first = ticket.scroll.min(ticket.reach.get());
    for (i, line) in lines.iter().skip(first).take(room).enumerate() {
        let y = u16::try_from(i).unwrap_or(u16::MAX);
        let mut x = 0;
        for (text, tone, bold) in line {
            let style = if *bold {
                pal.tone(*tone).add_modifier(Modifier::BOLD)
            } else {
                pal.tone(*tone)
            };
            put(frame, main, x, y, text, style);
            x += width_of(text);
        }
    }
}

fn wrapped(text: &str, width: u16, tone: Tone) -> Vec<Line> {
    wrap(text, usize::from(width))
        .into_iter()
        .map(|line| text_line(line, tone))
        .collect()
}

/// A milestone or a fix item with its box, its title and its identifier.
fn checked_line(item: &Checked, width: u16, pal: Pal) -> Line {
    let (mark, mark_tone, title_tone) = if item.done {
        (pal.icon(Icon::Boxed), Tone::Green, Tone::Dim)
    } else {
        (pal.icon(Icon::Box), Tone::Dim, Tone::Fg)
    };
    let room = usize::from(width).saturating_sub(item.id.chars().count() + 4);
    vec![
        (format!("{mark} "), mark_tone, false),
        (clip(&item.title, room), title_tone, false),
        (format!(" {}", item.id), Tone::Faint, false),
    ]
}

/// What keeps a mission in problem, first in its Overview: the findings of the last
/// verdict (DEC-0032), each under its title.
fn blocking_lines(mission: &MissionSnapshot, body: &MissionBody, width: u16) -> Vec<Line> {
    if mission.state != MissionState::Problem {
        return Vec::new();
    }
    let Some(findings) = last_findings(&body.events) else {
        return Vec::new();
    };
    let mut lines = vec![heading("Blocking")];
    if findings.is_empty() {
        lines.push(text_line("The last verdict kept no findings.", Tone::Dim));
    }
    for (number, finding) in findings.iter().enumerate() {
        lines.push(text_line(
            format!("{}. {}", number + 1, finding.title),
            Tone::Fg,
        ));
        for mut line in wrapped(&finding.body, width.saturating_sub(2), Tone::Dim) {
            line.insert(0, ("  ".to_owned(), Tone::Dim, false));
            lines.push(line);
        }
    }
    lines.push(Vec::new());
    lines
}

fn overview_lines(
    mission: &MissionSnapshot,
    body: &MissionBody,
    width: u16,
    pal: Pal,
) -> Vec<Line> {
    let mut lines = blocking_lines(mission, body, width);
    lines.extend(wrapped(&mission.mission.body, width, Tone::Fg));
    lines.push(Vec::new());
    lines.push(heading("Done when"));
    lines.extend(
        body.milestones
            .iter()
            .map(|item| checked_line(item, width, pal)),
    );
    for round in &body.rounds {
        lines.push(Vec::new());
        lines.push(heading(&round.name));
        lines.extend(
            round
                .items
                .iter()
                .map(|item| checked_line(item, width, pal)),
        );
    }
    if let Some(problem) = &body.problem {
        lines.push(Vec::new());
        lines.push(text_line(problem.clone(), Tone::Red));
    }
    lines
}

/// The columns a line of Activity keeps for what follows its sentence: two spaces, the
/// time `log` prints, two spaces and 7 characters of the commit, after the 2 of the bullet.
const ACTIVITY_TAIL: u16 = 2 + 2 + 20 + 2 + 7;

fn activity_lines(body: &MissionBody, width: u16, pal: Pal) -> Vec<Line> {
    if body.events.is_empty() {
        return vec![text_line(
            body.problem
                .clone()
                .unwrap_or_else(|| "No events.".to_owned()),
            Tone::Dim,
        )];
    }
    // Below 60 columns the sentence is clipped to a little room all the same.
    let room = usize::from(width.saturating_sub(ACTIVITY_TAIL)).max(12);
    body.events
        .iter()
        .map(|event| {
            let said = sentence(&event.record, event.actor);
            let tone = match said.mood {
                Mood::Good => Tone::Green,
                Mood::Bad => Tone::Red,
                Mood::Held => Tone::Orange,
                Mood::Plain => Tone::Dim,
            };
            vec![
                (format!("{} ", pal.icon(Icon::Bullet)), Tone::Faint, false),
                (clip(&said.text, room), tone, false),
                (format!("  {}", utc(event.at)), Tone::Faint, false),
                (
                    format!("  {}", event.head.chars().take(7).collect::<String>()),
                    Tone::Faint,
                    false,
                ),
            ]
        })
        .collect()
}

/// The end of a log, under `header` when it has one, from `scroll` lines back.
fn draw_log(
    frame: &mut Frame<'_>,
    main: Rect,
    header: Option<Line>,
    lines: &[String],
    ticket: &Ticket,
    pal: Pal,
) {
    let top = if header.is_some() { 2 } else { 0 };
    if let Some(header) = header {
        let mut x = 0;
        for (text, tone, bold) in header {
            let style = if bold {
                pal.tone(tone).add_modifier(Modifier::BOLD)
            } else {
                pal.tone(tone)
            };
            put(frame, main, x, 0, &text, style);
            x += width_of(&text);
        }
    }
    let room = usize::from(main.height).saturating_sub(top);
    ticket.reach.set(lines.len().saturating_sub(room));
    let back = ticket.scroll.min(ticket.reach.get());
    let end = lines.len() - back;
    let start = end.saturating_sub(room);
    for (i, line) in lines.get(start..end).unwrap_or_default().iter().enumerate() {
        let y = u16::try_from(i + top).unwrap_or(u16::MAX);
        put(
            frame,
            main,
            0,
            y,
            &clip(line, usize::from(main.width)),
            pal.fg(),
        );
    }
}

/// A small board of the four columns of the Sessions page, for one mission's sessions.
fn draw_sessions(frame: &mut Frame<'_>, main: Rect, app: &App, ticket: &Ticket, pal: Pal) {
    let columns = mission_sessions(&app.snapshot, &ticket.id);
    if columns.iter().all(Vec::is_empty) {
        put(frame, main, 0, 0, "No session yet.", pal.dim());
        return;
    }
    let width = (main.width / 4).max(10);
    let mut flat = 0;
    for (column, cards) in SessionColumn::ALL.iter().zip(&columns) {
        let Ok(at) = u16::try_from(column_index(*column)) else {
            continue;
        };
        let x = at * width;
        let tone = session_tone(*column);
        put(
            frame,
            main,
            x,
            0,
            &column_mark(*column).show(&pal),
            pal.tone(tone),
        );
        // A column too narrow for its name shows its count only.
        let heading = if width >= 15 {
            format!("{} {}", column.title(), cards.len())
        } else {
            cards.len().to_string()
        };
        put(frame, main, x + 2, 0, &heading, pal.dim());
        for (i, card) in cards.iter().enumerate() {
            let on = flat == ticket.sel;
            flat += 1;
            let Ok(y) = u16::try_from(2 + 3 * i) else {
                break;
            };
            let room = usize::from(width.saturating_sub(2));
            if on {
                for row in [y, y + 1] {
                    put(
                        frame,
                        main,
                        x,
                        row,
                        &" ".repeat(usize::from(width - 1)),
                        pal.sel(),
                    );
                }
            }
            let sel = |style: Style| if on { pal.sel() } else { style };
            put(
                frame,
                main,
                x,
                y,
                &column_mark(*column).show(&pal),
                sel(pal.tone(tone)),
            );
            put(frame, main, x + 2, y, &clip(&card.id, room), sel(pal.fg()));
            let how = format!("{} · {}", card.role, card.corner);
            put(
                frame,
                main,
                x + 2,
                y + 1,
                &clip(&how, room),
                sel(pal.faint()),
            );
        }
    }
}

fn column_index(column: SessionColumn) -> usize {
    SessionColumn::ALL
        .iter()
        .position(|found| *found == column)
        .unwrap_or(0)
}

fn draw_live(
    frame: &mut Frame<'_>,
    main: Rect,
    app: &App,
    ticket: &Ticket,
    body: &MissionBody,
    pal: Pal,
) {
    let Some(live) = &body.live else {
        put(
            frame,
            main,
            0,
            0,
            "No session is running for this mission.",
            pal.dim(),
        );
        return;
    };
    let role = |sessions: &[Session]| {
        sessions
            .iter()
            .find(|session| session.id.to_string() == live.session)
            .map(|session| session.role.to_string())
    };
    // The session ended: its log stays, dim and with no spinner, until another starts.
    if let Some(how) = &live.ended {
        let role = role(&app.snapshot.sessions).unwrap_or_default();
        let header = vec![(
            format!("{} · {role} · ended · {how}", live.session),
            Tone::Dim,
            false,
        )];
        let lines = live.lines.as_deref().unwrap_or_default();
        draw_log(frame, main, Some(header), lines, ticket, pal);
        if live.lines.is_none() {
            put(
                frame,
                main,
                0,
                2,
                &format!(
                    "{} has no log on this machine or in the store.",
                    live.session
                ),
                pal.dim(),
            );
        }
        return;
    }
    let facts = app
        .snapshot
        .running
        .iter()
        .find(|session| session.id.to_string() == live.session)
        .map_or(String::new(), |session| {
            format!(
                " · {} · {}",
                session.role,
                span(
                    app.now()
                        .as_unix_seconds()
                        .saturating_sub(session.started_at.as_unix_seconds())
                )
            )
        });
    let header = vec![
        (format!("{} ", pal.spin()), Tone::Yellow, false),
        (format!("{}{facts}", live.session), Tone::Dim, false),
    ];
    let lines = live.lines.as_deref().unwrap_or_default();
    draw_log(frame, main, Some(header), lines, ticket, pal);
}

/// The phases of the mission as `run`'s screen draws them, from the sessions of the
/// snapshot: the same lines, with the glyphs in the tones of the theme.
fn draw_phases(
    frame: &mut Frame<'_>,
    main: Rect,
    app: &App,
    ticket: &Ticket,
    body: &MissionBody,
    pal: Pal,
) {
    let Some(mission) = app.snapshot.missions.get(&ticket.id) else {
        return;
    };
    let sessions: Vec<_> = app
        .snapshot
        .sessions
        .iter()
        .filter(|session| session.mission == Some(mission.mission.id))
        .cloned()
        .collect();
    let mut shown = live::Frame {
        id: ticket.id.clone(),
        phases: live::phases(&sessions, body.merged, app.now()),
        ..live::Frame::default()
    };
    // What is still to come is drawn only where it follows by itself: a held, problem,
    // abandoned, draft or ready mission needs a human first, and the others answer no.
    if matches!(
        mission.state,
        MissionState::Running | MissionState::Review | MissionState::Done
    ) {
        shown = live::with_pending(shown);
    }
    if shown
        .phases
        .iter()
        .any(|phase| matches!(phase.state, live::PhaseState::Running { .. }))
        && let Some(log) = body.live.as_ref().filter(|log| log.ended.is_none())
    {
        let lines = log.lines.as_deref().unwrap_or_default();
        let from = lines.len().saturating_sub(live::TAIL_LINES);
        shown.tail = lines.get(from..).unwrap_or_default().to_vec();
    }
    if shown.phases.is_empty() {
        let lines = [text_line("No phase yet.", Tone::Dim)];
        draw_lines(frame, main, &lines, ticket, pal);
        return;
    }
    // The first two lines are the identifier and the blank line under it.
    let mut rows = live::render(&shown, false, usize::from(main.width))
        .into_iter()
        .skip(2);
    let mut lines: Vec<Line> = Vec::new();
    for phase in &shown.phases {
        let Some(row) = rows.next() else {
            break;
        };
        let tone = match phase.state {
            live::PhaseState::Done { .. } | live::PhaseState::Settled => Tone::Green,
            live::PhaseState::Running { .. } => Tone::Yellow,
            live::PhaseState::Stopped { .. } => Tone::Red,
            live::PhaseState::Pending => Tone::Dim,
        };
        let mut chars = row.chars();
        let lead: String = chars.by_ref().take(2).collect();
        let glyph: String = chars.by_ref().take(1).collect();
        let rest: String = chars.collect();
        // A phase to come is dim as a whole.
        let rest_tone = if matches!(phase.state, live::PhaseState::Pending) {
            Tone::Dim
        } else {
            Tone::Fg
        };
        lines.push(vec![
            (lead, Tone::Fg, false),
            (glyph, tone, false),
            (rest, rest_tone, false),
        ]);
        if matches!(phase.state, live::PhaseState::Running { .. }) {
            for _ in 0..shown.tail.len() {
                if let Some(tail) = rows.next() {
                    lines.push(vec![(tail, Tone::Dim, false)]);
                }
            }
        }
    }
    draw_lines(frame, main, &lines, ticket, pal);
}

fn draw_session_log(
    frame: &mut Frame<'_>,
    main: Rect,
    ticket: &Ticket,
    body: &SessionBody,
    pal: Pal,
) {
    if let Some(problem) = &body.problem {
        put(
            frame,
            main,
            0,
            0,
            &clip(problem, usize::from(main.width)),
            pal.red(),
        );
        return;
    }
    match &body.lines {
        None => put(
            frame,
            main,
            0,
            0,
            &format!("{} has no log on this machine or in the store.", ticket.id),
            pal.dim(),
        ),
        Some(lines) if lines.is_empty() => put(frame, main, 0, 0, "The log is empty.", pal.dim()),
        Some(lines) => draw_log(frame, main, None, lines, ticket, pal),
    }
}

/// How many of an initiative's missions are done and how many it has.
fn progress(snapshot: &Snapshot, initiative: &str) -> (usize, usize) {
    let ids = initiative_missions(snapshot, initiative);
    let done = ids
        .iter()
        .filter(|id| {
            snapshot
                .missions
                .get(*id)
                .is_some_and(|mission| mission.state == MissionState::Done)
        })
        .count();
    (done, ids.len())
}

fn initiative_overview(snapshot: &Snapshot, ticket: &Ticket, width: u16, pal: Pal) -> Vec<Line> {
    let goal = snapshot
        .ledger
        .initiatives
        .iter()
        .find(|found| found.id.to_string() == ticket.id)
        .map_or(String::new(), |found| found.goal.clone());
    let (done, total) = progress(snapshot, &ticket.id);
    let tone = if done == total {
        Tone::Green
    } else {
        Tone::Accent
    };
    let mut lines = wrapped(&goal, width, Tone::Fg);
    lines.push(Vec::new());
    lines.push(heading("Progress"));
    lines.push(vec![
        (pal.bars(&bar(done, total)), tone, false),
        (
            format!("  {done} of {total} missions merged"),
            Tone::Dim,
            false,
        ),
    ]);
    lines
}

fn draw_initiative_missions(
    frame: &mut Frame<'_>,
    main: Rect,
    app: &App,
    ticket: &Ticket,
    pal: Pal,
) {
    let ids = initiative_missions(&app.snapshot, &ticket.id);
    if ids.is_empty() {
        put(
            frame,
            main,
            0,
            0,
            "No mission belongs to this initiative.",
            pal.dim(),
        );
        return;
    }
    for (i, id) in ids.iter().enumerate() {
        let Some(mission) = app.snapshot.missions.get(id) else {
            continue;
        };
        let Ok(y) = u16::try_from(i) else { break };
        let on = i == ticket.sel;
        if on {
            put(
                frame,
                main,
                0,
                y,
                &" ".repeat(usize::from(main.width)),
                pal.sel(),
            );
        }
        let sel = |style: Style| if on { pal.sel() } else { style };
        put(
            frame,
            main,
            1,
            y,
            pal.icon(mission_glyph(mission.state)),
            sel(pal.tone(mission_tone(mission.state))),
        );
        put(frame, main, 3, y, id, sel(pal.dim()));
        let state = mission.state.as_str();
        let state_x = main.width.saturating_sub(width_of(state) + 1);
        put(frame, main, state_x, y, state, sel(pal.faint()));
        put(
            frame,
            main,
            14,
            y,
            &clip(
                &mission.mission.title,
                usize::from(state_x.saturating_sub(15)),
            ),
            sel(pal.fg()),
        );
    }
}

/// The first seven characters of a commit.
fn short(head: &crate::state::Head) -> String {
    head.to_string().chars().take(7).collect()
}

/// The role that saved, as a word.
fn saved_by(save: &DriveSave) -> String {
    save.role
        .map_or_else(|| "-".to_owned(), |role| role.to_string())
}

/// A file's bytes as lines of text, or one line saying what it is when it is no text.
fn file_lines(bytes: &[u8]) -> Vec<String> {
    if bytes.contains(&0) {
        return vec![format!("Binary file, {} bytes.", bytes.len())];
    }
    let text = String::from_utf8_lossy(bytes);
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

/// The file tree of a drive, or one file of it, or what stands where they would be.
fn draw_browser(
    frame: &mut Frame<'_>,
    main: Rect,
    app: &App,
    ticket: &Ticket,
    drive: Option<DriveId>,
    pal: Pal,
) {
    let Some(id) = drive else {
        let text = match ticket.kind {
            Kind::Session => "This session has no drive.",
            Kind::Mission
            | Kind::Drive
            | Kind::Decision
            | Kind::Question
            | Kind::Initiative
            | Kind::Note
            | Kind::Other => "This mission has no drive.",
        };
        put(frame, main, 0, 0, text, pal.dim());
        return;
    };
    let Some(info) = app
        .snapshot
        .ledger
        .drives
        .iter()
        .find(|info| info.drive.id == id)
    else {
        put(
            frame,
            main,
            0,
            0,
            &format!("{id} cannot be read."),
            pal.dim(),
        );
        return;
    };
    if let Some(at) = info.drive.cleaned {
        let text = format!(
            "{id} was cleaned {}: its content is gone, and only its history is kept.",
            utc(at)
        );
        let lines = wrapped(&text, main.width, Tone::Dim);
        draw_lines(frame, main, &lines, ticket, pal);
        return;
    }
    let Some(body) = ticket.drive_body() else {
        return;
    };
    if let Some(problem) = &body.problem {
        put(
            frame,
            main,
            0,
            0,
            &clip(problem, usize::from(main.width)),
            pal.red(),
        );
        return;
    }
    if body.files.is_empty() {
        put(frame, main, 0, 0, "Empty drive.", pal.dim());
        return;
    }
    let by = body.saves.last().map_or_else(String::new, |save| {
        format!("saved at {} by {}", short(&save.head), saved_by(save))
    });
    if let Some(path) = &ticket.file {
        let bytes = body
            .files
            .iter()
            .find(|(name, _)| name == path)
            .map_or(&[][..], |(_, bytes)| bytes.as_slice());
        let mut lines = vec![
            vec![(path.clone(), Tone::Fg, true)],
            text_line(by, Tone::Faint),
            Vec::new(),
        ];
        lines.extend(file_lines(bytes).into_iter().enumerate().map(|(i, line)| {
            vec![
                (format!("{:>3}  ", i + 1), Tone::Faint, false),
                (line, Tone::Fg, false),
            ]
        }));
        draw_lines(frame, main, &lines, ticket, pal);
        return;
    }
    let files = body.files.len();
    let head = format!(
        "{id} · {files} file{} · {by}",
        if files == 1 { "" } else { "s" }
    );
    put(
        frame,
        main,
        0,
        0,
        &clip(&head, usize::from(main.width)),
        pal.faint(),
    );
    let nodes = ticket.nodes();
    let room = usize::from(main.height).saturating_sub(2);
    let first = (ticket.sel + 1).saturating_sub(room);
    for (i, node) in nodes.iter().skip(first).take(room).enumerate() {
        let Ok(y) = u16::try_from(i + 2) else { break };
        let on = first + i == ticket.sel;
        if on {
            put(
                frame,
                main,
                0,
                y,
                &" ".repeat(usize::from(main.width)),
                pal.sel(),
            );
        }
        let sel = |style: Style| if on { pal.sel() } else { style };
        let x = u16::try_from(1 + node.depth * 2).unwrap_or(1);
        let (glyph, name, style) = if node.dir {
            let glyph = if ticket.open.contains(&node.path) {
                pal.icon(Icon::DirOpen)
            } else {
                pal.icon(Icon::DirShut)
            };
            (glyph, format!("{}/", node.name), pal.bold())
        } else {
            (pal.icon(Icon::File), node.name.clone(), pal.fg())
        };
        put(frame, main, x, y, glyph, sel(pal.dim()));
        let room = usize::from(main.width.saturating_sub(x + 2));
        put(frame, main, x + 2, y, &clip(&name, room), sel(style));
    }
}

/// The saves of a drive, newest first, each with its commit, the role, its moment and its
/// message.
fn history_lines(body: &DriveBody, cleaned: bool, pal: Pal) -> Vec<Line> {
    if let Some(problem) = &body.problem {
        return vec![text_line(problem.clone(), Tone::Red)];
    }
    if body.saves.is_empty() {
        let text = if cleaned {
            "No save is kept: the content was deleted when the drive was cleaned."
        } else {
            "This drive was never saved."
        };
        return vec![text_line(text, Tone::Dim)];
    }
    body.saves
        .iter()
        .rev()
        .map(|save| {
            vec![
                (format!("{} ", pal.icon(Icon::Check)), Tone::Green, false),
                (short(&save.head), Tone::Dim, false),
                (format!("  {:<9}", saved_by(save)), Tone::Dim, false),
                (format!("{}  ", utc(save.at)), Tone::Faint, false),
                (save.message.clone(), Tone::Fg, false),
            ]
        })
        .collect()
}

fn question_lines(app: &App, ticket: &Ticket, width: u16, pal: Pal) -> Vec<Line> {
    let Some(question) = app
        .snapshot
        .ledger
        .questions
        .iter()
        .find(|question| question.id.to_string() == ticket.id)
    else {
        return Vec::new();
    };
    let mut lines = wrapped(&question.text, width, Tone::Fg);
    if !question.options.is_empty() {
        lines.push(Vec::new());
        lines.push(heading("Proposed answers"));
        for (i, option) in question.options.iter().enumerate() {
            lines.push(vec![
                (format!("{}  ", i + 1), Tone::Faint, false),
                (
                    clip(option, usize::from(width).saturating_sub(4)),
                    Tone::Dim,
                    false,
                ),
            ]);
        }
    }
    if let Body::Links(links) = &ticket.body {
        lines.extend(link_lines(ticket, links, width, pal));
    }
    lines.push(Vec::new());
    match &question.answer {
        Some(answer) => {
            lines.push(heading("Answer"));
            lines.extend(wrapped(&answer.text, width, Tone::Green));
            lines.push(text_line(utc(answer.at), Tone::Faint));
        }
        None => {
            // The line `a` opens: what is typed in it, or what it says to press.
            let typing = match &app.mode {
                Mode::Typing(typing) if typing.id == ticket.id => Some(typing),
                Mode::Typing(_) | Mode::Browse | Mode::Confirm(_) => None,
            };
            lines.push(match typing {
                Some(typing) => text_line(
                    format!("{}{}", typing.text, pal.icon(Icon::Caret)),
                    Tone::Fg,
                ),
                None => text_line(format!("Answer {}…   (a)", question.id), Tone::Faint),
            });
        }
    }
    lines
}

/// The Links section of a note or a question: each link on a line, the selected one marked.
/// The selection goes through the links that open a ticket.
fn link_lines(ticket: &Ticket, links: &[NoteLinkView], width: u16, pal: Pal) -> Vec<Line> {
    if links.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![Vec::new(), heading("Links")];
    let mut openable = 0;
    for link in links {
        let on = link.opens.is_some() && {
            openable += 1;
            openable - 1 == ticket.sel
        };
        let (mark, tone) = if on {
            (format!("{} ", pal.icon(Icon::Arrow)), Tone::Fg)
        } else {
            ("  ".to_owned(), Tone::Dim)
        };
        lines.push(vec![
            (mark, Tone::Accent, false),
            (
                clip(&link.text, usize::from(width).saturating_sub(2)),
                tone,
                on,
            ),
        ]);
    }
    lines
}

fn note_lines(ticket: &Ticket, view: &NoteView, width: u16, pal: Pal) -> Vec<Line> {
    let mut lines = wrapped(&view.body, width, Tone::Fg);
    lines.extend(link_lines(ticket, &view.links, width, pal));
    lines
}

/// The records an initiative gathers, one row each: the id, the type word, the status and
/// the title, the selected row highlighted. A link the ledger lacks is faint.
fn draw_gathers(frame: &mut Frame<'_>, main: Rect, app: &App, ticket: &Ticket, pal: Pal) {
    let ids = gathered(&app.snapshot, &ticket.id);
    if ids.is_empty() {
        put(
            frame,
            main,
            0,
            0,
            "This initiative gathers no note.",
            pal.dim(),
        );
        return;
    }
    let ledger = &app.snapshot.ledger;
    for (i, id) in ids.iter().enumerate() {
        let Ok(y) = u16::try_from(i) else { break };
        let on = i == ticket.sel;
        if on {
            put(
                frame,
                main,
                0,
                y,
                &" ".repeat(usize::from(main.width)),
                pal.sel(),
            );
        }
        let sel = |style: Style| if on { pal.sel() } else { style };
        // (type word, status, title) of the record, from the ledger.
        let found: Option<(String, String, String)> = ledger
            .notes
            .iter()
            .find(|note| note.id == *id)
            .map(|note| {
                (
                    note.word.to_owned(),
                    note.status.to_owned(),
                    note.title.clone(),
                )
            })
            .or_else(|| {
                ledger
                    .questions
                    .iter()
                    .find(|question| question.id.to_string() == *id)
                    .map(|question| {
                        let state = if question.answer.is_none() {
                            "open"
                        } else {
                            "answered"
                        };
                        (
                            "question".to_owned(),
                            state.to_owned(),
                            question.first_line().to_owned(),
                        )
                    })
            });
        match found {
            Some((word, status, title)) => {
                put(frame, main, 1, y, id, sel(pal.fg()));
                put(frame, main, 11, y, &word, sel(pal.dim()));
                put(frame, main, 21, y, &status, sel(pal.faint()));
                put(
                    frame,
                    main,
                    32,
                    y,
                    &clip(&title, usize::from(main.width.saturating_sub(33))),
                    sel(pal.fg()),
                );
            }
            None => put(
                frame,
                main,
                1,
                y,
                &format!("{id}  not in the store"),
                sel(pal.faint()),
            ),
        }
    }
}

/// The Decision tab: what is decided, what it gains and risks, its size and when it would
/// be wrong, before the prose (DEC-0068).
fn decision_lines(decision: &Decision, width: u16) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut section = |title: &str, text: &str| {
        if !lines.is_empty() {
            lines.push(Vec::new());
        }
        lines.push(heading(title));
        lines.extend(wrapped(text, width, Tone::Fg));
    };
    if let Some(template) = &decision.template {
        section("Decided", &template.decided);
        section("Gain", &template.gain);
        section("Risk", &template.risk);
        let size = if template.size_means.is_empty() {
            template.size.as_str().to_owned()
        } else {
            format!("{}  {}", template.size.as_str(), template.size_means)
        };
        section("Size", &size);
        section("Review if", &template.review_if);
        section("From", &template.from);
    }
    if let Some(record) = decision.authorizes {
        section("Authorizes", &record.entity().to_string());
    }
    if let Some(reason) = &decision.returned {
        section("Returned to draft", reason);
    }
    let body = decision.body.trim();
    if body.is_empty() && decision.template.is_none() {
        lines.push(text_line("No text.", Tone::Dim));
    } else if !body.is_empty() {
        section("Text", &decision.body);
    }
    lines
}

/// The Delta tab: the drafts of the decision grouped by the page of the Product they land
/// on, each with its mark and the version it was written on.
fn delta_lines(decision: &Decision, product: Option<&Product>, width: u16) -> Vec<Line> {
    if decision.delta.is_empty() {
        return vec![text_line("No delta.", Tone::Dim)];
    }
    let page_of = |id: EntryId| match id {
        EntryId::Identity => 0,
        EntryId::Term(_) => 1,
        EntryId::Feature(_) => 2,
    };
    let name_of = |id: EntryId| match id {
        EntryId::Identity => String::new(),
        EntryId::Term(_) => product
            .and_then(|product| product.term(id))
            .map(|entry| entry.content.name.clone())
            .unwrap_or_default(),
        EntryId::Feature(_) => product
            .and_then(|product| product.feature(id))
            .map(|entry| entry.content.name.clone())
            .unwrap_or_default(),
    };
    let mut lines = Vec::new();
    for (page, title) in ["Identity", "Glossary", "Features"].into_iter().enumerate() {
        let mut group = Vec::new();
        for draft in &decision.delta {
            let (mark, tone, id, name, on) = match draft {
                Draft::Add { content, .. } => {
                    let id = content.id();
                    let name = match content {
                        Content::Identity(_) => String::new(),
                        Content::Term(term) => term.name.clone(),
                        Content::Feature(feature) => feature.name.clone(),
                    };
                    ("+", Tone::Green, id, name, None)
                }
                Draft::Change {
                    id,
                    based_on,
                    content,
                    ..
                } => {
                    let name = match content {
                        Content::Identity(_) => String::new(),
                        Content::Term(term) => term.name.clone(),
                        Content::Feature(feature) => feature.name.clone(),
                    };
                    ("~", Tone::Accent, *id, name, Some(*based_on))
                }
                Draft::End { id, based_on } => ("-", Tone::Red, *id, name_of(*id), Some(*based_on)),
            };
            if page_of(id) != page {
                continue;
            }
            let mut text = format!("{mark} {id}");
            if !name.is_empty() {
                text.push(' ');
                text.push_str(&name);
            }
            if let Some(version) = on {
                text.push_str(&format!("  (on v{version})"));
            }
            group.push(vec![(clip(&text, usize::from(width)), tone, false)]);
        }
        if group.is_empty() {
            continue;
        }
        if !lines.is_empty() {
            lines.push(Vec::new());
        }
        lines.push(heading(title));
        lines.extend(group);
    }
    lines
}

fn draw_body(frame: &mut Frame<'_>, main: Rect, app: &App, ticket: &Ticket, head: &Head, pal: Pal) {
    if head.gone {
        put(
            frame,
            main,
            0,
            0,
            "This record is no longer in the store.",
            pal.dim(),
        );
        return;
    }
    let snapshot = &app.snapshot;
    match (&ticket.body, ticket.kind, ticket.tab_name()) {
        (Body::Text(text), _, _) => {
            let lines = wrapped(text, main.width, Tone::Fg);
            draw_lines(frame, main, &lines, ticket, pal);
        }
        (Body::Mission(body), Kind::Mission, tab) => {
            let Some(mission) = snapshot.missions.get(&ticket.id) else {
                return;
            };
            match tab {
                "Overview" => {
                    draw_lines(
                        frame,
                        main,
                        &overview_lines(mission, body, main.width, pal),
                        ticket,
                        pal,
                    );
                }
                "Activity" => {
                    draw_lines(
                        frame,
                        main,
                        &activity_lines(body, main.width, pal),
                        ticket,
                        pal,
                    );
                }
                "Sessions" => draw_sessions(frame, main, app, ticket, pal),
                "Live" => draw_live(frame, main, app, ticket, body, pal),
                "Phases" => draw_phases(frame, main, app, ticket, body, pal),
                "Drive" => {
                    let drive = snapshot
                        .missions
                        .get(&ticket.id)
                        .and_then(|found| found.mission.drive);
                    draw_browser(frame, main, app, ticket, drive, pal);
                }
                _ => {}
            }
        }
        (Body::Drive(body), Kind::Drive, "History") => {
            let cleaned =
                snapshot.ledger.drives.iter().any(|info| {
                    info.drive.id.to_string() == ticket.id && info.drive.cleaned.is_some()
                });
            draw_lines(frame, main, &history_lines(body, cleaned, pal), ticket, pal);
        }
        (Body::Drive(_), Kind::Drive, _) => {
            draw_browser(frame, main, app, ticket, ticket.id.parse().ok(), pal);
        }
        (Body::Note(view), Kind::Note, _) => {
            draw_lines(
                frame,
                main,
                &note_lines(ticket, view, main.width, pal),
                ticket,
                pal,
            );
        }
        (_, Kind::Decision, tab) => {
            let Some(decision) = snapshot
                .ledger
                .decisions
                .iter()
                .find(|decision| decision.id.to_string() == ticket.id)
            else {
                return;
            };
            let lines = if tab == "Delta" {
                delta_lines(decision, snapshot.ledger.product.as_ref(), main.width)
            } else {
                decision_lines(decision, main.width)
            };
            draw_lines(frame, main, &lines, ticket, pal);
        }
        (_, Kind::Question, _) => {
            draw_lines(
                frame,
                main,
                &question_lines(app, ticket, main.width, pal),
                ticket,
                pal,
            );
        }
        (Body::Session(_), Kind::Session, "Drive") => {
            draw_browser(
                frame,
                main,
                app,
                ticket,
                session_drive(snapshot, &ticket.id),
                pal,
            );
        }
        (Body::Session(body), Kind::Session, _) => {
            draw_session_log(frame, main, ticket, body, pal);
        }
        (_, Kind::Initiative, "Overview") => {
            let lines = initiative_overview(snapshot, ticket, main.width, pal);
            draw_lines(frame, main, &lines, ticket, pal);
        }
        (_, Kind::Initiative, "Gathers") => draw_gathers(frame, main, app, ticket, pal),
        (_, Kind::Initiative, _) => draw_initiative_missions(frame, main, app, ticket, pal),
        // The other kinds have their tabs drawn by the drive and record tickets.
        (_, _, _) => {}
    }
}

/// The keys of the open ticket, after the acts of its record: tabs, moving, leaving.
pub(super) fn keys_of_ticket(
    app: &App,
    ticket: &Ticket,
    quit: &'static str,
) -> Vec<(&'static str, &'static str)> {
    let mut keys = Vec::new();
    if ticket.tabs().len() > 1 {
        keys.push(("Tab", "next tab"));
    }
    if ticket.selects() {
        keys.push(("↑↓", "select"));
        keys.push((
            "⏎",
            if ticket.browses() {
                "open / fold"
            } else {
                "open"
            },
        ));
    } else {
        keys.push(("↑↓", "scroll"));
        // A session's log selects nothing: Enter goes to its mission, when it has one.
        if ticket.kind == Kind::Session && !ticket.picks(&app.snapshot).is_empty() {
            keys.push(("⏎", "mission"));
        }
    }
    let leave = if ticket.file.is_some() {
        "tree"
    } else if app.tickets.len() > 1 {
        "back"
    } else {
        "close"
    };
    keys.push(("Esc", leave));
    keys.push(("r", "read now"));
    keys.push(("q", quit));
    keys
}
