//! The three icon sets of DEC-0062 and the one place that knows every glyph the view
//! draws. Each glyph is one cell wide in the set it belongs to.

/// The set the view draws with, chosen in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconSet {
    /// Font Awesome and Octicons glyphs as Nerd Fonts patch them.
    #[default]
    Nerd,
    Unicode,
    Ascii,
}

impl IconSet {
    pub const ALL: [Self; 3] = [Self::Nerd, Self::Unicode, Self::Ascii];

    /// The word `view.toml` keeps.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Nerd => "nerd",
            Self::Unicode => "unicode",
            Self::Ascii => "ascii",
        }
    }

    /// The name Settings shows.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Nerd => "Nerd Font",
            Self::Unicode => "Unicode",
            Self::Ascii => "ASCII",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|set| set.key() == key)
    }

    /// The next set, around.
    pub const fn next(self) -> Self {
        match self {
            Self::Nerd => Self::Unicode,
            Self::Unicode => Self::Ascii,
            Self::Ascii => Self::Nerd,
        }
    }

    /// The Powerline caps round a pill: only Nerd Font has them.
    pub const fn caps(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Nerd => Some(("\u{e0b6}", "\u{e0b4}")),
            Self::Unicode | Self::Ascii => None,
        }
    }
}

/// A mark the view draws. A page, a state, a kind of record or a line of a frame, not a
/// character: the set decides the character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Draft,
    Ready,
    Running,
    Review,
    Done,
    Held,
    Problem,
    Abandoned,
    /// Waits on the human.
    Needs,
    /// A question or a session that waits.
    Wait,
    Check,
    Fail,
    Dot,
    On,
    Off,
    Box,
    Boxed,
    Decision,
    File,
    Model,
    Drive,
    DirOpen,
    DirShut,
    Home,
    Session,
    Note,
    Arrow,
    Initiative,
    Mission,
    Question,
    Alert,
    /// One person's display choices (DEC-0074).
    Preferences,
    Branch,
    Merge,
    Commit,
    Host,
    Clock,
    User,
    Logo,
    Chevron,
    Caret,
    Bullet,
    Tl,
    Tr,
    Bl,
    Br,
    H,
    V,
    Lt,
    Rt,
    /// Where a divider meets the top of a frame.
    Tt,
    /// Where a divider meets the bottom of a frame.
    Bt,
}

impl Icon {
    #[cfg(test)]
    pub const ALL: [Self; 52] = [
        Self::Draft,
        Self::Ready,
        Self::Running,
        Self::Review,
        Self::Done,
        Self::Held,
        Self::Problem,
        Self::Abandoned,
        Self::Needs,
        Self::Wait,
        Self::Check,
        Self::Fail,
        Self::Dot,
        Self::On,
        Self::Off,
        Self::Box,
        Self::Boxed,
        Self::Decision,
        Self::File,
        Self::Model,
        Self::Drive,
        Self::DirOpen,
        Self::DirShut,
        Self::Home,
        Self::Session,
        Self::Note,
        Self::Arrow,
        Self::Initiative,
        Self::Mission,
        Self::Question,
        Self::Alert,
        Self::Preferences,
        Self::Branch,
        Self::Merge,
        Self::Commit,
        Self::Host,
        Self::Clock,
        Self::User,
        Self::Logo,
        Self::Chevron,
        Self::Caret,
        Self::Bullet,
        Self::Tl,
        Self::Tr,
        Self::Bl,
        Self::Br,
        Self::H,
        Self::V,
        Self::Lt,
        Self::Rt,
        Self::Tt,
        Self::Bt,
    ];

    /// The glyph in `set`: the prototype's `G` map, with its Nerd Font overrides and its
    /// ASCII map. Three marks of the prototype's ASCII map are two or three characters
    /// wide; they are one here, because a glyph is one cell (DEC-0062).
    pub const fn glyph(self, set: IconSet) -> &'static str {
        let (nerd, unicode, ascii) = self.glyphs();
        match set {
            IconSet::Nerd => nerd,
            IconSet::Unicode => unicode,
            IconSet::Ascii => ascii,
        }
    }

    /// The glyph in Nerd Font, Unicode and ASCII.
    const fn glyphs(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Draft => ("◌", "◌", "."),
            Self::Ready => ("○", "○", "o"),
            Self::Running => ("◍", "◍", "~"),
            Self::Review => ("◉", "◉", "@"),
            Self::Done => ("●", "●", "*"),
            Self::Held => ("\u{f04c}", "‖", "|"),
            Self::Problem => ("✕", "✕", "x"),
            Self::Abandoned => ("⊘", "⊘", "x"),
            Self::Needs => ("\u{f06a}", "◆", "!"),
            Self::Wait => ("\u{f059}", "◆", "w"),
            Self::Check => ("\u{f00c}", "✓", "v"),
            Self::Fail => ("\u{f00d}", "✗", "x"),
            Self::Dot => ("·", "·", "-"),
            Self::On => ("▮", "▮", "#"),
            Self::Off => ("▯", "▯", "."),
            Self::Box => ("☐", "☐", "o"),
            Self::Boxed => ("☑", "☑", "x"),
            Self::Decision => ("\u{f0e3}", "◇", "<"),
            Self::File => ("\u{f016}", "▤", "#"),
            Self::Model => ("\u{f0e7}", "◎", "@"),
            Self::Drive => ("\u{f0a0}", "▣", "D"),
            Self::DirOpen => ("\u{f07c}", "▾", "v"),
            Self::DirShut => ("\u{f07b}", "▸", ">"),
            Self::Home => ("\u{f015}", "⌂", "^"),
            Self::Session => ("\u{f120}", "▸", ">"),
            Self::Note => ("\u{f02d}", "✎", "n"),
            Self::Arrow => ("›", "›", ">"),
            Self::Initiative => ("\u{f135}", "▲", "%"),
            Self::Mission => ("\u{f0ae}", "◆", "M"),
            Self::Question => ("\u{f128}", "?", "?"),
            Self::Alert => ("\u{f071}", "!", "!"),
            Self::Preferences => ("\u{f1de}", "≡", "="),
            Self::Branch => ("\u{e0a0}", "·", "-"),
            Self::Merge => ("\u{f419}", "✓", "v"),
            Self::Commit => ("\u{f417}", "·", "-"),
            Self::Host => ("\u{f108}", "·", "-"),
            Self::Clock => ("\u{f017}", "·", "-"),
            Self::User => ("\u{f007}", "▸", ">"),
            Self::Logo => ("▟", "▟", "#"),
            Self::Chevron => ("\u{f078}", "⌄", "v"),
            Self::Caret => ("▏", "▏", "_"),
            Self::Bullet => ("◦", "◦", "-"),
            Self::Tl => ("╭", "╭", "+"),
            Self::Tr => ("╮", "╮", "+"),
            Self::Bl => ("╰", "╰", "+"),
            Self::Br => ("╯", "╯", "+"),
            Self::H => ("─", "─", "-"),
            Self::V => ("│", "│", "|"),
            Self::Lt => ("├", "├", "+"),
            Self::Rt => ("┤", "┤", "+"),
            Self::Tt => ("┬", "┬", "+"),
            Self::Bt => ("┴", "┴", "+"),
        }
    }
}

/// The running spinner's ten frames.
pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// The mark of a live session: the spinner at `tick` (a tenth of a second each), or the
/// running glyph when nothing moves, in ASCII and with motion off.
pub fn spinner(set: IconSet, motion: bool, tick: u64) -> &'static str {
    if !motion || set == IconSet::Ascii {
        return Icon::Running.glyph(set);
    }
    let frames = u64::try_from(SPINNER.len()).unwrap_or(1);
    let at = usize::try_from(tick % frames).unwrap_or(0);
    SPINNER.get(at).copied().unwrap_or(Icon::Running.glyph(set))
}

/// `text` for an ASCII terminal: the typographic characters the view writes in its text
/// become their ASCII counterparts, and any other character a `?`. Only the ASCII set
/// uses it, on the whole screen, so no cell holds anything else.
pub fn ascii_of(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            c if c.is_ascii() => c,
            '·' => '-',
            '…' => '.',
            '›' | '→' | '▸' => '>',
            '‹' | '←' => '<',
            '↑' => '^',
            '↓' => 'v',
            '⏎' => '>',
            '⇧' => '^',
            '▮' | '█' => '#',
            '▯' => '.',
            '─' => '-',
            '│' => '|',
            '╭' | '╮' | '╰' | '╯' | '├' | '┤' => '+',
            _ => '?',
        })
        .collect()
}
