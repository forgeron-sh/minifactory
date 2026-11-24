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
const GRACE: Duration = Duration::from_secs(2);

/// How a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// On its own, or by a signal: its exit status.
    Exited(ExitStatus),
    /// Its time was up: it was stopped with its children.
    TimedOut,
}

/// Spawns `command` and waits for it, until `deadline` at most. The caller computes the
/// deadline before anything is spawned, so a time the clock cannot hold is refused while
/// there is still no session to leave behind.
pub fn spawn_and_wait(command: Command, deadline: Option<Instant>) -> io::Result<Ended> {
    imp::spawn_and_wait(command, deadline)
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

/// Waits for `child` until `deadline`; `None` when the deadline passed first. `tick` runs
/// between two checks.
fn wait_until(
    child: &mut Child,
    deadline: Option<Instant>,
    mut tick: impl FnMut() -> io::Result<()>,
) -> io::Result<Option<ExitStatus>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        tick()?;
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return Ok(None);
        }
        std::thread::sleep(POLL);
    }
}

#[cfg(unix)]
mod imp {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use rustix::io::Errno;
    use rustix::process::{Pid, Signal, kill_process, kill_process_group, test_kill_process_group};
    use signal_hook::SigId;
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

    use super::{Ended, GRACE, POLL, wait_until};

    /// A signal `run` catches while it waits, so it outlives the session and passes on
    /// its status, and the signal it passes on.
    struct Caught {
        flag: Arc<AtomicBool>,
        id: SigId,
        signal: Signal,
    }

    fn catch() -> io::Result<Vec<Caught>> {
        let mut caught = Vec::new();
        for (number, signal) in [
            (SIGINT, Signal::INT),
            (SIGTERM, Signal::TERM),
            (SIGHUP, Signal::HUP),
        ] {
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

    pub fn spawn_and_wait(mut command: Command, deadline: Option<Instant>) -> io::Result<Ended> {
        let own_group = deadline.is_some();
        if own_group {
            command.process_group(0);
        }
        let caught = catch()?;
        let result = command.spawn().and_then(|mut child| {
            let pid = Pid::from_child(&child);
            let forward = || -> io::Result<()> {
                for each in &caught {
                    if !each.flag.swap(false, Ordering::SeqCst) {
                        continue;
                    }
                    if own_group {
                        sent(kill_process_group(pid, each.signal))?;
                    } else if each.signal == Signal::TERM {
                        // The terminal already sent an interrupt or a hangup to the whole
                        // foreground group, the session included; a TERM aimed at run alone
                        // is passed on.
                        sent(kill_process(pid, each.signal))?;
                    }
                }
                Ok(())
            };
            match wait_until(&mut child, deadline, forward)? {
                Some(status) => Ok(Ended::Exited(status)),
                None => {
                    stop_group(&mut child, pid)?;
                    Ok(Ended::TimedOut)
                }
            }
        });
        release(caught);
        result
    }

    /// Stops the session's group: TERM, a grace for it to end, then KILL for what is left.
    fn stop_group(child: &mut Child, group: Pid) -> io::Result<()> {
        sent(kill_process_group(group, Signal::TERM))?;
        // A clock that cannot hold the grace skips it: KILL comes at once.
        let grace = Instant::now().checked_add(GRACE);
        while grace.is_some_and(|grace| Instant::now() < grace) {
            // Reaped, the leader no longer counts in its group.
            child.try_wait()?;
            match test_kill_process_group(group) {
                Err(Errno::SRCH) => break,
                Ok(()) => std::thread::sleep(POLL),
                Err(err) => return Err(err.into()),
            }
        }
        sent(kill_process_group(group, Signal::KILL))?;
        child.wait()?;
        Ok(())
    }
}

#[cfg(not(unix))]
mod imp {
    use std::io;
    use std::process::Command;
    use std::time::Instant;

    use super::{Ended, wait_until};

    /// Without process groups, the timeout stops the session's own process only.
    pub fn spawn_and_wait(mut command: Command, deadline: Option<Instant>) -> io::Result<Ended> {
        let mut child = command.spawn()?;
        match wait_until(&mut child, deadline, || Ok(()))? {
            Some(status) => Ok(Ended::Exited(status)),
            None => {
                child.kill()?;
                child.wait()?;
                Ok(Ended::TimedOut)
            }
        }
    }
}
