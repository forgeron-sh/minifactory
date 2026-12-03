//! The home page's name and the forge behind it (DEC-0062): pure functions of a size and a
//! moment, so they are tested without a terminal.

/// One cell of the forge: the character of the ramp and the step of the theme's gradient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForgeCell {
    pub ch: char,
    /// 0 to 9, the theme's gradient from dark to hot.
    pub step: u8,
    /// The faintest ramp character, drawn in the faint colour instead of the gradient.
    pub faint: bool,
}

/// The forge for a `width` by `height` area at `moment` seconds, row by row, `None` where
/// nothing is drawn.
pub fn forge(width: u16, height: u16, moment: f64, ascii: bool) -> Vec<Option<ForgeCell>> {
    let _ = (moment, ascii);
    vec![None; usize::from(width) * usize::from(height)]
}

/// The rows of the name for a content `width`: the five-row geometric face from 110
/// columns, the three-row half-block face under, the spaced letters in ASCII.
pub fn banner(width: u16, ascii: bool) -> Vec<String> {
    let _ = (width, ascii);
    Vec::new()
}

/// The gradient step (0 to 9) of each character of `lines` at `moment` seconds, with the
/// band of heat sweeping across; `None` for a space.
pub fn banner_steps(lines: &[String], moment: f64) -> Vec<Vec<Option<u8>>> {
    let _ = (lines, moment);
    Vec::new()
}
