//! MIS-0105 milestone 1: the forge and the banner, as pure functions.

use super::forge::{ForgeCell, banner, banner_steps, forge};

const MOMENTS: [f64; 5] = [0.0, 1000.0, 3.7, 12.5, 40.0];

fn at(cells: &[Option<ForgeCell>], width: u16, x: u16, y: u16) -> Option<ForgeCell> {
    cells
        .get(usize::from(y) * usize::from(width) + usize::from(x))
        .copied()
        .flatten()
}

/// The mean step of a block, a cell with nothing counting as 0.
fn mean(
    cells: &[Option<ForgeCell>],
    width: u16,
    xs: std::ops::Range<u16>,
    ys: std::ops::Range<u16>,
) -> f64 {
    let mut total = 0.0;
    let mut count = 0.0;
    for y in ys {
        for x in xs.clone() {
            total += at(cells, width, x, y).map_or(0.0, |cell| f64::from(cell.step));
            count += 1.0;
        }
    }
    total / count
}

#[test]
fn the_same_width_height_and_moment_give_the_same_cells() {
    for (w, h) in [(200, 50), (87, 35), (1, 1), (9, 3)] {
        for moment in MOMENTS {
            assert_eq!(
                forge(w, h, moment, false),
                forge(w, h, moment, false),
                "{w}x{h} at {moment}"
            );
            assert_eq!(
                forge(w, h, moment, false).len(),
                usize::from(w) * usize::from(h)
            );
        }
    }
    assert_ne!(forge(200, 50, 3.7, false), forge(200, 50, 12.5, false));
    assert!(forge(0, 10, 1.0, false).is_empty());
    assert!(forge(10, 0, 1.0, false).is_empty());
}

#[test]
fn the_top_corners_are_hotter_than_the_middle_of_the_bottom_row() {
    let mut corners = 0.0;
    let mut bottom = 0.0;
    for moment in MOMENTS {
        let cells = forge(200, 50, moment, false);
        let left = mean(&cells, 200, 0..20, 0..5);
        let right = mean(&cells, 200, 180..200, 0..5);
        let middle = mean(&cells, 200, 90..110, 49..50);
        assert!(left > middle, "left {left} middle {middle} at {moment}");
        assert!(right > middle, "right {right} middle {middle} at {moment}");
        corners += left + right;
        bottom += middle;
    }
    assert!(corners / 10.0 > bottom / 5.0 + 1.0, "{corners} {bottom}");
}

#[test]
fn the_ramp_is_the_blocks_and_in_ascii_the_plain_characters() {
    let blocks: Vec<char> = forge(120, 30, 3.7, false)
        .into_iter()
        .flatten()
        .map(|cell| cell.ch)
        .collect();
    assert!(blocks.iter().all(|c| "█▓▒░·".contains(*c)));
    assert!(blocks.contains(&'█') && blocks.contains(&'·'));
    let plain: Vec<char> = forge(120, 30, 3.7, true)
        .into_iter()
        .flatten()
        .map(|cell| cell.ch)
        .collect();
    assert!(plain.iter().all(|c| "#%+:.".contains(*c)));
    assert!(plain.contains(&'#') && plain.contains(&'.'));
    for cell in forge(120, 30, 3.7, false).into_iter().flatten() {
        assert!(cell.step <= 9);
        assert_eq!(cell.faint, cell.ch == '·');
    }
}

#[test]
fn the_banner_has_three_faces() {
    let geo = banner(120, false);
    assert_eq!(geo.len(), 5);
    let width = geo[0].chars().count();
    assert_eq!(width, 104);
    assert!(geo.iter().all(|row| row.chars().count() == width));
    // The M: `#   #` drawn two cells per pixel.
    assert!(geo[0].starts_with("██      ██"), "{}", geo[0]);
    assert_eq!(banner(110, false).len(), 5);
    let half = banner(100, false);
    assert_eq!(half.len(), 3);
    assert_eq!(banner(109, false).len(), 3);
    assert!(half[0].starts_with("█▀▄▀█ █"), "{}", half[0]);
    assert!(half.iter().all(|row| row.chars().count() == 50));
    for width in [120, 100, 80] {
        assert_eq!(
            banner(width, true),
            vec!["M I N I F A C T O R Y".to_owned()]
        );
    }
}

#[test]
fn the_band_of_heat_is_at_its_place_at_a_known_moment() {
    let lines = banner(120, false);
    // At 2.5 s the band is in the middle of the name, and it comes round every 5 s.
    let steps = banner_steps(&lines, 2.5);
    assert_eq!(steps.len(), 5);
    let row0 = &steps[0];
    // The lit cell nearest the middle of the name: the cell at 52 itself is a gap.
    let mid = (0..row0.len())
        .filter(|i| row0.get(*i).copied().flatten().is_some())
        .min_by_key(|i| i.abs_diff(52))
        .and_then(|i| row0.get(i).copied().flatten());
    assert_eq!(mid, Some(9), "the middle of the band");
    // A cell far from the band keeps its row's base step: 6 on the first row, 4 on the last.
    assert_eq!(row0.first().copied().flatten(), Some(6));
    assert_eq!(steps[4].first().copied().flatten(), Some(4));
    // Spaces have no step, and every cell of a letter has one.
    for (line, row) in lines.iter().zip(&steps) {
        assert_eq!(line.chars().count(), row.len());
        for (ch, step) in line.chars().zip(row) {
            assert_eq!(ch == ' ', step.is_none(), "{ch}");
        }
    }
    // At 0 s the band has not entered: the first cells are at the base step.
    let at_rest = banner_steps(&lines, 0.0);
    assert!(at_rest[0].iter().flatten().all(|step| *step == 6));
    // Five seconds later it is the same, and the band is elsewhere at one second.
    assert_eq!(banner_steps(&lines, 5.0), at_rest);
    assert_ne!(banner_steps(&lines, 1.0), at_rest);
}
