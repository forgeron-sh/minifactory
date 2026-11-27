+++
id = "DEC-0036"
title = "On Linux, run makes itself the subreaper of its session, so the timeout also stops detached descendants; other platforms accept the risk"
status = "accepted"
kind = "architecture"
+++

## Context

With `--timeout`, `run` starts the session in a process group of its own. At the deadline it sends TERM to that group, waits a grace, then sends KILL to what is left (`stop_group`, `crates/minifactory-cli/src/session.rs`).

A descendant that calls `setsid` or `setpgid` leaves that group and escapes the timeout (NB-0049). Agent CLIs often start their tool shells detached so they can kill them by group, so this may be common with real agents.

Two mechanisms catch such a descendant. A cgroup holds every descendant, but it needs a delegated cgroup tree and differs from one system to another. `PR_SET_CHILD_SUBREAPER` is a Linux `prctl`. It makes an orphaned descendant the child of `run` instead of the system's init, so `run` can find it and stop it.

`rustix`, already a dependency of the CLI on Unix with the `process` feature, exposes it as `rustix::process::set_child_subreaper` on Linux and Android (version 1.1.6 in `Cargo.lock`). It needs no new crate, no new feature and no unsafe code.

The supervising agent recommended the subreaper on Linux only. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

- On Linux, `run` sets itself as a child subreaper before it spawns a session with a timeout.
- At the deadline, `run` stops the session's group as today. A descendant detached from the group becomes a child of `run` once its parents are gone. `run` then gives each of its remaining children the same order as the group: TERM, the grace, then KILL. It reaps them, until it has no child left.
- A failure to set the subreaper is one warning line. The session still runs, with today's protection.
- On macOS and Windows nothing changes. A detached descendant can outlive the timeout there. The risk is accepted and written in `run`'s help for `--timeout`.

## Consequences

- On Linux, a timeout stops every descendant of the session, detached or not. A process the session has another program start for it, such as a daemon manager, is no descendant and is not caught.
- `orchestrate` launches each session through the `run` binary, so its sessions get the same protection.
- `run` reaps the orphans it adopts. A subreaper that did not would leave zombies.
- Implementation is a later dedicated mission, in `session.rs`, with a test on Linux of a descendant that calls `setsid` and is stopped at the timeout. NB-0049 is settled by it.
