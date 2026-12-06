//! `minifactory view`: a full-screen terminal view of the project, with the pages of
//! DEC-0060 and DEC-0098: Home, what waits on the human, the missions and sessions, the
//! records of the ledger, and the acts a human may take on them (DEC-0028).

pub(crate) mod act;
mod app;
mod blocks;
mod checks;
mod checks_draw;
mod draw;
mod editor;
mod factory;
mod factory_draw;
mod forge;
pub(crate) mod icons;
pub(crate) mod ledger;
pub(crate) mod live;
pub(crate) mod look;
pub(crate) mod model;
pub(crate) mod pages;
mod preferences_draw;
pub(crate) mod project;
pub(crate) mod saved;
pub(crate) mod selector;
pub(crate) mod settings;
pub(crate) mod theme;
pub(crate) mod ticket;
mod ticket_draw;
pub(crate) mod tickets;
mod tickets_draw;
pub(crate) mod views;
mod views_draw;

#[cfg(test)]
mod act_tests;
#[cfg(test)]
mod blocks_tests;
#[cfg(test)]
mod checks_tests;
#[cfg(test)]
mod factory_tests;
#[cfg(test)]
mod forge_tests;
#[cfg(test)]
mod home_tests;
#[cfg(test)]
mod icons_tests;
#[cfg(test)]
mod ledger_draw_tests;
#[cfg(test)]
mod ledger_tests;
#[cfg(test)]
mod next_tests;
#[cfg(test)]
mod pacing_tests;
#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod place_tests;
#[cfg(test)]
mod preferences_tests;
#[cfg(test)]
mod product_tests;
#[cfg(test)]
pub(crate) mod project_tests;
#[cfg(test)]
mod saved_tests;
#[cfg(test)]
mod screen_tests;
#[cfg(test)]
mod selector_tests;
#[cfg(test)]
mod shell_keys_tests;
#[cfg(test)]
mod shell_tests;
#[cfg(test)]
mod signal_tests;
#[cfg(test)]
mod tabs_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod theme_tests;
#[cfg(test)]
mod ticket_draw_tests;
#[cfg(test)]
mod ticket_facts_tests;
#[cfg(test)]
mod ticket_tests;
#[cfg(test)]
mod recommend_tests;
#[cfg(test)]
mod tickets_tests;
#[cfg(test)]
mod views_tests;

use std::collections::BTreeSet;
use std::io::{self, IsTerminal, Write};
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use minifactory_cli::client::Changes;
use minifactory_model::Timestamp;
use ratatui::Terminal;
use ratatui::backend::{Backend, CrosstermBackend};

use crate::failure::Failure;
use crate::output::Output;
use crate::session::{Raised, Watch};

use self::act::{Act, result_lines};
use self::app::{App, Flow};
use self::draw::draw;
use self::live::{LIVE_SLICE, Link, shows};
use self::model::Snapshot;
use self::saved::SavedViews;
use self::selector::{Choice, ProjectList, Switcher};
use self::settings::Settings;
use self::theme::Depth;

/// How often the store is read again (DEC-0027).
pub const REFRESH: Duration = Duration::from_secs(2);

/// What the loop waited for.
pub enum Next {
    Key(KeyEvent),
    /// The wait ran out with nothing pressed.
    Timeout,
    /// Something that is not a key, a resize for one: the screen is drawn again.
    Other,
    /// The terminal is gone: its other end is closed.
    Hangup,
}

/// Where the loop gets its keys.
pub trait Input {
    fn next(&mut self, wait: Duration) -> io::Result<Next>;

    /// Waits at most `wait`, as [`Input::next`], but ends the wait after `frame` when that
    /// is sooner and says so with [`Next::Other`]: the screen is drawn again and nothing is
    /// read. An input that does not pace frames waits the whole of `wait`.
    fn paced(&mut self, frame: Option<Duration>, wait: Duration) -> io::Result<Next> {
        let _ = frame;
        self.next(wait)
    }
}

/// The keys of the terminal. `raised` tells whether a signal came, so a wait ends then.
pub struct Keys<'a> {
    raised: &'a dyn Fn() -> bool,
}

impl<'a> Keys<'a> {
    pub fn new(raised: &'a dyn Fn() -> bool) -> Self {
        Self { raised }
    }
}

impl Input for Keys<'_> {
    fn paced(&mut self, frame: Option<Duration>, wait: Duration) -> io::Result<Next> {
        match frame {
            Some(frame) if frame < wait => Ok(match self.next(frame)? {
                Next::Timeout => Next::Other,
                other => other,
            }),
            _ => self.next(wait),
        }
    }

    fn next(&mut self, wait: Duration) -> io::Result<Next> {
        for slice in slices(wait) {
            // A signal ends the wait at once: the loop then sees it and gives the terminal back.
            if (self.raised)() {
                return Ok(Next::Other);
            }
            // crossterm spins inside `poll` and `read` once the terminal reports end-of-file,
            // and never returns, even with no wait: the hang-up has to be seen before it is
            // called. Without a terminal on standard input crossterm reads /dev/tty, which
            // standard input says nothing about.
            if !io::stdin().is_terminal() {
                if event::poll(slice)? {
                    return read_next();
                }
                continue;
            }
            if stdin_state(Duration::ZERO)? == Stdin::Gone {
                return Ok(Next::Hangup);
            }
            // Events crossterm already holds do not show on the file descriptor.
            if event::poll(Duration::ZERO)? {
                return read_next();
            }
            match stdin_state(slice)? {
                Stdin::Gone => return Ok(Next::Hangup),
                Stdin::Idle => {}
                Stdin::Ready => {
                    if event::poll(Duration::ZERO)? {
                        return read_next();
                    }
                }
            }
        }
        Ok(if (self.raised)() {
            Next::Other
        } else {
            Next::Timeout
        })
    }
}

fn read_next() -> io::Result<Next> {
    Ok(match event::read()? {
        Event::Key(key) => Next::Key(key),
        // A resize, a paste, focus: nothing to do but draw again.
        _ => Next::Other,
    })
}

/// What `poll(2)` found on the terminal.
#[derive(PartialEq, Eq)]
enum Stdin {
    Idle,
    Ready,
    Gone,
}

/// Whether the flags `poll(2)` reported on the terminal say it is gone.
#[cfg(unix)]
fn is_gone(flags: rustix::event::PollFlags) -> bool {
    use rustix::event::PollFlags;
    flags.intersects(PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL)
}

/// Waits at most `wait` for the terminal on standard input to have something to read or to
/// go away.
#[cfg(unix)]
fn stdin_state(wait: Duration) -> io::Result<Stdin> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let stdin = io::stdin();
    let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
    let timeout = Timespec {
        tv_sec: i64::try_from(wait.as_secs()).unwrap_or(i64::MAX),
        tv_nsec: i64::from(wait.subsec_nanos()),
    };
    match poll(&mut fds, Some(&timeout)) {
        Ok(0) => Ok(Stdin::Idle),
        Ok(_) if is_gone(fds[0].revents()) => Ok(Stdin::Gone),
        Ok(_) => Ok(Stdin::Ready),
        // A signal: the loop looks at the flag on its next turn.
        Err(rustix::io::Errno::INTR) => Ok(Stdin::Idle),
        Err(err) => Err(err.into()),
    }
}

/// Elsewhere crossterm's own wait does not spin on a closed console, so it answers alone;
/// a console that goes away is never reported as gone there.
#[cfg(not(unix))]
fn stdin_state(wait: Duration) -> io::Result<Stdin> {
    Ok(if event::poll(wait)? {
        Stdin::Ready
    } else {
        Stdin::Idle
    })
}

/// Writes what puts the terminal back as it was found.
pub fn leave<W: Write>(out: &mut W) -> io::Result<()> {
    crossterm::execute!(out, LeaveAlternateScreen, crossterm::cursor::Show)
}

/// Takes the alternate screen, and raw mode when `raw`, runs `body`, and gives both back on
/// every way out: its result, its error and its panic, which then goes on. `raw` is off
/// only for a writer that is not a terminal.
pub fn scoped<W: Write, T>(
    out: &mut W,
    raw: bool,
    body: impl FnOnce(&mut W) -> Result<T>,
) -> Result<T> {
    let entered = if raw { enable_raw_mode() } else { Ok(()) }
        .and_then(|()| crossterm::execute!(out, EnterAlternateScreen));
    let result = match entered {
        Ok(()) => panic::catch_unwind(AssertUnwindSafe(|| body(out))),
        Err(err) => Ok(Err(Failure::new("cannot take the screen", err, None).into())),
    };
    let left = leave(out);
    if raw {
        disable_raw_mode().ok();
    }
    match result {
        Err(payload) => panic::resume_unwind(payload),
        Ok(Err(err)) => Err(err),
        Ok(Ok(value)) => left
            .map(|()| value)
            .map_err(|err| Failure::new("cannot restore the terminal", err, None).into()),
    }
}

/// What the loop reads and writes: the store, as a person at the keyboard sees it.
pub trait World {
    /// A new reading of the store.
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure>;
    /// Carries one act out, through the function of its command.
    fn carry(&mut self, act: &Act) -> Result<Output>;
    /// What an open run asks of the server: a window of a log or the workflow file. A world
    /// without a server has neither.
    fn fetch_run(
        &mut self,
        _mission: minifactory_model::MissionId,
        _run: u64,
        _wanted: &checks::Wanted,
    ) -> Result<checks::Fetched, Failure> {
        Err(Failure::new(
            "cannot read the run",
            "this view has no server to ask",
            None,
        ))
    }
    /// The signals the process has caught: the loop starts nothing new once one is.
    fn raised(&self) -> Raised;
    /// Where the view runs: with a project selector, or inside the overview.
    fn context(&self) -> Context {
        Context::default()
    }
    /// Whether the world tells what changed instead of being read on a timer: the loop
    /// then waits in short slices and reads again only for a change the screen shows.
    fn live(&self) -> bool {
        false
    }
    /// What changed since the last call, for a live world.
    fn changes(&mut self) -> Changes {
        Changes::default()
    }
    /// The entities with an action the server has not confirmed.
    fn pending(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// Whether the server is reached.
    fn link(&self) -> Link {
        Link::Online
    }
    /// The server's messages refusing an action since the last call.
    fn refused(&mut self) -> Vec<String> {
        Vec::new()
    }
    /// What the project selector lists.
    fn projects(&mut self, _now: Timestamp) -> ProjectList {
        ProjectList::default()
    }
    /// The human's own views, read once at the start from `views.toml` (DEC-0061), unless
    /// the file is where a session could write it: then none, and none is written.
    fn saved_views(&mut self, snapshot: &Snapshot) -> SavedViews {
        SavedViews::open(
            saved::path(),
            crate::state::Store::discover(&snapshot.repository)
                .ok()
                .as_ref(),
        )
    }

    /// The human's choices about the look, read once at the start from `view.toml`
    /// (DEC-0062), unless the file is where a session could write it: then the defaults,
    /// and nothing is written.
    fn settings(&mut self, snapshot: &Snapshot) -> Settings {
        Settings::open(
            settings::path(),
            crate::state::Store::discover(&snapshot.repository)
                .ok()
                .as_ref(),
        )
    }

    /// How many colours the terminal shows, read once at the start.
    fn depth(&self) -> Depth {
        Depth::Rich
    }

    /// Opens `choice` and reads it, or returns to the starting repository.
    fn switch(&mut self, _choice: &Choice, _now: Timestamp) -> Result<Snapshot, Failure> {
        Err(Failure::new(
            "cannot open the project",
            "this view has no selector",
            None,
        ))
    }
}

/// Where the view runs, for what it offers and how it says quit (DEC-0060).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Context {
    /// The project selector is bound: `view` alone has it, a project of `view --all` not.
    pub selector: bool,
    /// `q` goes back to the overview instead of quitting.
    pub back: bool,
}

/// Whether `key` is Ctrl-C pressed, in the raw mode that makes it a key.
pub fn interrupts(key: KeyEvent) -> bool {
    key.kind != KeyEventKind::Release
        && key.modifiers.contains(KeyModifiers::CONTROL)
        && key.code == KeyCode::Char('c')
}

/// How the loop ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// The human quit.
    Quit,
    /// The human pressed Ctrl-C. `minifactory view` alone treats it as a quit; the overview
    /// asks first (DEC-0030).
    Interrupt,
    /// A signal was caught: the exit code of a process it ended, as `run`'s.
    Signal(u8),
    /// The terminal went away: nothing can be written to it, so nothing is restored.
    Hangup,
}

/// The longest the loop waits for a key before it looks at the signals again (DEC-0026).
pub const POLL_SLICE: Duration = Duration::from_millis(250);

/// `wait`, cut in pieces of at most [`POLL_SLICE`].
pub fn slices(wait: Duration) -> Vec<Duration> {
    let mut left = wait;
    let mut pieces = Vec::new();
    while left > POLL_SLICE {
        pieces.push(POLL_SLICE);
        left = left.saturating_sub(POLL_SLICE);
    }
    pieces.push(left);
    pieces
}

/// A terminal that is gone cannot be written to: leaving the screen fails, ratatui's drop
/// prints that failure with `eprintln!`, which panics on a dead stderr, and the result
/// would fail to write too (code 1). So on a hang-up the process ends here with 129, as
/// a shell reports one, and touches the terminal no more.
pub fn end_if_gone<B: Backend>(terminal: Terminal<B>, exit: &Result<Exit>) {
    if matches!(exit, Ok(Exit::Hangup)) {
        std::mem::forget(terminal);
        std::process::exit(129);
    }
}

/// The time the loop paces itself by: since the start, as the wall clock gives it, or as a
/// test sets it.
pub trait Clock {
    fn now(&self) -> Duration;
}

/// Reads the store, draws, and acts on keys until the human quits. The store is read
/// again every [`REFRESH`] and on `r`; an error from the store ends the view.
pub fn event_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    world: &mut impl World,
    read_only: bool,
) -> Result<Exit> {
    event_loop_on(terminal, input, world, read_only, &Wall::new())
}

/// The wall clock.
pub struct Wall(Instant);

impl Wall {
    pub fn new() -> Self {
        Self(Instant::now())
    }
}

impl Default for Wall {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for Wall {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }
}

/// [`event_loop`] on `clock`.
pub fn event_loop_on<B: Backend>(
    terminal: &mut Terminal<B>,
    input: &mut impl Input,
    world: &mut impl World,
    read_only: bool,
    clock: &impl Clock,
) -> Result<Exit> {
    // What was applied before this reading is in it.
    world.changes();
    let snapshot = world.read(crate::write::now())?;
    let saved = world.saved_views(&snapshot);
    let settings = world.settings(&snapshot);
    let app = App::new(snapshot)
        .with_context(world.context())
        .with_saved(saved)
        .with_settings(settings)
        .with_depth(world.depth());
    let mut app = if read_only { app.read_only() } else { app };
    app.pending = world.pending();
    app.link = world.link();
    let started = clock.now();
    let mut last = started;
    loop {
        // Once a signal is caught nothing new starts: an act that was writing has finished.
        if let Some(code) = world.raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        // Every motion follows this clock, never the number of frames.
        app.clock = clock.now().saturating_sub(started);
        terminal
            .draw(|frame| draw(frame, &app))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        // The wait ends at the next frame or at the next reading, whichever is first. A frame
        // is drawn from the last reading and never reads the store: only a wait that ran
        // out for the reading is a `Timeout`.
        let live = world.live();
        let until_read = if live {
            LIVE_SLICE
        } else {
            REFRESH.saturating_sub(clock.now().saturating_sub(last))
        };
        let next = input.paced(app.frame_interval(), until_read)?;
        if let Some(code) = world.raised().exit_code() {
            return Ok(Exit::Signal(code));
        }
        if matches!(next, Next::Hangup) {
            return Ok(Exit::Hangup);
        }
        let mut reread = matches!(next, Next::Timeout) && !live;
        if live {
            // A delta is read here, within a slice of its arrival. What no page shows
            // costs nothing.
            let refused = world.refused();
            if !refused.is_empty() {
                app.finish(refused.join("; "));
                reread = true;
            }
            reread |= shows(&world.changes());
            app.link = world.link();
        }
        if let Next::Key(key) = next {
            // Raw mode turns Ctrl-C into a key. It ends the loop in every mode, and says
            // so, so a caller that asks before quitting can tell it from `q`.
            if interrupts(key) {
                return Ok(Exit::Interrupt);
            }
            match app.press(key) {
                Flow::Quit => return Ok(Exit::Quit),
                Flow::Reread => reread = true,
                Flow::Carry(act) => {
                    app.show_panel(act.command(), result_lines(&world.carry(&act)));
                    reread = true;
                }
                Flow::Projects => app.list_projects(world.projects(crate::write::now())),
                Flow::Switch(choice) => {
                    match world.switch(&choice, crate::write::now()) {
                        Ok(snapshot) => app.switched(snapshot, &choice),
                        Err(failure) => app.finish(failure.to_string()),
                    }
                    last = clock.now();
                }
                Flow::Continue => {}
            }
        }
        if reread || (!live && clock.now().saturating_sub(last) >= REFRESH) {
            match world.read(crate::write::now()) {
                Ok(snapshot) => app.refresh(snapshot),
                // The history of an entity is asked of the server, not the cache: with the
                // connection gone the screen keeps what it shows and says why, instead of
                // ending.
                Err(failure) if live => app.finish(failure.to_string()),
                Err(failure) => return Err(failure.into()),
            }
            app.pending = world.pending();
            last = clock.now();
        }
        while let Some((mission, run, wanted)) = app.take_wanted() {
            let answer = world
                .fetch_run(mission, run, &wanted)
                .map_err(|failure| failure.to_string());
            app.loaded(&wanted, answer);
        }
    }
}

/// The store of the repository, and the actor the acts run as.
pub(crate) struct Live<'a> {
    switcher: Switcher<'a>,
    actor: crate::actor::Actor,
    raised: &'a dyn Fn() -> Raised,
}

impl<'a> Live<'a> {
    pub(crate) fn new(
        store: &'a crate::state::Store,
        actor: crate::actor::Actor,
        file: Result<std::path::PathBuf, String>,
        raised: &'a dyn Fn() -> Raised,
    ) -> Self {
        Self {
            switcher: Switcher::new(store, file),
            actor,
            raised,
        }
    }

    /// The snapshot of the open project, with its Project page: the `agent.toml` beside
    /// `projects.toml` is the one `run` reads.
    fn snapshot(&self, now: Timestamp) -> Result<Snapshot, Failure> {
        let store = self.switcher.store();
        live::widen(store);
        let mut snapshot = model::read(store, now)?;
        let agent = self
            .switcher
            .file()
            .as_ref()
            .map(|file| file.with_file_name(crate::run::CONFIG))
            .map_err(String::as_str);
        let agent = agent
            .as_ref()
            .map(|file| file.as_path())
            .map_err(|why| *why);
        snapshot.project = Some(project::read(store, agent));
        Ok(snapshot)
    }
}

impl World for Live<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        self.snapshot(now)
    }

    fn carry(&mut self, act: &Act) -> Result<Output> {
        // No act key is bound on a project of the selector; this is the second lock.
        if self.switcher.viewing() {
            return Err(Failure::new(
                "cannot act",
                "a project opened from the selector is only read",
                None,
            )
            .into());
        }
        act.run(self.switcher.store(), self.actor)
    }

    fn fetch_run(
        &mut self,
        mission: minifactory_model::MissionId,
        run: u64,
        wanted: &checks::Wanted,
    ) -> Result<checks::Fetched, Failure> {
        let unreadable =
            |why: &dyn std::fmt::Display| Failure::new("cannot read the run", why, None);
        let client = self
            .switcher
            .store()
            .client()
            .map_err(|err| unreadable(&err))?;
        match wanted {
            checks::Wanted::Log { job, start } => client
                .run_log(mission, run, job, *start, checks::WINDOW)
                .map(checks::Fetched::Log),
            checks::Wanted::Workflow => client
                .run_workflow(mission, run)
                .map(checks::Fetched::Workflow),
        }
        .map_err(|err| unreadable(&err))
    }

    fn raised(&self) -> Raised {
        (self.raised)()
    }

    fn live(&self) -> bool {
        self.switcher.store().is_live()
    }

    fn changes(&mut self) -> Changes {
        live::changes_of(self.switcher.store())
    }

    fn pending(&self) -> BTreeSet<String> {
        live::pending_of(self.switcher.store())
    }

    fn link(&self) -> Link {
        live::link_of(self.switcher.store())
    }

    fn refused(&mut self) -> Vec<String> {
        live::refused_of(self.switcher.store())
    }

    fn context(&self) -> Context {
        Context {
            selector: true,
            back: false,
        }
    }

    /// `view.toml` sits beside `projects.toml`, and so beside `agent.toml`.
    fn settings(&mut self, snapshot: &Snapshot) -> Settings {
        Settings::open(
            self.switcher
                .file()
                .clone()
                .map(|file| file.with_file_name(settings::FILE)),
            crate::state::Store::discover(&snapshot.repository)
                .ok()
                .as_ref(),
        )
    }

    fn depth(&self) -> Depth {
        Depth::detect()
    }

    fn projects(&mut self, now: Timestamp) -> ProjectList {
        self.switcher.list(now)
    }

    fn switch(&mut self, choice: &Choice, now: Timestamp) -> Result<Snapshot, Failure> {
        self.switcher.switch(choice)?;
        self.snapshot(now).inspect_err(|_| self.switcher.go_home())
    }
}

/// The store with a sync thread of its own, so the view reads the cache and learns of a
/// change from its delta. A project that cannot sync (no data directory, a server that
/// does not answer) keeps the store as it is, read on a timer, as before.
pub(crate) fn live_store(store: crate::state::Store) -> crate::state::Store {
    let Ok(places) = crate::events::Places::from_env() else {
        return store;
    };
    let groups = live::groups_of(
        store
            .list::<minifactory_model::MissionId>()
            .map(|listing| listing.ids)
            .unwrap_or_default(),
    );
    let Ok(synced) =
        crate::state::Store::open(store.workdir().unwrap_or_else(|| store.common_dir()))
            .and_then(|again| again.synced(places.data(), groups))
    else {
        return store;
    };
    // The first reading shows the cache as it is; a server that is slow to answer must not
    // keep the screen from opening.
    if let Some(sync) = synced.sync() {
        sync.wait_synced(std::time::Duration::from_secs(5));
    }
    synced
}

pub fn run(read_only: bool) -> Result<Output> {
    if !io::stdout().is_terminal() {
        return Err(Failure::new(
            "view needs a terminal",
            "stdout is not one",
            Some("use minifactory list missions".to_owned()),
        )
        .into());
    }
    let store = live_store(crate::init::open_project()?);
    // Read once: a marker that is mistyped is refused here, as it is by every command.
    let actor = crate::actor::Actor::from_env()?;
    // Held from before the screen is taken to after it is given back: a TERM or HUP in
    // between is caught, not lethal, so the terminal is restored and an act in flight
    // finishes (DEC-0026).
    let watch = Watch::start().map_err(|why| Failure::new("cannot catch signals", why, None))?;
    // A panic puts the terminal back before its message is written, or the message is
    // lost in the alternate screen.
    let previous = Arc::new(panic::take_hook());
    let outer = Arc::clone(&previous);
    panic::set_hook(Box::new(move |info| {
        disable_raw_mode().ok();
        leave(&mut io::stdout()).ok();
        outer(info);
    }));
    let shown = scoped(&mut io::stdout(), true, |_| {
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))
            .map_err(|err| Failure::new("cannot draw the screen", err, None))?;
        let raised = || watch.pending();
        let mut world = Live::new(
            &store,
            actor,
            crate::overview::projects::path().map_err(|why| why.to_string()),
            &raised,
        );
        let exit = event_loop(
            &mut terminal,
            &mut Keys::new(&|| watch.raised()),
            &mut world,
            read_only,
        );
        end_if_gone(terminal, &exit);
        exit
    });
    panic::set_hook(Box::new(move |info| previous(info)));
    let output = Output::new(Vec::new(), serde_json::json!({}));
    Ok(match shown? {
        Exit::Quit | Exit::Interrupt => output,
        // The exit code of a process the signal ended, as `run` gives it.
        Exit::Signal(code) => output.with_code(code),
        Exit::Hangup => output.with_code(129),
    })
}
