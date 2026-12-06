//! The Checks page and a run opened over it (DEC-0078), drawn with the parts of DEC-0081:
//! rows like every list, a graph of stages in columns, and the logs and the workflow in
//! one frame each.

use minifactory_model::{LogWindow, RunState, is_failing};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::app::App;
use super::blocks::framed;
use super::checks::{self, Loaded, RunView};
use super::draw::{ListRow, Pal, Tone, boxed, clip, draw_list, put, topbar, width_of};
use super::icons::Icon;
use super::ticket_draw::card_of;

const fn tone_of(state: RunState) -> Tone {
    match state {
        RunState::Pending => Tone::Yellow,
        RunState::Passed => Tone::Green,
        RunState::Failed => Tone::Red,
    }
}

const fn icon_of(state: RunState) -> Icon {
    match state {
        RunState::Pending => Icon::Running,
        RunState::Passed => Icon::Check,
        RunState::Failed => Icon::Fail,
    }
}

fn strip_of(strip: &[RunState], pal: Pal) -> String {
    strip
        .iter()
        .map(|state| pal.icon(icon_of(*state)))
        .collect()
}

pub(super) fn draw_checks(frame: &mut Frame<'_>, win: Rect, app: &App, pal: Pal) {
    topbar(frame, win, "Checks", None, pal);
    let rows: Vec<ListRow> = checks::rows(&app.snapshot)
        .into_iter()
        .map(|row| {
            let mut pills = vec![(
                Icon::Dot.into(),
                tone_of(row.state),
                strip_of(&row.strip, pal),
            )];
            pills.push((Icon::Dot.into(), Tone::Dim, row.led.clone()));
            if !row.change.is_empty() {
                pills.push((Icon::Branch.into(), Tone::Violet, row.change.clone()));
            }
            ListRow {
                glyph: icon_of(row.state).into(),
                glyph_tone: tone_of(row.state),
                id: row.id,
                title: format!("{} {}", row.mission, row.title),
                pills,
                age: row.age,
            }
        })
        .collect();
    draw_list(frame, win, app, &rows, pal);
}

/// The run over the page, in the card a ticket has.
pub(super) fn draw_run(frame: &mut Frame<'_>, area: Rect, run: &RunView, pal: Pal) {
    let card = card_of(area);
    let title = format!("Run #{} · {}", run.record.run.run, run.record.mission);
    boxed(frame, card, pal, pal.accent(), Some(&title));
    let inner = Rect::new(
        card.x + 2,
        card.y + 1,
        card.width.saturating_sub(4),
        card.height.saturating_sub(2),
    );
    let state = run.record.state();
    put(
        frame,
        inner,
        0,
        1,
        pal.icon(icon_of(state)),
        pal.tone(tone_of(state)),
    );
    put(
        frame,
        inner,
        2,
        1,
        &clip(
            &format!("{}  {}", state, run.title),
            usize::from(inner.width.saturating_sub(2)),
        ),
        pal.bold(),
    );
    let facts = format!(
        "{} · head {} · {}",
        run.record.mission,
        run.record.run.head.0.chars().take(7).collect::<String>(),
        checks::led_text(&run.record)
    );
    put(
        frame,
        inner,
        2,
        2,
        &clip(&facts, usize::from(inner.width.saturating_sub(2))),
        pal.dim(),
    );
    let mut x = 0;
    for (at, name) in run.tabs().iter().enumerate() {
        let text = format!(" {name} ");
        let style = if at == run.tab {
            pal.sel().add_modifier(Modifier::BOLD)
        } else {
            pal.dim()
        };
        put(frame, inner, x, 4, &text, style);
        x += width_of(&text) + 1;
    }
    let keys = if run.record.state() == RunState::Failed {
        "tab · r rerun failed jobs · esc close"
    } else {
        "tab · r read now · esc close"
    };
    put(frame, inner, x + 1, 4, keys, pal.faint());
    let body = Rect::new(
        inner.x,
        inner.y + 6,
        inner.width,
        inner.height.saturating_sub(6),
    );
    match run.tab_name() {
        "Graph" => draw_graph(frame, body, run, pal),
        "Logs" => draw_logs(frame, body, run, pal),
        "Sent back" => draw_sent_back(frame, body, run, pal),
        _ => draw_workflow(frame, body, run, pal),
    }
}

const BOX_WIDTH: u16 = 26;
const GAP: u16 = 5;
const BOX_HEIGHT: u16 = 3;

fn draw_graph(frame: &mut Frame<'_>, body: Rect, run: &RunView, pal: Pal) {
    let graph = match run.graph() {
        Ok(graph) => graph,
        Err(why) => {
            put(
                frame,
                body,
                0,
                0,
                &clip(&why, usize::from(body.width)),
                pal.dim(),
            );
            return;
        }
    };
    let origin = |stage: usize, row: usize| -> (u16, u16) {
        (
            u16::try_from(stage)
                .unwrap_or(0)
                .saturating_mul(BOX_WIDTH + GAP),
            u16::try_from(row)
                .unwrap_or(0)
                .saturating_mul(BOX_HEIGHT + 1),
        )
    };
    for line in &graph.lines {
        let (fx, fy) = origin(line.from.stage, line.from.row);
        let (tx, ty) = origin(line.to.stage, line.to.row);
        let (start, end) = (fx.saturating_add(BOX_WIDTH), tx);
        let (from_y, to_y) = (fy.saturating_add(1), ty.saturating_add(1));
        let bend = start.saturating_add(GAP / 2);
        for x in start..bend {
            put(frame, body, x, from_y, pal.icon(Icon::H), pal.faint());
        }
        for y in from_y.min(to_y)..=from_y.max(to_y) {
            put(frame, body, bend, y, pal.icon(Icon::V), pal.faint());
        }
        for x in bend..end.saturating_sub(1) {
            put(frame, body, x, to_y, pal.icon(Icon::H), pal.faint());
        }
        put(
            frame,
            body,
            end.saturating_sub(1),
            to_y,
            pal.icon(Icon::Arrow),
            pal.faint(),
        );
    }
    for (stage, nodes) in graph.stages.iter().enumerate() {
        for (row, node) in nodes.iter().enumerate() {
            let (x, y) = origin(stage, row);
            let state = run.state_of(&node.label);
            let (glyph, tone) = match (node.greyed, state) {
                (true, _) | (false, None) => (Icon::Dot, Tone::Faint),
                (false, Some(state)) => (icon_of(state), tone_of(state)),
            };
            let inner = usize::from(BOX_WIDTH.saturating_sub(4));
            put(frame, body, x, y, pal.icon(glyph), pal.tone(tone));
            put(
                frame,
                body,
                x + 2,
                y,
                &clip(&node.label, inner),
                if node.greyed { pal.faint() } else { pal.fg() },
            );
            // A skipped job says why; a failed one says what failed first.
            let note = if node.greyed {
                node.condition
                    .as_ref()
                    .map(|condition| format!("if {condition}"))
            } else if state == Some(RunState::Failed) {
                run.failing_line(&node.label)
            } else {
                None
            };
            if let Some(note) = note {
                let style = if node.greyed { pal.faint() } else { pal.red() };
                put(frame, body, x + 2, y + 1, &clip(&note, inner), style);
            }
        }
    }
}

fn draw_logs(frame: &mut Frame<'_>, body: Rect, run: &RunView, pal: Pal) {
    let side: u16 = 24.min(body.width / 3);
    let Some(name) = run.job_name().map(str::to_owned) else {
        put(frame, body, 0, 0, "This run has no jobs.", pal.dim());
        return;
    };
    let window = match run.logs.get(&name) {
        Some(Loaded::Ready(window)) => Some(window),
        Some(Loaded::Waiting) | Some(Loaded::Failed(_)) | None => None,
    };
    let state = run.state_of(&name).unwrap_or(RunState::Pending);
    let bottom = window.map_or_else(String::new, |window| {
        format!("{} lines · {state}", window.total)
    });
    let inner = framed(frame, body, "Jobs", &bottom, Some(side + 1), pal);
    put(
        frame,
        body,
        side + 3,
        0,
        &format!(
            " {} ",
            clip(&name, usize::from(body.width.saturating_sub(side + 8)))
        ),
        pal.dim(),
    );
    for (at, job) in run.record.run.jobs.iter().enumerate() {
        let y = u16::try_from(at).unwrap_or(0);
        if y >= inner.height {
            break;
        }
        let on = at == run.job;
        let style = if on { pal.sel() } else { pal.fg() };
        put(
            frame,
            inner,
            0,
            y,
            pal.icon(icon_of(job.state)),
            pal.tone(tone_of(job.state)),
        );
        put(
            frame,
            inner,
            2,
            y,
            &clip(&job.name, usize::from(side.saturating_sub(3))),
            style,
        );
    }
    let text = Rect::new(
        inner.x + side + 1,
        inner.y,
        inner.width.saturating_sub(side + 1),
        inner.height,
    );
    match run.logs.get(&name) {
        Some(Loaded::Ready(window)) => draw_window(frame, text, window, run.from_end, pal),
        Some(Loaded::Failed(why)) => {
            put(
                frame,
                text,
                1,
                0,
                &clip(why, usize::from(text.width)),
                pal.red(),
            );
        }
        Some(Loaded::Waiting) | None => put(frame, text, 1, 0, "reading the log", pal.dim()),
    }
}

/// The lines of a window that fit, from `from_end` lines above its last one.
fn draw_window(frame: &mut Frame<'_>, area: Rect, window: &LogWindow, from_end: usize, pal: Pal) {
    let room = usize::from(area.height);
    let last = window.lines.len().saturating_sub(from_end);
    let first = last.saturating_sub(room);
    for (at, line) in window
        .lines
        .iter()
        .skip(first)
        .take(last - first)
        .enumerate()
    {
        let style = if is_failing(line) {
            pal.red()
        } else {
            pal.fg()
        };
        put(
            frame,
            area,
            1,
            u16::try_from(at).unwrap_or(0),
            &clip(line, usize::from(area.width.saturating_sub(1))),
            style,
        );
    }
}

fn draw_sent_back(frame: &mut Frame<'_>, body: Rect, run: &RunView, pal: Pal) {
    let minifactory_model::Led::SentBack(fixes) = &run.record.led else {
        return;
    };
    put(
        frame,
        body,
        0,
        0,
        "The work went back to the coder, as",
        pal.dim(),
    );
    for (at, fix) in fixes.iter().enumerate() {
        put(
            frame,
            body,
            2,
            u16::try_from(at).unwrap_or(0) + 1,
            &fix.to_string(),
            pal.fg(),
        );
    }
    let mut y = u16::try_from(fixes.len()).unwrap_or(0) + 2;
    for job in run
        .record
        .run
        .jobs
        .iter()
        .filter(|job| job.state == RunState::Failed)
    {
        put(
            frame,
            body,
            0,
            y,
            &format!("{} failed:", job.name),
            pal.red(),
        );
        y += 1;
        if let Some(Loaded::Ready(window)) = run.logs.get(&job.name) {
            for line in window.lines.iter().rev().take(10).rev() {
                put(
                    frame,
                    body,
                    2,
                    y,
                    &clip(line, usize::from(body.width.saturating_sub(2))),
                    pal.dim(),
                );
                y += 1;
            }
        }
    }
}

fn draw_workflow(frame: &mut Frame<'_>, body: Rect, run: &RunView, pal: Pal) {
    match &run.workflow {
        Loaded::Ready(file) => {
            let lines = file.text.lines().count();
            let inner = framed(
                frame,
                body,
                &file.path,
                &format!("{lines} lines"),
                None,
                pal,
            );
            for (at, line) in file
                .text
                .lines()
                .take(usize::from(inner.height))
                .enumerate()
            {
                put(
                    frame,
                    inner,
                    1,
                    u16::try_from(at).unwrap_or(0),
                    &clip(line, usize::from(inner.width.saturating_sub(1))),
                    pal.fg(),
                );
            }
        }
        Loaded::Failed(why) => put(
            frame,
            body,
            0,
            0,
            &clip(why, usize::from(body.width)),
            pal.red(),
        ),
        Loaded::Waiting => put(frame, body, 0, 0, "reading the workflow", pal.dim()),
    }
}
