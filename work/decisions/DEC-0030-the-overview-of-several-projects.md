+++
id = "DEC-0030"
title = "The hypervision: minifactory overview, one read-only screen over the projects listed in a user file, one line each, opening each project's view"
status = "accepted"
amended_by = ["DEC-0100", "DEC-0104", "DEC-0110"]
kind = "architecture"
+++

## Context

DEC-0019 point 2 asks for the hypervision: "the same view across several local repositories in one terminal, moving between projects with the arrow keys, with an overview of all of them. It may be a separate command or binary."

What exists:
- `minifactory view` (DEC-0027, MIS-0038) shows one repository: what runs, what waits on the human, what is queued, what was done.
- It acts on what waits, one confirmed key at a time (DEC-0028, MIS-0040).
- DEC-0028 keeps `view --read-only` "for a screen left open where no one should act, such as the hypervision".
- The orchestrator runs on the human's machine, in the foreground, one per repository (DEC-0021).
- The store's readers take no lock. Only writers, and sends to the authority, hold the store-wide lock (`minifactory-store/src/lock.rs`).

`docs/direction.fr.md` sketches a supervision app that keeps a list of repositories, fetches `refs/minifactory/*` or reads them through the GitHub API, and starts read-only. DEC-0019 narrows it to local repositories and a terminal. Where the two differ, DEC-0019 wins.

Before a mission can be written, these choices are needed:
- the command;
- how projects are listed;
- what is read from each, and how often;
- what the screen shows, and how to reach one project;
- whether it acts;
- what happens when one project cannot be read;
- what stays out.

## Choice

**Command.** `minifactory overview`, a subcommand of the same binary.
- It reuses the view's screen, its loop and its terminal handling, so a second binary gains nothing.
- It works from any directory: it does not open the repository of the current directory.

**The list of projects.** One TOML file per user and machine, `projects.toml`, in the directory of `agent.toml` (DEC-0013):
- `$XDG_CONFIG_HOME/minifactory/projects.toml` when `XDG_CONFIG_HOME` is an absolute path, else `$HOME/.config/minifactory/projects.toml`;
- `%APPDATA%\minifactory\projects.toml` on Windows.

Its format:

```toml
[[projects]]
path = "/home/me/src/app"   # absolute; a directory inside the repository
name = "app"                # optional; the last component of path by default
```

- The order of the file is the order of the screen.
- A relative path, an unknown key, or two projects with the same name refuse the whole file with one line that names the file and the entry.
- A missing file, or one with no project, is refused with one line that names the path and shows the format.
- The file is read once, at start. A change needs a restart.
- No option or variable of Minifactory moves the file, as for `agent.toml`.
- Minifactory never writes the file. The human edits it.

Why a file: the list belongs to a person and a machine, like the agent command. Paths on the command line would be retyped at each start.

**What is read.** The local refs of each project, nothing else.
- Each project's store is opened from its path at every reading, and read as `view` reads it: the same function, so the overview never disagrees with `view` or `inbox`.
- No fetch, no push, no `sync`, no network. A fetch writes tracking refs and takes the store lock: a screen that only reads must not do that. And the orchestrator runs on this machine (DEC-0021), so the local refs are the live ones.
- A project orchestrated elsewhere shows what its last `minifactory sync` here brought.
- No lock is taken. A write in progress in a project may be read half done, as `view` already accepts. The next reading shows the end state.

**Refresh.** Every two seconds, as `view` (DEC-0027), and on `r`. The projects are read one after the other, on the loop's thread. No thread, no daemon.

**The overview screen.**
- A header: `minifactory overview`, the number of projects, the time of the last reading.
- One line per project: its name, the number of sessions running, of items waiting on the human, of queued missions, the strays when there are any, and its path.
- A project that cannot be read shows its name, `unreadable`, the error and its cause on one line, and its path. Every other project is read and shown as usual. Causes in this set: the path does not exist, it is not in a git repository, the store fails to read.
- Keys: up and down move, Enter opens the selected project, `r` reads now, `q` quits, Ctrl-C asks to quit (below).

**Opening a project.** Enter shows that project's `view` screen, read-only, over that project's store.
- It is the view's own screen and keys, with `--read-only`'s behaviour.
- Its detail screen reads from that project's store, never from the directory the overview was started in.
- `q` leaves it and comes back to the overview.
- Ctrl-C asks to quit the whole tool, as at the overview (below).
- An unreadable project does not open. The status line repeats its error.
- An error while a project is open closes it and comes back to the overview, with the error on the status line.

**Read-only.** The overview binds no act, in its own screen and in a project's screen.
- DEC-0028 names the hypervision as the use of `--read-only`, and the direction says "read-only first".
- A screen over many projects makes a key on the wrong project easy. Acting stays in `minifactory view`, run in that project.
- Acting from the overview is a later decision. `Act::run` already takes a store, so it would be small.

**Without a terminal.** When stdout is not a terminal, or with `--json`, `overview` prints the overview once and exits 0, one line per project, with the same words as the screen.
- The `--json` value is one object per project: name, path, counts, and the error when unreadable.
- `view` refuses without a terminal. `overview` prints instead, because a list of counts is useful in a script and makes the command testable end to end without a pseudo-terminal (NB-0143).

**Ctrl-C quits the tool, after a confirmation.** Set by the human on 2026-11-27.
- Ctrl-C, at the overview or in an opened project, shows one confirmation line: `Quit minifactory overview? Ctrl-C again or y to quit, any other key to stay.`
- A second Ctrl-C, or `y`, gives the terminal back and ends the overview with code 0, as `q` at the overview does. Any other key, Esc included, removes the line and changes nothing.
- Why: Ctrl-C means "leave the tool" in a terminal. Going back one level would surprise; quitting at once would lose the screen on a slip, so one confirmation, which a double Ctrl-C passes quickly.
- `minifactory view` alone keeps DEC-0027's behaviour: Ctrl-C quits at once.
- A real SIGINT (not the key read in raw mode) is a signal, below.

**Signals.** As `view`: TERM, HUP and INT restore the terminal and end the overview with `run`'s exit codes (DEC-0026, DEC-0028).

**What stays out.**
- Acts, in the overview and in an opened project.
- Fetching or syncing a project, a webhook, the GitHub API.
- Running, stopping or launching a session or the orchestrator in any project.
- Remote machines: a project is a local path.
- A web board (DEC-0019 point 3).
- Commands that edit `projects.toml`.
- Detecting two entries that are worktrees of one repository: both are shown, with the same counts.

## Consequences

- One mission builds the overview: the file, the reading per project, the printed form, the screen and opening a project.
- `read::board` and `read::show` gain a variant that takes an opened store, as the commands of DEC-0028 did. Their output does not change.
- The view's detail is read from the store of the screen, not from the process directory. `view`'s own behaviour does not change.
- With many projects, or a slow disk, one reading pass may take longer than two seconds. The screen then refreshes less often. Accepted until it is seen.
- A later decision may add fetching from the authority, acts, or a project that only exists on a remote.
