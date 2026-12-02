//! Draws a ticket of DEC-0060: a large card over the dimmed page, with a breadcrumb, the
//! record's title, tabs, and a card of its properties on the right.

use minifactory_model::{MissionSnapshot, MissionState, Question, Session, Timestamp};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use super::app::App;
use super::draw::{
    Pal, Tone, boxed, capitalised, clip, decision_tone, initiative_tone, keys_of, mission_tone,
    put, put_hints, session_tone, width_of,
};
use super::ledger::initiative_glyph;
use super::model::{Snapshot, how_text, span};
use super::pages::{mission_glyph, session_column};
use super::ticket::{Body, Kind, Ticket};
use crate::read::missions_of;
use crate::time::utc;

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
pub(super) struct Prop {
    glyph: String,
    glyph_tone: Tone,
    text: String,
    text_tone: Tone,
}

fn prop(glyph: &str, glyph_tone: Tone, text: impl Into<String>) -> Prop {
    Prop {
        glyph: glyph.to_owned(),
        glyph_tone,
        text: text.into(),
        text_tone: Tone::Fg,
    }
}

/// What the header of a ticket says about its record.
struct Head {
    glyph: &'static str,
    tone: Tone,
    title: String,
    props: Vec<Prop>,
    /// The record is no longer in the snapshot.
    gone: bool,
}

fn gone(ticket: &Ticket) -> Head {
    Head {
        glyph: "·",
        tone: Tone::Faint,
        title: ticket.id.clone(),
        props: Vec::new(),
        gone: true,
    }
}

fn mission_props(snapshot: &Snapshot, mission: &MissionSnapshot) -> Vec<Prop> {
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
    vec![
        prop(
            mission_glyph(mission.state),
            mission_tone(mission.state),
            mission.state.as_str(),
        ),
        prop(
            "≡",
            Tone::Dim,
            word(definition.lane.map(|lane| format!("{lane} lane"))),
        ),
        prop(
            if bars.is_empty() { "▯▯▯" } else { &bars },
            Tone::Dim,
            word(
                definition
                    .difficulty
                    .map(|difficulty| difficulty.to_string()),
            ),
        ),
        prop(
            "◎",
            Tone::Violet,
            word(definition.model.as_ref().map(ToString::to_string)),
        ),
        prop("·", Tone::Violet, round),
        prop("▲", Tone::Dim, word(initiative)),
        prop("·", Tone::Dim, format!("minifactory/{}", definition.id)),
        prop(
            "▣",
            Tone::Dim,
            word(definition.drive.map(|drive| drive.to_string())),
        ),
    ]
}

fn session_props(session: &Session, now: Timestamp) -> Vec<Prop> {
    let state = session.state(now);
    let at = now.as_unix_seconds();
    let ended = session.end.map_or(at, |end| end.at().as_unix_seconds());
    let (glyph, tone) = session_glyph(session, now);
    let mut props = vec![
        prop(glyph, tone, state.as_str()),
        prop("▸", Tone::Dim, session.role.to_string()),
        prop("◍", Tone::Dim, session.mission.to_string()),
        prop("·", Tone::Dim, session.host.clone()),
        prop("·", Tone::Dim, utc(session.started_at)),
        prop(
            "·",
            Tone::Dim,
            span(ended.saturating_sub(session.started_at.as_unix_seconds())),
        ),
    ];
    // How it ended, only once it did.
    if session.end.is_some() {
        props.push(prop("·", Tone::Dim, how_text(session, state)));
    }
    props
}

/// The glyph of a session's column and its tone.
fn session_glyph(session: &Session, now: Timestamp) -> (&'static str, Tone) {
    let column = session_column(session, now);
    (column.glyph(), session_tone(column))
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
                glyph: mission_glyph(mission.state),
                tone: mission_tone(mission.state),
                title: mission.mission.title.clone(),
                props: mission_props(snapshot, mission),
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
                        .get(&session.mission.to_string())
                        .map_or(String::new(), |found| found.mission.title.clone());
                    Head {
                        glyph,
                        tone,
                        title: format!("{} of {mission}", capitalised(&session.role.to_string())),
                        props: session_props(session, now),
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
                    Head {
                        glyph: "▣",
                        tone,
                        title: drive.name.clone(),
                        props: vec![
                            prop("▣", tone, if cleaned { "cleaned" } else { "active" }),
                            prop(
                                "·",
                                if drive.scope.as_str() == "project" {
                                    Tone::Violet
                                } else {
                                    Tone::Dim
                                },
                                format!("{} scope", drive.scope),
                            ),
                            prop("·", Tone::Dim, format!("{} lifetime", drive.lifetime)),
                            prop("·", Tone::Dim, format!("{} layout", drive.layout)),
                        ],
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
                        glyph: "◇",
                        tone,
                        title: decision.title.clone(),
                        props: vec![prop("◇", tone, decision.status.as_str())],
                        gone: false,
                    }
                },
            ),
        Kind::Question => ledger
            .questions
            .iter()
            .find(|question| question.id.to_string() == id)
            .map_or_else(
                || gone(ticket),
                |question| question_head(snapshot, question, now),
            ),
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
                                .any(|session| session.mission == mission.mission.id)
                        })
                        .count();
                    let mut props = vec![
                        prop(
                            initiative_glyph(initiative.status),
                            tone,
                            initiative.status.as_str(),
                        ),
                        prop(
                            "✓",
                            Tone::Green,
                            format!("{done}/{} merged", missions.len()),
                        ),
                        prop("◍", Tone::Yellow, format!("{running} running")),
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
                            ..prop("◆", Tone::Accent, format!("{asked} need you"))
                        });
                    }
                    Head {
                        glyph: initiative_glyph(initiative.status),
                        tone,
                        title: initiative.title.clone(),
                        props,
                        gone: false,
                    }
                },
            ),
        Kind::Note => ledger.notes.iter().find(|note| note.id == id).map_or_else(
            || gone(ticket),
            |note| Head {
                glyph: "✎",
                tone: if note.live { Tone::Fg } else { Tone::Dim },
                title: note.title.clone(),
                props: vec![
                    prop("✎", Tone::Dim, note.word),
                    prop("·", Tone::Dim, note.status),
                    prop("·", Tone::Dim, format!("{} scope", note.scope)),
                    prop("·", Tone::Dim, utc(note.written_at)),
                ],
                gone: false,
            },
        ),
        Kind::Other => Head {
            glyph: "·",
            tone: Tone::Dim,
            title: ticket.id.clone(),
            props: Vec::new(),
            gone: false,
        },
    }
}

fn question_head(snapshot: &Snapshot, question: &Question, now: Timestamp) -> Head {
    let open = question.answer.is_none();
    let (glyph, tone) = if open {
        ("◆", Tone::Accent)
    } else {
        ("✓", Tone::Green)
    };
    let mut props = vec![prop(glyph, tone, if open { "open" } else { "answered" })];
    if question.blocking {
        props.push(prop("·", Tone::Accent, "blocking"));
    }
    props.push(prop(
        "·",
        Tone::Dim,
        crate::note::scope_text(question.scope()),
    ));
    props.push(prop(
        "▸",
        Tone::Dim,
        format!("asked by the {}", question.role),
    ));
    if let Some(session) = question.session {
        props.push(prop("·", Tone::Dim, session.to_string()));
    }
    props.push(prop(
        "·",
        Tone::Dim,
        format!(
            "{} ago",
            span(
                now.as_unix_seconds()
                    .saturating_sub(question.asked_at.as_unix_seconds())
            )
        ),
    ));
    let _ = snapshot;
    Head {
        glyph,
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

/// The card of properties: its glyphs, then the text of every row from one column.
fn draw_props(frame: &mut Frame<'_>, rect: Rect, props: &[Prop], pal: Pal) {
    if props.is_empty() || rect.width < 12 {
        return;
    }
    let height = u16::try_from(props.len() + 2).unwrap_or(u16::MAX);
    let rect = Rect {
        height: height.min(rect.height),
        ..rect
    };
    if rect.height < 3 {
        return;
    }
    boxed(frame, rect, pal.faint(), Some("Properties"));
    let gw = props
        .iter()
        .map(|prop| width_of(&prop.glyph))
        .max()
        .unwrap_or(1)
        + 2;
    let room = usize::from(rect.width.saturating_sub(gw + 4));
    for (i, row) in props.iter().enumerate() {
        let Ok(y) = u16::try_from(i + 1) else { break };
        if y + 1 >= rect.height {
            break;
        }
        put(frame, rect, 2, y, &row.glyph, pal.tone(row.glyph_tone));
        put(
            frame,
            rect,
            2 + gw,
            y,
            &clip(&row.text, room),
            pal.tone(row.text_tone),
        );
    }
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
    boxed(frame, card, pal.accent(), None);
    // The rule under the breadcrumb joins the card's two sides.
    let rule = format!(
        "├{}┤",
        "─".repeat(usize::from(card.width.saturating_sub(2)))
    );
    put(frame, card, 0, 2, &rule, pal.accent());
    let inner = Rect::new(
        card.x + 2,
        card.y + 1,
        card.width.saturating_sub(4),
        card.height.saturating_sub(2),
    );
    let head = head_of(app, ticket);
    draw_crumb(frame, inner, app, ticket, &head, pal);
    put(frame, inner, 0, 3, head.glyph, pal.tone(head.tone));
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
    draw_props(frame, props, &head.props, pal);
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
        (" › ".to_owned(), pal.faint()),
        (ticket.kind.page().to_owned(), pal.dim()),
        (" › ".to_owned(), pal.faint()),
    ] {
        put(frame, inner, x, 0, &text, style);
        x += width_of(&text);
    }
    put(frame, inner, x, 0, head.glyph, pal.tone(head.tone));
    let label = format!("{}  {}", ticket.id, head.title);
    let room = usize::from(leave_x.saturating_sub(x + 4));
    put(frame, inner, x + 2, 0, &clip(&label, room), pal.fg());
    put(frame, inner, leave_x, 0, leave, pal.faint());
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
    if let Body::Text(text) = &ticket.body {
        for (i, line) in wrap(text, usize::from(main.width))
            .iter()
            .skip(ticket.scroll)
            .take(usize::from(main.height))
            .enumerate()
        {
            put(
                frame,
                main,
                0,
                u16::try_from(i).unwrap_or(0),
                line,
                pal.fg(),
            );
        }
    }
    let _ = app;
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
    keys.push(("↑↓", "move"));
    keys.push((
        "Esc",
        if app.tickets.len() > 1 {
            "back"
        } else {
            "close"
        },
    ));
    keys.push(("r", "read now"));
    keys.push(("q", quit));
    keys
}
