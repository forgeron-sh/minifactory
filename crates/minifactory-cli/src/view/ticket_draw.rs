//! Draws a ticket of DEC-0060: a large card over the dimmed page, with a breadcrumb, the
//! record's title, tabs, and a card of its properties on the right.

use minifactory_model::{MissionSnapshot, MissionState, Question, Session, Timestamp};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

use super::app::App;
use super::draw::{
    Pal, Tone, boxed, capitalised, clip, decision_tone, initiative_tone, keys_of, mission_tone,
    put, put_hints, session_tone, width_of,
};
use super::ledger::{bar, initiative_glyph};
use super::model::{Snapshot, how_text, span};
use super::pages::{SessionColumn, mission_glyph, session_column};
use super::ticket::{
    Body, Checked, Kind, MissionBody, SessionBody, Ticket, initiative_missions, mission_sessions,
};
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
fn checked_line(item: &Checked, width: u16) -> Line {
    let (mark, mark_tone, title_tone) = if item.done {
        ("☑", Tone::Green, Tone::Dim)
    } else {
        ("☐", Tone::Dim, Tone::Fg)
    };
    let room = usize::from(width).saturating_sub(item.id.chars().count() + 4);
    vec![
        (format!("{mark} "), mark_tone, false),
        (clip(&item.title, room), title_tone, false),
        (format!(" {}", item.id), Tone::Faint, false),
    ]
}

fn overview_lines(mission: &MissionSnapshot, body: &MissionBody, width: u16) -> Vec<Line> {
    let mut lines = wrapped(&mission.mission.body, width, Tone::Fg);
    lines.push(Vec::new());
    lines.push(heading("Done when"));
    lines.extend(body.milestones.iter().map(|item| checked_line(item, width)));
    for round in &body.rounds {
        lines.push(Vec::new());
        lines.push(heading(&round.name));
        lines.extend(round.items.iter().map(|item| checked_line(item, width)));
    }
    if let Some(problem) = &body.problem {
        lines.push(Vec::new());
        lines.push(text_line(problem.clone(), Tone::Red));
    }
    lines
}

fn activity_lines(body: &MissionBody) -> Vec<Line> {
    if body.events.is_empty() {
        return vec![text_line(
            body.problem
                .clone()
                .unwrap_or_else(|| "No events.".to_owned()),
            Tone::Dim,
        )];
    }
    body.events
        .iter()
        .map(|event| {
            vec![
                ("◦ ".to_owned(), Tone::Faint, false),
                (format!("{:<22}", event.name), Tone::Fg, false),
                (format!("{:<10}", event.actor), Tone::Dim, false),
                (utc(event.at), Tone::Faint, false),
                (format!("  {}", event.head), Tone::Faint, false),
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
        let y = u16::try_from(i + usize::from(top)).unwrap_or(u16::MAX);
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
        put(frame, main, x, 0, column.glyph(), pal.tone(tone));
        put(frame, main, x + 2, 0, column.title(), pal.dim());
        put(
            frame,
            main,
            x + 3 + width_of(column.title()),
            0,
            &cards.len().to_string(),
            pal.faint(),
        );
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
            put(frame, main, x, y, column.glyph(), sel(pal.tone(tone)));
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
        ("◍ ".to_owned(), Tone::Yellow, false),
        (format!("{}{facts}", live.session), Tone::Dim, false),
    ];
    draw_log(frame, main, Some(header), &live.lines, ticket, pal);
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

fn initiative_overview(snapshot: &Snapshot, ticket: &Ticket, width: u16) -> Vec<Line> {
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
        (bar(done, total), tone, false),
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
            mission_glyph(mission.state),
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
                        &overview_lines(mission, body, main.width),
                        ticket,
                        pal,
                    );
                }
                "Activity" => draw_lines(frame, main, &activity_lines(body), ticket, pal),
                "Sessions" => draw_sessions(frame, main, app, ticket, pal),
                "Live" => draw_live(frame, main, app, ticket, body, pal),
                // The tree of the mission's drive comes with the drive tickets.
                _ => {}
            }
        }
        (Body::Session(body), Kind::Session, _) => {
            draw_session_log(frame, main, ticket, body, pal);
        }
        (_, Kind::Initiative, "Overview") => {
            let lines = initiative_overview(snapshot, ticket, main.width);
            draw_lines(frame, main, &lines, ticket, pal);
        }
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
        keys.push(("⏎", "open"));
    } else {
        keys.push(("↑↓", "scroll"));
    }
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
