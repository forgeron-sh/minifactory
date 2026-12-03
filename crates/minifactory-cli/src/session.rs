//! An agent session as a child process: spawned with stdio inherited, waited for, and
//! stopped with its whole process tree when its time is up.
//!
//! Without a timeout the session stays in `run`'s process group, so the terminal treats
//! it as the foreground program it is. With one, it gets a group of its own, which is
//! what lets `run` signal its children too; as with `timeout(1)`, a session that reads
//! the terminal is then stopped by it, so a timeout suits unattended sessions.

use std::io;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

/// How often a session is checked while `run` waits.
const POLL: Duration = Duration::from_millis(20);

/// How long a timed out session has to end after the polite signal, before it is killed.
#[cfg_attr(not(unix), expect(dead_code, reason = "only unix stops a group"))]
const GRACE: Duration = Duration::from_secs(2);

/// Why a session did not run to an end `spawn_and_wait` can report.
#[derive(Debug)]
pub enum SessionError {
    /// Nothing was spawned: the listener, the handlers or the spawn failed.
    NotStarted(io::Error),
    /// The program was spawned, and a relay, a poll, a wait or a stop failed after it.
    NotWaited(io::Error),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotStarted(err) | Self::NotWaited(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for SessionError {}

/// How a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// On its own, or by a signal: its exit status.
    Exited(ExitStatus),
    /// Its time was up: it was stopped with its children.
    TimedOut,
    /// It ended after `run` caught an interrupt, a termination or a hangup: its exit
    /// status.
    #[cfg_attr(not(unix), expect(dead_code, reason = "only unix catches signals"))]
    Interrupted(ExitStatus),
}

/// The signals `run`'s caller started it with ignored, as the `SigIgn` mask of
/// `/proc/self/status` shows them: one bit per signal, signal `n` at bit `n - 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ignored(u64);

impl Ignored {
    /// Whether signal `number` is ignored.
    #[cfg_attr(
        all(not(unix), not(test)),
        expect(dead_code, reason = "only unix catches signals")
    )]
    fn has(self, number: i32) -> bool {
        number
            .checked_sub(1)
            .and_then(|bit| u32::try_from(bit).ok())
            .and_then(|bit| 1_u64.checked_shl(bit))
            .is_some_and(|bit| self.0 & bit != 0)
    }
}

/// Where Linux shows a process's signal dispositions.
#[cfg(any(target_os = "linux", test))]
const PROC_STATUS: &str = "/proc/self/status";

/// The `SigIgn` mask in the text of `/proc/self/status`, or the one-line reason it
/// cannot be read.
#[cfg(any(target_os = "linux", test))]
fn parse_sig_ign(status: &str) -> Result<Ignored, String> {
    let mask = status
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .ok_or_else(|| format!("{PROC_STATUS} has no SigIgn line"))?
        .trim();
    // 64 signals, 16 hexadecimal digits; anything else is not a mask this code knows.
    if mask.is_empty() || mask.len() > 16 || !mask.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!(
            "the SigIgn line of {PROC_STATUS} is not a hexadecimal mask: {mask:?}"
        ));
    }
    u64::from_str_radix(mask, 16)
        .map(Ignored)
        .map_err(|err| format!("the SigIgn line of {PROC_STATUS} is not a mask: {err}"))
}

/// What `/proc/<pid>/stat` says of a process that a sweep for adopted children needs.
#[cfg(any(target_os = "linux", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProcStat {
    /// One letter: `Z` is a zombie, `X` dead.
    state: char,
    parent: i32,
    group: i32,
    /// In clock ticks since boot; with the pid it names a process for good, as a pid
    /// alone can be reused.
    start: u64,
}

/// The fields 3, 4, 5 and 22 of the text of `/proc/<pid>/stat`, or `None` when it holds
/// no such fields.
#[cfg(any(target_os = "linux", test))]
fn parse_proc_stat(text: &str) -> Option<ProcStat> {
    // The command name is field 2, in parentheses, and may hold spaces and parentheses
    // itself: only what follows the last `)` is split into fields.
    let (_, rest) = text.rsplit_once(')')?;
    let mut fields = rest.split_whitespace();
    let state = fields.next()?.chars().next()?;
    let parent = fields.next()?.parse().ok()?;
    let group = fields.next()?.parse().ok()?;
    // Fields 6 to 21 sit between the group and the start time.
    let start = fields.nth(16)?.parse().ok()?;
    Some(ProcStat {
        state,
        parent,
        group,
        start,
    })
}

/// The signals among INT, TERM and HUP that `run` was started with ignored, read before
/// `run` sets any handler. Elsewhere than on Linux the disposition cannot be read
/// without unsafe code, so none counts as ignored and all three are caught.
pub fn ignored_signals() -> Result<Ignored, String> {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string(PROC_STATUS)
            .map_err(|err| format!("cannot read {PROC_STATUS}: {err}"))?;
        parse_sig_ign(&status)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(Ignored::default())
    }
}

/// Spawns `command` and waits for it, until `deadline` at most. The caller computes the
/// deadline before anything is spawned, so a time the clock cannot hold is refused while
/// there is still no session to leave behind. A signal in `ignored` is left alone, so the
/// session inherits it ignored, as `nohup` means. `tick` runs between two checks of the
/// session; it cannot fail, so nothing it does stops or fails the session.
///
/// When it returns, by any path, INT, TERM and HUP are as they were before the call: the
/// default action for a caller that did not ignore them, so a long-lived caller is not left
/// deaf to its user's Ctrl-C (DEC-0026). A signal caught at any time before the return,
/// the last poll included, makes the ending `Interrupted`.
pub fn spawn_and_wait(
    command: Command,
    deadline: Option<Instant>,
    ignored: Ignored,
    tick: &mut dyn FnMut(),
) -> Result<Ended, SessionError> {
    spawn_and_wait_with(command, deadline, ignored, Relay::default(), None, tick)
}

/// Signals already raised when a session is spawned: INT, TERM and HUP, one bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Raised(u8);

impl Raised {
    pub const NONE: Self = Self(0);
    pub const INT: Self = Self(1);
    pub const TERM: Self = Self(2);
    pub const HUP: Self = Self(4);

    #[cfg_attr(not(unix), expect(dead_code, reason = "only unix catches signals"))]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The exit code a shell gives a process ended by the first signal raised, INT before
    /// TERM before HUP: 128 and the signal's number. None when nothing is raised.
    pub fn exit_code(self) -> Option<u8> {
        [(Self::INT, 130), (Self::TERM, 143), (Self::HUP, 129)]
            .into_iter()
            .find_map(|(bit, code)| (self.0 & bit.0 != 0).then_some(code))
    }
}

/// What a caller passes to a session besides the signals it catches itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Relay {
    /// Signals raised before the spawn, sent to the session right after it.
    pub raised: Raised,
    /// Whether every signal caught while the session runs is passed to it, as TERM when
    /// the session has no group of its own: `run`, the session of a long-lived caller,
    /// passes a TERM on to its agent and not an interrupt aimed at it alone.
    pub all: bool,
}

/// [`spawn_and_wait`], with signals to pass on. `run` and `checks` use the plain function,
/// which passes none: a long-lived caller that watches signals itself passes what it saw.
pub fn spawn_and_wait_with(
    command: Command,
    deadline: Option<Instant>,
    ignored: Ignored,
    relay: Relay,
    watch: Option<&Watch>,
    tick: &mut dyn FnMut(),
) -> Result<Ended, SessionError> {
    imp::spawn_and_wait(command, deadline, ignored, relay, watch, tick)
}

pub use imp::Watch;

/// The hook the store calls when this process takes or gives back the store lock
/// (DEC-0053). A signal caught while the lock is held does not end the process at once,
/// since that would leave `minifactory.lock` behind and a `git push` still running
/// without the lock: the process ends by that signal once the lock file is gone, unless
/// a `Watch` or a session wait listens, which then decides what the signal means.
pub fn lock_hook(file: &std::path::Path, held: bool) {
    imp::lock_hook(file, held);
}

/// The exit status of a session as `run`'s own: its code, or 128 and the signal that
/// ended it, as a shell reports it.
pub fn exit_code(status: ExitStatus) -> u8 {
    if let Some(code) = status.code() {
        return u8::try_from(code).unwrap_or(1);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return u8::try_from(signal.saturating_add(128)).unwrap_or(1);
        }
    }
    1
}

// A failure a test makes the next poll of a session give, to reach what a failed wait
// does: nothing outside a test can make `try_wait` fail.
#[cfg(test)]
thread_local! {
    static FAIL_NEXT_POLL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes the next poll of a session on this thread fail.
#[cfg(test)]
pub(crate) fn fail_next_poll() {
    FAIL_NEXT_POLL.with(|fail| fail.set(true));
}

// A failure a test makes the next setting of the subreaper give: a real kernel does not
// refuse it.
#[cfg(all(test, target_os = "linux"))]
thread_local! {
    static FAIL_NEXT_SUBREAPER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes the next setting of the subreaper on this thread fail.
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn fail_next_subreaper() {
    FAIL_NEXT_SUBREAPER.with(|fail| fail.set(true));
}

/// Waits for `child` until `deadline`; `None` when the deadline passed first. `tick` runs
/// between two checks, and the session is checked once more after it before the deadline
/// is judged.
fn wait_until(
    child: &mut Child,
    deadline: Option<Instant>,
    mut tick: impl FnMut() -> io::Result<()>,
) -> io::Result<Option<ExitStatus>> {
    loop {
        #[cfg(test)]
        if FAIL_NEXT_POLL.with(|fail| fail.replace(false)) {
            return Err(io::Error::other("the poll failed"));
        }
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        tick()?;
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            // `tick` may have taken long, as a heartbeat pushed to a slow authority: a
            // session that ended meanwhile ended on its own, not by its time.
            return child.try_wait();
        }
        std::thread::sleep(POLL);
    }
}

#[cfg(unix)]
mod imp {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::{Duration, Instant};

    use rustix::io::Errno;
    use rustix::process::{Pid, Signal, kill_process, kill_process_group, test_kill_process_group};
    use signal_hook::SigId;
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

    use super::{Ended, GRACE, Ignored, POLL, Raised, Relay, SessionError, wait_until};

    const SIGNALS: [(i32, Signal, Raised); 3] = [
        (SIGINT, Signal::INT, Raised::INT),
        (SIGTERM, Signal::TERM, Raised::TERM),
        (SIGHUP, Signal::HUP, Raised::HUP),
    ];

    /// Who listens for signals, and the default action for when nobody does.
    ///
    /// signal-hook never puts the default action back once a handler was set, so a signal
    /// would be swallowed for the rest of the process. One action per signal, set the first
    /// time anyone listens, ends the process as the default would while `idle` is true.
    struct Hearing {
        listeners: usize,
        idle: Option<Arc<AtomicBool>>,
        installed: u8,
    }

    static HEARING: Mutex<Hearing> = Mutex::new(Hearing {
        listeners: 0,
        idle: None,
        installed: 0,
    });

    /// Held while a session waits or a [`Watch`] lives: the process catches signals then.
    struct Listener;

    impl Listener {
        fn new(ignored: Ignored) -> io::Result<Self> {
            let mut hearing = HEARING.lock().unwrap_or_else(PoisonError::into_inner);
            let idle = Arc::clone(
                hearing
                    .idle
                    .get_or_insert_with(|| Arc::new(AtomicBool::new(true))),
            );
            for (number, _, bit) in SIGNALS {
                // An inherited ignore stays: setting a handler would replace it.
                if ignored.has(number) || hearing.installed & bit.0 != 0 {
                    continue;
                }
                signal_hook::flag::register_conditional_default(number, Arc::clone(&idle))?;
                hearing.installed |= bit.0;
            }
            hearing.listeners += 1;
            idle.store(false, Ordering::SeqCst);
            Ok(Self)
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            let mut hearing = HEARING.lock().unwrap_or_else(PoisonError::into_inner);
            hearing.listeners = hearing.listeners.saturating_sub(1);
            if hearing.listeners == 0
                && let Some(idle) = &hearing.idle
            {
                idle.store(true, Ordering::SeqCst);
            }
        }
    }

    /// An interrupt, a termination or a hangup, noticed at any moment of a run. The
    /// handlers of a session wait go when it ends; this one stays, so the steps between
    /// sessions see a signal too. A signal the caller started with ignored stays ignored.
    pub struct Watch {
        flags: Vec<(Raised, Arc<AtomicBool>, SigId)>,
        // Dropped after the flags are released.
        _listener: Listener,
    }

    impl Watch {
        pub fn start() -> Result<Self, String> {
            let ignored = super::ignored_signals()?;
            let listener =
                Listener::new(ignored).map_err(|err| format!("cannot catch signals: {err}"))?;
            let mut flags = Vec::new();
            for (number, _, bit) in SIGNALS {
                if ignored.has(number) {
                    continue;
                }
                let flag = Arc::new(AtomicBool::new(false));
                let id = signal_hook::flag::register(number, Arc::clone(&flag))
                    .map_err(|err| format!("cannot catch signal {number}: {err}"))?;
                flags.push((bit, flag, id));
            }
            Ok(Self {
                flags,
                _listener: listener,
            })
        }

        pub fn raised(&self) -> bool {
            !self.pending().is_empty()
        }

        /// The signals caught so far, which stay raised.
        pub fn pending(&self) -> Raised {
            let mut raised = Raised::NONE;
            for (bit, flag, _) in &self.flags {
                if flag.load(Ordering::SeqCst) {
                    raised.0 |= bit.0;
                }
            }
            raised
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            for (_, _, id) in self.flags.drain(..) {
                // false only when it was not registered, which cannot be here.
                signal_hook::low_level::unregister(id);
            }
        }
    }

    /// The listening of the store lock's holder, if the process holds the lock.
    static HOLD: Mutex<Option<Watch>> = Mutex::new(None);

    /// Starts listening when the store lock is taken. When it is given back, the lock
    /// file is already gone: stop listening, and end the process by the first signal
    /// caught meanwhile unless someone else listens, who then owns the signal.
    pub fn lock_hook(_file: &std::path::Path, held: bool) {
        let mut hold = HOLD.lock().unwrap_or_else(PoisonError::into_inner);
        if held {
            if hold.is_none() {
                // When it cannot start, a signal keeps its default action, as before.
                *hold = Watch::start().ok();
            }
            return;
        }
        let Some(watch) = hold.take() else {
            return;
        };
        drop(hold);
        let pending = watch.pending();
        drop(watch);
        let alone = HEARING
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .listeners
            == 0;
        if !alone {
            return;
        }
        if let Some((number, _, _)) = SIGNALS.iter().find(|(_, _, bit)| pending.0 & bit.0 != 0) {
            // Ends the process as the default action would. It returns only when that
            // cannot be done, and the process then goes on as if nothing came.
            signal_hook::low_level::emulate_default_handler(*number).ok();
        }
    }

    /// A signal `run` catches while it waits, so it outlives the session and passes on
    /// its status, and the signal it passes on.
    struct Caught {
        flag: Arc<AtomicBool>,
        id: SigId,
        signal: Signal,
    }

    /// Registering a handler would replace an inherited ignore, and the session would
    /// get the default action back: an ignored signal is neither caught nor forwarded.
    fn catch(ignored: Ignored) -> io::Result<Vec<Caught>> {
        let mut caught = Vec::new();
        for (number, signal, _) in SIGNALS {
            if ignored.has(number) {
                continue;
            }
            let flag = Arc::new(AtomicBool::new(false));
            let id = signal_hook::flag::register(number, Arc::clone(&flag))?;
            caught.push(Caught { flag, id, signal });
        }
        Ok(caught)
    }

    fn release(caught: Vec<Caught>) {
        for each in caught {
            // false only when it was not registered, which cannot be here.
            signal_hook::low_level::unregister(each.id);
        }
    }

    /// A signal to a process or a group that may have ended already.
    fn sent(result: rustix::io::Result<()>) -> io::Result<()> {
        match result {
            Ok(()) | Err(Errno::SRCH) => Ok(()),
            Err(err) => Err(err.into()),
        }
    }

    // A step a test runs after the caller read its watch and before the handlers of the
    // session wait are set: the window of NB-0135.
    #[cfg(test)]
    thread_local! {
        pub static BEFORE_HANDLERS: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
            const { std::cell::RefCell::new(None) };
    }

    #[cfg(test)]
    fn before_handlers() {
        if let Some(step) = BEFORE_HANDLERS.with(|hook| hook.borrow_mut().take()) {
            step();
        }
    }

    /// The process as a child subreaper, for the time a timed session runs (DEC-0036): a
    /// descendant that left the session's group becomes a child of this process once its
    /// parents are gone, instead of a child of init, so a timeout can still find it.
    /// Cleared when dropped, so an untimed session after it adopts nothing.
    #[cfg(target_os = "linux")]
    struct Subreaper {
        set: bool,
    }

    #[cfg(target_os = "linux")]
    impl Subreaper {
        /// Set only when `timed`. A failure is one warning line, and the session runs and
        /// is stopped as without it.
        fn new(timed: bool) -> Self {
            if !timed {
                return Self { set: false };
            }
            #[cfg(test)]
            let refused = super::FAIL_NEXT_SUBREAPER.with(|fail| fail.replace(false));
            #[cfg(not(test))]
            let refused = false;
            let result = if refused {
                Err(Errno::PERM)
            } else {
                rustix::process::set_child_subreaper(Some(rustix::process::getpid()))
            };
            match result {
                Ok(()) => Self { set: true },
                Err(err) => {
                    crate::output::warn_now(&format!(
                        "cannot set the child subreaper, so a descendant of the session that leaves its group is not stopped at the timeout: {err}"
                    ));
                    Self { set: false }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    impl Drop for Subreaper {
        fn drop(&mut self) {
            if self.set
                && let Err(err) = rustix::process::set_child_subreaper(None)
            {
                crate::output::warn_now(&format!("cannot clear the child subreaper: {err}"));
            }
        }
    }

    pub fn spawn_and_wait(
        mut command: Command,
        deadline: Option<Instant>,
        ignored: Ignored,
        relay: Relay,
        watch: Option<&Watch>,
        tick: &mut dyn FnMut(),
    ) -> Result<Ended, SessionError> {
        #[cfg(test)]
        before_handlers();
        let own_group = deadline.is_some();
        if own_group {
            command.process_group(0);
        }
        // Declared first, so it is released after the handlers of this call.
        let _listener = Listener::new(ignored).map_err(SessionError::NotStarted)?;
        let caught = catch(ignored).map_err(SessionError::NotStarted)?;
        // Set before the spawn, cleared when this call returns by any path.
        #[cfg(target_os = "linux")]
        let subreaper = Subreaper::new(own_group);
        // A signal that landed after the caller read its watch and before the handlers
        // above were set reached the watch only, which nobody reads again: read it now,
        // so it is relayed like one raised earlier.
        let relay = Relay {
            raised: Raised(relay.raised.0 | watch.map_or(0, |watch| watch.pending().0)),
            ..relay
        };
        let result = command
            .spawn()
            .map_err(SessionError::NotStarted)
            .and_then(|mut child| {
                // What fails from here on happened after the spawn.
                (|| -> io::Result<Ended> {
                    let pid = Pid::from_child(&child);
                    let mut interrupted = false;
                    // Signals raised before the spawn went to the caller's own group, which did not
                    // hold the child yet: they are sent to it now. Without a group of its own the
                    // child gets TERM, which `run` passes on to its agent whatever was raised.
                    let mut term = false;
                    for (_, signal, bit) in SIGNALS {
                        if relay.raised.0 & bit.0 == 0 {
                            continue;
                        }
                        interrupted = true;
                        if own_group {
                            sent(kill_process_group(pid, signal))?;
                        } else {
                            term = true;
                        }
                    }
                    if term {
                        sent(kill_process(pid, Signal::TERM))?;
                    }
                    let forward = || -> io::Result<()> {
                        for each in &caught {
                            if !each.flag.swap(false, Ordering::SeqCst) {
                                continue;
                            }
                            // Counted whether passed on or not: without a group of its own, the
                            // session got the terminal's interrupt or hangup directly.
                            interrupted = true;
                            if own_group {
                                sent(kill_process_group(pid, each.signal))?;
                            } else if relay.all || each.signal == Signal::TERM {
                                // The terminal already sent an interrupt or a hangup to the whole
                                // foreground group, the session included; a TERM aimed at run alone
                                // is passed on. A caller that cannot tell a terminal's signal from
                                // a `kill`'s passes every one, as TERM: `run` ignores an interrupt
                                // aimed at it alone, and passes a TERM on to its agent.
                                sent(kill_process(pid, Signal::TERM))?;
                            }
                        }
                        tick();
                        Ok(())
                    };
                    let waited = wait_until(&mut child, deadline, forward)?;
                    match waited {
                        Some(status) => {
                            // A signal caught after the last poll is still the user's.
                            for each in &caught {
                                if each.flag.swap(false, Ordering::SeqCst) {
                                    interrupted = true;
                                }
                            }
                            if interrupted {
                                Ok(Ended::Interrupted(status))
                            } else {
                                Ok(Ended::Exited(status))
                            }
                        }
                        None => {
                            #[cfg(target_os = "linux")]
                            let adopting = subreaper.set;
                            stop_group(&mut child, pid, || {
                                #[cfg(target_os = "linux")]
                                if adopting {
                                    reap_zombies(pid)?;
                                }
                                Ok(())
                            })?;
                            // The group is stopped: a descendant that left it, and whose
                            // parents are gone, is a child of this process now.
                            #[cfg(target_os = "linux")]
                            if adopting {
                                sweep(pid)?;
                            }
                            Ok(Ended::TimedOut)
                        }
                    }
                })()
                .map_err(SessionError::NotWaited)
            });
        release(caught);
        result
    }

    /// Stops the session's group: TERM, a grace for it to end, then KILL for what is left.
    /// `reap` runs before each probe of the group: a member that died after its parent is
    /// a zombie of this process under a subreaper, and counts in the group until reaped.
    fn stop_group(
        child: &mut Child,
        group: Pid,
        mut reap: impl FnMut() -> io::Result<()>,
    ) -> io::Result<()> {
        stop(
            GRACE,
            |signal| sent(kill_process_group(group, signal)),
            || {
                // Reaped, the leader no longer counts in its group.
                child.try_wait()?;
                reap()?;
                match test_kill_process_group(group) {
                    Err(Errno::SRCH) => Ok(false),
                    Ok(()) => Ok(true),
                    Err(err) => Err(err.into()),
                }
            },
        )?;
        child.wait()?;
        Ok(())
    }

    /// The children of this process that are not in its own group, with their state, found
    /// in `/proc`: a descendant of the session that left its group, or a member of the
    /// session's group whose parent died, adopted under the subreaper. A child in the
    /// process's own group, such as the `git` of the push thread, is never one, and
    /// `session` is the session's own leader, which `spawn_and_wait` waits for itself.
    #[cfg(target_os = "linux")]
    fn adopted(session: Option<Pid>) -> io::Result<Vec<(Pid, char)>> {
        let me = rustix::process::getpid().as_raw_nonzero().get();
        let mine = rustix::process::getpgrp().as_raw_nonzero().get();
        let mut found = Vec::new();
        for entry in std::fs::read_dir("/proc")? {
            // A process may end between the listing and the read: it is no child then.
            let Ok(entry) = entry else { continue };
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<i32>().ok())
                .and_then(Pid::from_raw)
            else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            let Some(stat) = super::parse_proc_stat(&text) else {
                continue;
            };
            if stat.parent == me && stat.group != mine && Some(pid) != session {
                found.push((pid, stat.state));
            }
        }
        Ok(found)
    }

    /// Whether `pid`, a child of this process, is reaped: by its own pid, so the exit
    /// status of no other child is taken.
    #[cfg(target_os = "linux")]
    fn reaped(pid: Pid) -> io::Result<bool> {
        match rustix::process::waitpid(Some(pid), rustix::process::WaitOptions::NOHANG) {
            Ok(Some(_)) => Ok(true),
            Ok(None) => Ok(false),
            // Not a child, or reaped already.
            Err(Errno::CHILD) => Ok(true),
            Err(err) => Err(err.into()),
        }
    }

    /// Reaps the adopted children that have ended, except `session`.
    #[cfg(target_os = "linux")]
    fn reap_zombies(session: Pid) -> io::Result<()> {
        for (pid, state) in adopted(Some(session))? {
            if state == 'Z' {
                reaped(pid)?;
            }
        }
        Ok(())
    }

    /// Drops from `left` the children that are reaped.
    #[cfg(target_os = "linux")]
    fn reap_left(left: &std::cell::RefCell<Vec<Pid>>) -> io::Result<bool> {
        let mut still = Vec::new();
        for pid in left.borrow().iter() {
            if !reaped(*pid)? {
                still.push(*pid);
            }
        }
        let any = !still.is_empty();
        *left.borrow_mut() = still;
        Ok(any)
    }

    /// TERM, the grace, then KILL for `found`, and reaps them all.
    #[cfg(target_os = "linux")]
    fn stop_adopted(found: &[(Pid, char)]) -> io::Result<()> {
        let left = std::cell::RefCell::new(found.iter().map(|(pid, _)| *pid).collect::<Vec<_>>());
        stop(
            GRACE,
            |signal| {
                for pid in left.borrow().iter() {
                    sent(kill_process(*pid, signal))?;
                }
                Ok(())
            },
            || reap_left(&left),
        )?;
        // KILL was sent to what is left: it ends at once, bar a process the kernel holds.
        let until = Instant::now() + GRACE;
        while reap_left(&left)? {
            if Instant::now() >= until {
                return Err(io::Error::other(
                    "a descendant of the session did not end after KILL",
                ));
            }
            std::thread::sleep(POLL);
        }
        Ok(())
    }

    /// After the group is stopped, stops the adopted children, and the children they leave
    /// orphaned in turn, until none is left. A group that is not empty and holds no adopted
    /// child is a member still ending, before its children are handed over: it is waited
    /// for one grace.
    #[cfg(target_os = "linux")]
    fn sweep(group: Pid) -> io::Result<()> {
        sweep_with(
            GRACE,
            || match test_kill_process_group(group) {
                Err(Errno::SRCH) => Ok(false),
                Ok(()) => Ok(true),
                Err(err) => Err(err.into()),
            },
            || adopted(None),
            stop_adopted,
        )
    }

    /// The loop of [`sweep`], apart from the system: `grace` is how long a group that is not
    /// empty and holds no adopted child is waited for, `group_alive` probes whether the group
    /// holds anything, `adopted` lists the children to stop and `stop_found` stops them.
    #[cfg(target_os = "linux")]
    pub(super) fn sweep_with(
        grace: Duration,
        mut group_alive: impl FnMut() -> io::Result<bool>,
        mut adopted: impl FnMut() -> io::Result<Vec<(Pid, char)>>,
        mut stop_found: impl FnMut(&[(Pid, char)]) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut quiet_since: Option<Instant> = None;
        loop {
            let found = adopted()?;
            if found.is_empty() {
                if !group_alive()? {
                    return Ok(());
                }
                let since = *quiet_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= grace {
                    return Ok(());
                }
                std::thread::sleep(POLL);
                continue;
            }
            quiet_since = None;
            stop_found(&found)?;
        }
    }

    /// The order of [`stop_group`], apart from the system: `signal` sends to the group,
    /// `alive` probes whether anything is left in it.
    pub(super) fn stop(
        grace: Duration,
        mut signal: impl FnMut(Signal) -> io::Result<()>,
        mut alive: impl FnMut() -> io::Result<bool>,
    ) -> io::Result<()> {
        signal(Signal::TERM)?;
        // A clock that cannot hold the grace skips it: KILL comes at once.
        let grace = Instant::now().checked_add(grace);
        while grace.is_some_and(|grace| Instant::now() < grace) {
            // An empty group gets no KILL: its id may already name another group.
            if !alive()? {
                return Ok(());
            }
            std::thread::sleep(POLL);
        }
        signal(Signal::KILL)
    }
}

#[cfg(not(unix))]
mod imp {
    use std::process::Command;
    use std::time::Instant;

    use super::{Ended, Ignored, Raised, Relay, SessionError, wait_until};

    /// Without signals to catch, nothing is ever raised.
    pub struct Watch;

    impl Watch {
        pub fn start() -> Result<Self, String> {
            Ok(Self)
        }

        pub fn raised(&self) -> bool {
            false
        }

        pub fn pending(&self) -> Raised {
            Raised::NONE
        }
    }

    /// Without signals to catch, the lock changes nothing.
    pub fn lock_hook(_file: &std::path::Path, _held: bool) {}

    /// Without process groups, the timeout stops the session's own process only.
    pub fn spawn_and_wait(
        mut command: Command,
        deadline: Option<Instant>,
        _ignored: Ignored,
        _relay: Relay,
        _watch: Option<&Watch>,
        tick: &mut dyn FnMut(),
    ) -> Result<Ended, SessionError> {
        let mut child = command.spawn().map_err(SessionError::NotStarted)?;
        let waited = wait_until(&mut child, deadline, || {
            tick();
            Ok(())
        })
        .map_err(SessionError::NotWaited)?;
        match waited {
            Some(status) => Ok(Ended::Exited(status)),
            None => {
                child.kill().map_err(SessionError::NotWaited)?;
                child.wait().map_err(SessionError::NotWaited)?;
                Ok(Ended::TimedOut)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INT: i32 = 2;
    const TERM: i32 = 15;
    const HUP: i32 = 1;

    fn status(mask: &str) -> String {
        format!(
            "Name:\tminifactory\nSigPnd:\t0000000000000000\nSigBlk:\t0000000000000000\nSigIgn:\t{mask}\nSigCgt:\t0000000000000000\n"
        )
    }

    #[test]
    fn sig_ign_reads_int_and_hup_from_the_mask() {
        // HUP is bit 0, INT bit 1, PIPE (13) bit 12 as Rust's runtime sets it.
        let ignored = parse_sig_ign(&status("0000000000001003")).unwrap();
        assert!(ignored.has(INT));
        assert!(ignored.has(HUP));
        assert!(!ignored.has(TERM));
    }

    #[test]
    fn sig_ign_reads_term_from_the_mask() {
        let ignored = parse_sig_ign(&status("0000000000004000")).unwrap();
        assert!(ignored.has(TERM));
        assert!(!ignored.has(INT));
        assert!(!ignored.has(HUP));
    }

    #[test]
    fn sig_ign_with_none_set_ignores_nothing() {
        let ignored = parse_sig_ign(&status("0000000000000000")).unwrap();
        for number in [INT, TERM, HUP] {
            assert!(!ignored.has(number), "{number}");
        }
    }

    #[test]
    fn a_malformed_sig_ign_line_is_refused_naming_the_file() {
        for mask in ["", "zz", "00000000000000000000", "0x1", "1 2"] {
            let why = parse_sig_ign(&status(mask)).unwrap_err();
            assert!(why.contains("/proc/self/status"), "{mask:?}: {why}");
            assert!(why.contains("SigIgn"), "{mask:?}: {why}");
            assert_eq!(why.lines().count(), 1, "{mask:?}: {why}");
        }
    }

    #[test]
    fn a_missing_sig_ign_line_is_refused_naming_the_file() {
        let why = parse_sig_ign("Name:\tminifactory\n").unwrap_err();
        assert!(why.contains("/proc/self/status"), "{why}");
        assert_eq!(why.lines().count(), 1, "{why}");
    }

    fn stat(rest: &str) -> String {
        rest.to_owned()
    }

    #[test]
    fn proc_stat_reads_state_parent_group_and_start_of_a_plain_name() {
        let text = stat(
            "1234 (sleep) S 1 1234 1234 0 -1 4194560 100 0 0 0 0 0 0 0 20 0 1 0 987654 5000000 100 18446744073709551615 1 1 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0",
        );
        assert_eq!(
            parse_proc_stat(&text),
            Some(ProcStat {
                state: 'S',
                parent: 1,
                group: 1234,
                start: 987_654
            })
        );
    }

    #[test]
    fn proc_stat_reads_after_the_last_parenthesis_of_a_name_that_holds_some() {
        let text = stat(
            "77 (a) (b c) Z 5 6 7 0 -1 4194560 100 0 0 0 0 0 0 0 20 0 1 0 424242 0 0 18446744073709551615",
        );
        assert_eq!(
            parse_proc_stat(&text),
            Some(ProcStat {
                state: 'Z',
                parent: 5,
                group: 6,
                start: 424_242
            })
        );
    }

    #[test]
    fn proc_stat_reads_a_name_with_spaces_and_a_closing_parenthesis() {
        let text = stat("9 (a) (b c) R 2 3 3 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 11 0");
        let read = parse_proc_stat(&text).unwrap();
        assert_eq!(
            (read.state, read.parent, read.group, read.start),
            ('R', 2, 3, 11)
        );
    }

    #[test]
    fn proc_stat_gives_none_for_text_it_cannot_read() {
        let cut = "1234 (sleep) S 1 1234 1234 0 -1 4194560 100 0 0 0 0 0 0 0 20 0 1 0";
        let bad_number = "1234 (sleep) S x 1234 1234 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 5 0";
        let bad_start = "1234 (sleep) S 1 1234 1234 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 -5 0";
        let no_state = "1234 (sleep)";
        for text in [
            "",
            cut,
            bad_number,
            bad_start,
            no_state,
            "no parenthesis S 1 2 3",
        ] {
            assert_eq!(parse_proc_stat(text), None, "{text:?}");
        }
    }

    #[cfg(unix)]
    fn stopped(grace: Duration, alive: bool) -> Vec<i32> {
        let mut sent = Vec::new();
        imp::stop(
            grace,
            |signal| {
                sent.push(signal.as_raw());
                Ok(())
            },
            || Ok(alive),
        )
        .unwrap();
        sent
    }

    #[cfg(unix)]
    #[test]
    fn a_group_found_empty_during_the_grace_gets_no_kill() {
        assert_eq!(stopped(Duration::from_secs(2), false), [TERM]);
    }

    #[cfg(unix)]
    #[test]
    fn a_group_alive_at_the_end_of_the_grace_gets_kill() {
        assert_eq!(stopped(Duration::from_millis(60), true), [TERM, 9]);
    }

    #[cfg(unix)]
    #[test]
    fn a_grace_the_clock_cannot_hold_kills_at_once() {
        assert_eq!(stopped(Duration::MAX, true), [TERM, 9]);
        assert_eq!(stopped(Duration::MAX, false), [TERM, 9]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_child_adopted_while_the_group_is_quiet_is_waited_for_and_stopped() {
        use rustix::process::Pid;
        use std::cell::{Cell, RefCell};
        let begun = Instant::now();
        let stopped_at = Cell::new(None);
        let stopped = RefCell::new(Vec::new());
        let child = Pid::from_raw(4_000_000).unwrap();
        imp::sweep_with(
            Duration::from_secs(2),
            // The group is not empty until its last member is stopped.
            || Ok(stopped_at.get().is_none()),
            // Handed over to this process 300 ms in, less than the grace after the start.
            || {
                let found =
                    begun.elapsed() >= Duration::from_millis(300) && stopped_at.get().is_none();
                Ok(if found {
                    vec![(child, 'S')]
                } else {
                    Vec::new()
                })
            },
            |found| {
                stopped_at.set(Some(begun.elapsed()));
                stopped
                    .borrow_mut()
                    .extend(found.iter().map(|(pid, _)| *pid));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(*stopped.borrow(), [child]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_group_that_stays_quiet_for_the_grace_is_left_alone() {
        let begun = Instant::now();
        imp::sweep_with(
            Duration::from_millis(300),
            || Ok(true),
            || Ok(Vec::new()),
            |_| Err(io::Error::other("nothing was found to stop")),
        )
        .unwrap();
        assert!(begun.elapsed() >= Duration::from_millis(300));
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_does_not_exist_is_not_started() {
        let result = spawn_and_wait(
            Command::new("/no/such/program"),
            None,
            Ignored::default(),
            &mut || {},
        );
        assert!(
            matches!(result, Err(SessionError::NotStarted(_))),
            "{result:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_poll_that_fails_after_the_spawn_is_not_waited() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("ran");
        let mut command = Command::new("sh");
        command.args(["-c", &format!("touch {}", file.display())]);
        fail_next_poll();
        let result = spawn_and_wait(command, None, Ignored::default(), &mut || {});
        assert!(
            matches!(result, Err(SessionError::NotWaited(_))),
            "{result:?}"
        );
        // The program was spawned, and left as it is: it still touches its file.
        let until = Instant::now() + Duration::from_secs(5);
        while !file.exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(file.exists(), "the program was not spawned");
    }

    /// Signal tests run in a child of the test binary, so that a signal reaches no other
    /// test: the test named `child_entry` does the work when `MF_SESSION_CHILD` says so.
    #[cfg(unix)]
    mod children {
        use super::*;
        use std::io::{BufRead, BufReader, Read};
        use std::os::unix::process::ExitStatusExt;
        use std::process::Stdio;

        const MODE: &str = "MF_SESSION_CHILD";
        const FILE: &str = "MF_SESSION_FILE";

        fn quiet() -> Ignored {
            Ignored::default()
        }

        fn sh(script: &str) -> Command {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            command.stdout(Stdio::null()).stderr(Stdio::null());
            command
        }

        /// Whether this process is a child subreaper.
        #[cfg(target_os = "linux")]
        fn subreaper_set() -> bool {
            matches!(rustix::process::child_subreaper(), Ok(Some(_)))
        }

        /// Shell text that writes the pid and the start time of the shell that runs it.
        #[cfg(target_os = "linux")]
        fn record(file: &std::path::Path) -> String {
            format!(
                "echo $$ $(sed 's/.*) //' /proc/$$/stat | cut -d' ' -f20) > {}",
                file.display()
            )
        }

        /// Shell text that waits until every file is written.
        #[cfg(target_os = "linux")]
        fn wait_for(files: &[&std::path::Path]) -> String {
            let missing: Vec<String> = files
                .iter()
                .map(|file| format!("[ ! -s {} ]", file.display()))
                .collect();
            format!("while {}; do sleep 0.05; done", missing.join(" || "))
        }

        /// The pid and start time a detached process recorded.
        #[cfg(target_os = "linux")]
        fn recorded(file: &std::path::Path) -> Option<(i32, u64)> {
            let text = std::fs::read_to_string(file).ok()?;
            let mut words = text.split_whitespace();
            Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
        }

        /// Whether the process a file names is gone, read at once: its entry is absent or
        /// another process's (start time), so a zombie, still in `/proc`, is not gone.
        #[cfg(target_os = "linux")]
        fn gone(file: &std::path::Path) -> bool {
            let Some((pid, start)) = recorded(file) else {
                return false;
            };
            match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
                Err(_) => true,
                Ok(text) => parse_proc_stat(&text).is_none_or(|stat| stat.start != start),
            }
        }

        /// A timed session of an agent script that starts detached processes, in `dir`.
        #[cfg(target_os = "linux")]
        fn detached(case: &str, dir: &std::path::Path) {
            let write = |name: &str, text: String| {
                std::fs::write(dir.join(name), text).unwrap();
            };
            let a = dir.join("a");
            let b = dir.join("b");
            let away = "</dev/null >/dev/null 2>&1 &";
            let mut deadline = Some(Duration::from_secs(1));
            let mut files = vec![a.clone()];
            let agent = match case {
                "setsid" => {
                    write("det.sh", format!("{}; exec sleep 30", record(&a)));
                    format!(
                        "setsid sh {}/det.sh {away}\n{}\nsleep 30",
                        dir.display(),
                        wait_for(&[&a])
                    )
                }
                "setpgid" => {
                    write("det.sh", format!("{}; exec sleep 30", record(&a)));
                    format!(
                        "set -m\nsh {}/det.sh {away}\n{}\nsleep 30",
                        dir.display(),
                        wait_for(&[&a])
                    )
                }
                "deaf" => {
                    write(
                        "det.sh",
                        format!("trap '' TERM; {}; exec sleep 30", record(&a)),
                    );
                    format!(
                        "setsid sh {}/det.sh {away}\n{}\nsleep 30",
                        dir.display(),
                        wait_for(&[&a])
                    )
                }
                "nested" => {
                    write("inner.sh", format!("{}; exec sleep 30", record(&b)));
                    write(
                        "outer.sh",
                        format!(
                            "setsid sh {}/inner.sh {away}\n{}\nwait",
                            dir.display(),
                            record(&a)
                        ),
                    );
                    files.push(b.clone());
                    format!(
                        "setsid sh {}/outer.sh {away}\n{}\nsleep 30",
                        dir.display(),
                        wait_for(&[&a, &b])
                    )
                }
                "orphan" => {
                    files.clear();
                    "(sleep 30 &)\nsleep 30".to_owned()
                }
                "untimed" => {
                    deadline = None;
                    write("det.sh", format!("{}; exec sleep 30", record(&a)));
                    format!(
                        "setsid sh {}/det.sh {away}\n{}",
                        dir.display(),
                        wait_for(&[&a])
                    )
                }
                other => panic!("unknown case {other}"),
            };
            let started = Instant::now();
            let result = spawn_and_wait(
                sh(&agent),
                deadline.map(|left| Instant::now() + left),
                quiet(),
                &mut || {},
            );
            let ms = started.elapsed().as_millis();
            let all_gone = files.iter().all(|file| gone(file));
            if case == "untimed" {
                let alive = !all_gone;
                if let Some((pid, _)) = recorded(&a)
                    && let Some(pid) = rustix::process::Pid::from_raw(pid)
                {
                    assert!(
                        rustix::process::kill_process(pid, rustix::process::Signal::KILL).is_ok()
                    );
                }
                say(&format!("{} alive={alive}", ended(result)));
            } else {
                say(&format!("{} gone={all_gone} ms={ms}", ended(result)));
            }
        }

        /// A child of this process in its own group, spawned by another thread while the
        /// session runs, and waited for by its own pid after the call.
        #[cfg(target_os = "linux")]
        fn other_thread() {
            let (send, receive) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                let mut sleep = Command::new("sleep");
                sleep.arg("3").stdout(Stdio::null()).stderr(Stdio::null());
                assert!(send.send(sleep.spawn()).is_ok());
            });
            let result = spawn_and_wait(
                sh("sleep 30"),
                Some(Instant::now() + Duration::from_secs(1)),
                quiet(),
                &mut || {},
            );
            let waited = receive
                .recv()
                .unwrap()
                .and_then(|mut other| other.wait())
                .map(|status| status.success());
            say(&format!("{} wait={waited:?}", ended(result)));
        }

        fn say(what: &str) {
            println!("{what}");
        }

        fn ended(result: Result<Ended, SessionError>) -> String {
            match result {
                Ok(Ended::Exited(_)) => "Exited".to_owned(),
                Ok(Ended::TimedOut) => "TimedOut".to_owned(),
                Ok(Ended::Interrupted(status)) => {
                    format!("Interrupted sig={:?}", status.signal())
                }
                Err(err) => format!("error {err}"),
            }
        }

        /// Not a test of its own: the body of the children below.
        #[test]
        fn child_entry() {
            let Ok(mode) = std::env::var(MODE) else {
                return;
            };
            #[cfg(target_os = "linux")]
            {
                let dir = std::env::var(FILE).unwrap_or_default();
                if let Some(case) = mode.strip_prefix("detached-") {
                    detached(case, std::path::Path::new(&dir));
                    return;
                }
                if mode == "other-thread" {
                    other_thread();
                    return;
                }
            }
            match mode.as_str() {
                "twice" => {
                    for _ in 0..2 {
                        let result =
                            spawn_and_wait(Command::new("true"), None, quiet(), &mut || {});
                        say(&ended(result));
                    }
                    say("ready");
                    std::thread::sleep(Duration::from_secs(5));
                    say("survived");
                }
                "last-poll" => {
                    let mut raised = false;
                    let result = spawn_and_wait(sh("sleep 0.05"), None, quiet(), &mut || {
                        if !raised {
                            raised = true;
                            let me = rustix::process::getpid();
                            assert!(
                                rustix::process::kill_process(me, rustix::process::Signal::INT)
                                    .is_ok()
                            );
                            // The session ends while this tick is still running.
                            std::thread::sleep(Duration::from_millis(300));
                        }
                    });
                    say(&ended(result));
                }
                "pre-raised" => {
                    let file = std::env::var(FILE).unwrap_or_default();
                    let script = format!(
                        "trap 'echo TERM > {file}; exit 0' TERM; sleep 3 >/dev/null 2>&1 & wait"
                    );
                    let started = Instant::now();
                    let relay = Relay {
                        raised: Raised::INT,
                        all: false,
                    };
                    let result =
                        spawn_and_wait_with(sh(&script), None, quiet(), relay, None, &mut || {});
                    say(&format!(
                        "{} in {:?}",
                        ended(result),
                        started.elapsed() < Duration::from_secs(2)
                    ));
                }
                "window" => {
                    let file = std::env::var(FILE).unwrap_or_default();
                    let script = format!(
                        "trap 'echo TERM > {file}; exit 0' TERM; sleep 3 >/dev/null 2>&1 & wait"
                    );
                    let started = Instant::now();
                    let watch = Watch::start().unwrap();
                    // What a caller read before the call: nothing yet.
                    let relay = Relay {
                        raised: watch.pending(),
                        all: false,
                    };
                    super::super::imp::BEFORE_HANDLERS.with(|hook| {
                        *hook.borrow_mut() = Some(Box::new(|| {
                            assert!(
                                signal_hook::low_level::raise(signal_hook::consts::SIGINT).is_ok()
                            );
                        }));
                    });
                    let result = spawn_and_wait_with(
                        sh(&script),
                        None,
                        quiet(),
                        relay,
                        Some(&watch),
                        &mut || {},
                    );
                    say(&format!(
                        "{} in {:?}",
                        ended(result),
                        started.elapsed() < Duration::from_secs(2)
                    ));
                }
                #[cfg(target_os = "linux")]
                "reaper-exits" | "reaper-times-out" | "reaper-untimed" => {
                    let (script, deadline) = match mode.as_str() {
                        "reaper-exits" => ("sleep 0.2", Some(Duration::from_secs(10))),
                        "reaper-times-out" => ("sleep 30", Some(Duration::from_millis(300))),
                        _ => ("sleep 0.2", None),
                    };
                    let mut during = false;
                    let result = spawn_and_wait(
                        sh(script),
                        deadline.map(|left| Instant::now() + left),
                        quiet(),
                        &mut || during |= subreaper_set(),
                    );
                    say(&format!(
                        "{} during={during} after={}",
                        ended(result),
                        subreaper_set()
                    ));
                }
                #[cfg(target_os = "linux")]
                "reaper-fails" => {
                    let file = std::env::var(FILE).unwrap_or_default();
                    fail_next_subreaper();
                    let result = spawn_and_wait(
                        sh(&format!("echo $$ > {file}; sleep 30")),
                        Some(Instant::now() + Duration::from_millis(500)),
                        quiet(),
                        &mut || {},
                    );
                    let leader = std::fs::read_to_string(&file).unwrap_or_default();
                    let gone = leader
                        .trim()
                        .parse::<i32>()
                        .ok()
                        .and_then(rustix::process::Pid::from_raw)
                        .is_some_and(|pid| {
                            rustix::process::test_kill_process_group(pid)
                                == Err(rustix::io::Errno::SRCH)
                        });
                    say(&format!(
                        "{} group_gone={gone} after={}",
                        ended(result),
                        subreaper_set()
                    ));
                }
                other => panic!("unknown mode {other}"),
            }
        }

        fn child(mode: &str, file: &str) -> std::process::Child {
            child_with(mode, file, Stdio::null())
        }

        fn child_with(mode: &str, file: &str, stderr: Stdio) -> std::process::Child {
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "session::tests::children::child_entry",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(MODE, mode)
                .env(FILE, file)
                .stdout(Stdio::piped())
                .stderr(stderr)
                .spawn()
                .unwrap()
        }

        #[test]
        fn a_second_interrupt_ends_a_caller_that_has_waited_for_two_sessions() {
            let mut child = child("twice", "");
            let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
            let started = Instant::now();
            loop {
                let line = lines.next().unwrap().unwrap();
                if line == "ready" {
                    break;
                }
            }
            let me = rustix::process::Pid::from_child(&child);
            assert!(rustix::process::kill_process(me, rustix::process::Signal::INT).is_ok());
            let status = child.wait().unwrap();
            assert_eq!(status.signal(), Some(2), "{status:?}");
            assert!(started.elapsed() < Duration::from_secs(4));
        }

        fn output_of(mut child: std::process::Child) -> String {
            let mut text = String::new();
            child
                .stdout
                .take()
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            child.wait().unwrap();
            text
        }

        #[test]
        fn a_signal_caught_after_the_last_poll_gives_interrupted() {
            let text = output_of(child("last-poll", ""));
            assert!(text.contains("Interrupted"), "{text}");
        }

        #[test]
        fn a_signal_raised_after_the_caller_read_its_watch_and_before_the_handlers_reaches_the_child()
         {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("got");
            let text = output_of(child("window", file.to_str().unwrap()));
            let got = file.exists() || text.contains("sig=Some(15)");
            assert!(text.contains("Interrupted"), "{text}");
            assert!(
                text.contains("in true"),
                "the child waited for its sleep: {text}"
            );
            assert!(got, "the child never got the signal: {text}");
        }

        #[test]
        fn a_signal_raised_before_the_spawn_reaches_the_child() {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("got");
            let text = output_of(child("pre-raised", file.to_str().unwrap()));
            // The child may be killed by it before its trap is set: it got it either way.
            let got = file.exists() || text.contains("sig=Some(15)");
            assert!(text.contains("Interrupted"), "{text}");
            assert!(
                text.contains("in true"),
                "the child waited for its sleep: {text}"
            );
            assert!(got, "the child never got the signal: {text}");
        }

        // MIS-0053 milestone 2.
        #[cfg(target_os = "linux")]
        #[test]
        fn a_timed_session_that_exits_in_time_runs_under_a_subreaper_cleared_after() {
            let text = output_of(child("reaper-exits", ""));
            assert!(text.contains("Exited during=true after=false"), "{text}");
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_timed_session_that_times_out_runs_under_a_subreaper_cleared_after() {
            let text = output_of(child("reaper-times-out", ""));
            assert!(text.contains("TimedOut during=true after=false"), "{text}");
        }

        // Guards preserved behaviour: it passes before the change too.
        #[cfg(target_os = "linux")]
        #[test]
        fn an_untimed_session_never_runs_under_a_subreaper() {
            let text = output_of(child("reaper-untimed", ""));
            assert!(text.contains("Exited during=false after=false"), "{text}");
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_subreaper_that_cannot_be_set_is_one_warning_line_and_the_session_is_stopped_as_before()
        {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("pid");
            let mut child = child_with("reaper-fails", file.to_str().unwrap(), Stdio::piped());
            let mut err = String::new();
            child
                .stderr
                .take()
                .unwrap()
                .read_to_string(&mut err)
                .unwrap();
            let text = output_of(child);
            assert!(
                text.contains("TimedOut group_gone=true after=false"),
                "{text}"
            );
            assert_eq!(err.lines().count(), 1, "{err}");
            assert!(err.contains("subreaper"), "{err}");
        }

        // MIS-0053 milestone 3.
        #[cfg(target_os = "linux")]
        fn detached_run(case: &str) -> String {
            let dir = tempfile::tempdir().unwrap();
            output_of(child(
                &format!("detached-{case}"),
                dir.path().to_str().unwrap(),
            ))
        }

        #[cfg(target_os = "linux")]
        fn millis(text: &str) -> u128 {
            let word = text.split("ms=").nth(1).unwrap_or("");
            word.split_whitespace()
                .next()
                .and_then(|ms| ms.parse().ok())
                .unwrap_or_else(|| panic!("no ms in {text}"))
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_descendant_that_called_setsid_is_gone_when_the_timeout_returns() {
            let text = detached_run("setsid");
            assert!(text.contains("TimedOut gone=true"), "{text}");
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_descendant_in_a_group_of_its_own_is_gone_when_the_timeout_returns() {
            let text = detached_run("setpgid");
            assert!(text.contains("TimedOut gone=true"), "{text}");
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_detached_descendant_that_ignores_term_is_killed_after_the_grace() {
            let text = detached_run("deaf");
            assert!(text.contains("TimedOut gone=true"), "{text}");
            let ms = millis(&text);
            assert!((3000..8000).contains(&ms), "{ms} ms: {text}");
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn a_detached_descendant_of_a_detached_descendant_is_gone_too() {
            let text = detached_run("nested");
            assert!(text.contains("TimedOut gone=true"), "{text}");
        }

        // Fails on the old code where init is slow to reap the orphan, as here.
        #[cfg(target_os = "linux")]
        #[test]
        fn a_group_with_a_member_orphaned_inside_it_is_not_waited_the_whole_grace() {
            let text = detached_run("orphan");
            assert!(text.contains("TimedOut gone=true"), "{text}");
            let ms = millis(&text);
            assert!(ms < 2500, "{ms} ms: {text}");
        }

        // Guards preserved behaviour: it passes on the old code too.
        #[cfg(target_os = "linux")]
        #[test]
        fn a_child_of_the_caller_in_its_own_group_keeps_its_exit_status() {
            let text = output_of(child("other-thread", ""));
            assert!(text.contains("TimedOut wait=Ok(true)"), "{text}");
        }

        // Guards preserved behaviour: it passes on the old code too.
        #[cfg(target_os = "linux")]
        #[test]
        fn without_a_deadline_a_detached_descendant_is_left_running() {
            let text = detached_run("untimed");
            assert!(text.contains("Exited alive=true"), "{text}");
        }
    }
}
