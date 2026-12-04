//! MIS-0102 milestone 1: the ticket's frame drawn on ratatui's test backend.

use minifactory_model::{Difficulty, Lane, Mission, MissionSnapshot, ModelName};
use minifactory_store::Record;
use ratatui::style::{Color, Modifier};

use super::ledger_tests::ledger;
use super::screen_tests::screen_of;
use super::shell_tests::render;
use super::ticket_tests::opened;

/// The accent colour of the frame (the fixed accent until themes exist).
const ACCENT: Color = Color::Indexed(208);
/// The colour of the page behind a ticket.
const FAINT: Color = Color::Indexed(239);

/// The column and row of the first accent `╭` on the screen, which is the card's.
fn card_corner(terminal: &ratatui::Terminal<ratatui::backend::TestBackend>) -> Option<(u16, u16)> {
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .flat_map(|y| (0..buffer.area.width).map(move |x| (x, y)))
        .find(|(x, y)| buffer[(*x, *y)].symbol() == "╭" && buffer[(*x, *y)].fg == ACCENT)
}

#[test]
fn the_card_is_inset_by_four_and_one_above_100_columns_and_by_one_and_zero_below() {
    let f = ledger();
    let app = opened(&f, '8', "Proposed one");
    for (width, height, column, row) in [
        (170, 40, 4, 1),
        (100, 30, 4, 1),
        (99, 30, 1, 0),
        (80, 24, 1, 0),
    ] {
        let terminal = render(&app, width, height, true);
        // The screen's top row is its margin (DEC-0081): the card starts under it.
        assert_eq!(
            card_corner(&terminal),
            Some((column, row + 1)),
            "{width}x{height}"
        );
        // The card is as far from the right and bottom edges as from the left and the
        // margin.
        let buffer = terminal.backend().buffer();
        let (right, bottom) = (width - 1 - column, height - 1 - row);
        assert_eq!(buffer[(right, bottom)].symbol(), "╯", "{width}x{height}");
        assert_eq!(buffer[(right, bottom)].fg, ACCENT, "{width}x{height}");
    }
}

#[test]
fn outside_the_card_only_the_faint_colour_is_used() {
    let f = ledger();
    let app = opened(&f, '8', "Proposed one");
    for (width, height) in [(170, 40), (80, 24)] {
        let terminal = render(&app, width, height, true);
        let (column, row) = card_corner(&terminal).expect("a card");
        let buffer = terminal.backend().buffer();
        let mut seen = 0;
        for y in 0..height {
            for x in 0..width {
                let bottom = height - (row - 1);
                let inside = x >= column && x < width - column && y >= row && y < bottom;
                // The margin row is never drawn.
                if inside || y == 0 {
                    continue;
                }
                let cell = &buffer[(x, y)];
                assert_eq!(cell.fg, FAINT, "({x}, {y}) of {width}x{height}");
                assert_eq!(cell.bg, Color::Reset, "({x}, {y}) of {width}x{height}");
                assert_eq!(cell.modifier, Modifier::empty(), "({x}, {y})");
                if cell.symbol() != " " {
                    seen += 1;
                }
            }
        }
        // The page is still there behind the card: its frame and sidebar are drawn.
        // At 80x24 the card leaves one column on each side, which the page leaves blank.
        if width > 100 {
            assert!(seen > 10, "{seen} cells of the page at {width}x{height}");
        }
    }
}

#[test]
fn the_card_starts_with_a_breadcrumb_the_title_and_a_rule() {
    let f = ledger();
    let app = opened(&f, '8', "Proposed one");
    for (width, height) in [(170, 40), (80, 24)] {
        let terminal = render(&app, width, height, false);
        let (column, row) = card_corner(&render(&app, width, height, true)).expect("a card");
        let screen = screen_of(&terminal);
        let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
        let at = |dy: u16| -> String {
            lines[usize::from(row + dy)]
                .iter()
                .skip(usize::from(column))
                .take(usize::from(width - 2 * column))
                .collect()
        };
        let crumb = at(1);
        assert!(
            crumb.contains("Decisions") && crumb.contains("›") && crumb.contains("DEC-0001"),
            "{width}: {crumb}"
        );
        assert!(crumb.contains("esc close"), "{width}: {crumb}");
        let rule = at(2);
        assert!(
            rule.starts_with('├') && rule.trim_end().ends_with('┤'),
            "{width}: {rule}"
        );
        let title = at(4);
        assert!(title.contains("◇ Proposed one"), "{width}: {title}");
    }
}

/// A mission with every property set, and its initiative and drive.
pub(super) fn full_mission(f: &super::tests::Fixture) {
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let id = f
        .store
        .allocate::<minifactory_model::MissionId>(human)
        .expect("id");
    let mut definition = Mission::new(id, "Fully described").with_body("Body.\n");
    definition.lane = Some(Lane::Full);
    definition.difficulty = Some(Difficulty::High);
    definition.model = Some(ModelName::try_from("sonnet".to_owned()).expect("a model"));
    definition.initiative = Some("INI-0002".parse().expect("id"));
    f.store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), human)
        .expect("mission");
}

#[test]
fn the_properties_text_column_is_aligned_on_the_widest_glyph() {
    let f = ledger();
    full_mission(&f);
    let app = opened(&f, '4', "Fully described");
    for (width, height) in [(170, 40), (80, 24)] {
        let screen = screen_of(&render(&app, width, height, false));
        // Each property's text and the row it is on.
        let found: Vec<(&str, usize, usize)> = ["draft", "high", "sonnet", "round 0"]
            .into_iter()
            .map(|text| {
                let (row, line) = screen
                    .lines()
                    .enumerate()
                    .find(|(_, line)| line.contains(&format!("  {text}")))
                    .unwrap_or_else(|| panic!("{text} at {width}:\n{screen}"));
                let byte = line.find(&format!("  {text}")).expect("found") + 2;
                let at = line[..byte].chars().count();
                (text, row, at)
            })
            .collect();
        let columns: Vec<usize> = found.iter().map(|(_, _, column)| *column).collect();
        assert!(
            columns.windows(2).all(|pair| pair[0] == pair[1]),
            "one text column at {width}: {found:?}\n{screen}"
        );
        // The difficulty's glyph is three cells wide, and its text follows it.
        let high = screen
            .lines()
            .find(|line| line.contains("▮▮▮"))
            .unwrap_or_else(|| panic!("the bars at {width}:\n{screen}"));
        let bars = high.chars().position(|c| c == '▮').expect("bars");
        assert!(columns[0] > bars + 3, "{width}: {high}");
    }
}

#[test]
fn a_mission_ticket_has_its_seven_properties_in_order_and_none_where_a_value_is_absent() {
    let f = ledger();
    full_mission(&f);
    let app = opened(&f, '4', "Fully described");
    let id = app.tickets.last().expect("a ticket").id.clone();
    let screen = screen_of(&render(&app, 170, 40, false));
    let rows: Vec<&str> = screen.lines().collect();
    let mut after = 0;
    for word in [
        "draft",
        "high",
        "sonnet",
        "round 0",
        "INI-0002  Active initiative",
        &format!("minifactory/{id}"),
        "none",
    ] {
        let at = rows
            .iter()
            .enumerate()
            .skip(after)
            .find(|(_, row)| row.contains(&format!("  {word}")))
            .unwrap_or_else(|| panic!("{word} after row {after}:\n{screen}"))
            .0;
        after = at + 1;
    }
    // A mission with none of them says `none`, each on its row.
    let app = opened(&f, '4', "MIS-0005");
    let screen = screen_of(&render(&app, 170, 40, false));
    let nones = screen.lines().filter(|row| row.contains("  none")).count();
    // Difficulty, model, initiative and drive, and the Touches and Decided cards: no lane
    // since DEC-0085.
    assert_eq!(nones, 6, "{screen}");
}
