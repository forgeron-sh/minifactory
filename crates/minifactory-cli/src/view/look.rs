//! What the human chose about how the view looks (DEC-0062): the theme, the icon set and the
//! two switches of the home page. `settings.rs` keeps them in `view.toml`.

use super::icons::IconSet;
use super::theme::Theme;

/// The choices of the Settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub theme: Theme,
    pub icons: IconSet,
    /// The forge, the shimmer and the spinners move.
    pub motion: bool,
    /// The dithered forge behind the home page.
    pub backdrop: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            icons: IconSet::default(),
            motion: true,
            backdrop: true,
        }
    }
}

impl Look {
    /// Unicode glyphs and nothing that moves: what the screens of the other tests of the
    /// view assume, and a terminal without the Nerd Font.
    #[cfg(test)]
    pub const fn still() -> Self {
        Self {
            theme: Theme::Ember,
            icons: IconSet::Unicode,
            motion: false,
            backdrop: true,
        }
    }
}
