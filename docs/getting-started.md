# Getting started

This guide takes a git project from nothing to a mission merged by local agents. Every command below was run against the binary of this repository on Linux; where something was not run, the guide says so.

## 1. Install

```sh
cargo install --path crates/minifactory-cli
minifactory --version        # minifactory 0.1.0
```

`cargo install` puts the binary in `~/.cargo/bin`. That folder must be on `PATH` for you and for the agents: an agent declares its steps by calling `minifactory` itself.

## 2. Set up a project

Minifactory keeps its state on a server (DEC-0109): a Minifactory server holds every project's records, drives and logs, and the CLI reads and writes them with the token of the person or session that runs it. Git keeps only the code.

This is the setup for one person on one machine. For a server your team shares, with TLS, backups and a release binary or image, follow [self-hosting.md](self-hosting.md).

Start a server on loopback, create a project and a human token, then connect the repository:

```sh
minifactory-server init ./factory          # prints the owner token, once
minifactory-server --data ./factory serve &   # listens on 127.0.0.1 as server.toml says
minifactory-server --data ./factory project create demo
minifactory-server --data ./factory token mint --kind human --name me --project demo   # prints a token, once
cd demo                                    # a git repository with at least one commit
minifactory login http://127.0.0.1:8080  # reads the token on stdin, checks it, keeps it in the system keyring
minifactory project add http://127.0.0.1:8080/p/demo
minifactory init
```

`project add <url>` checks `/health` and the protocol version of the server before it writes anything, then records the address in the git config (`minifactory.server`) and in `projects.toml`. When the server is unreachable, is not a Minifactory server or speaks another protocol, it fails with one line and writes nothing. `login <url>` checks the token against the server and keeps it with the system keyring; `MINIFACTORY_TOKEN` in the environment wins over the stored token, and is how a session or a CI job is given its own. A command that cannot reach the server fails with one line that names the address, never with a partial write.

`init` adds `/.minifactory/` to `.git/info/exclude`, since drives and worktrees live there and never in the history, writes `.minifactory/rules.toml` when it is missing, and creates the project drive (DEC-0052): one drive of scope `project`, named `project`, unless the project already has a drive of that scope, so running it again creates nothing more. In a repository that is not yet a project of a server it does the rest and says that the drive was not created.

### Checks

A merge is refused without `.minifactory/checks.toml` (DEC-0023); `run` merges, so it needs the file too. Each check is a program and its arguments, run without a shell, and all must exit 0:

```toml
[[check]]
name = "test"
command = ["cargo", "test"]
timeout_seconds = 600
```

Since `.minifactory/` is excluded, add it with `git add -f .minifactory/checks.toml`, then commit. `minifactory checks` runs the same list in the current directory; the log of each check goes to `.minifactory/checks/<name>.log`.

### Rules

`minifactory init` writes `.minifactory/rules.toml` when it is missing: three example rules (DEC-0050), every line commented out, so nothing runs until you take the `# ` off a rule and set its values. A file already there is never touched. A repository with no file, or with a file of comments, has no rules.

Each rule is a `[[rule]]` table. `name` is unique. `types` lists the note types it counts (`debt`, `defect`, `risk`, `note`, `trap`, `alert`, `question`) and `status` their statuses. It narrows with `scope`, the properties of the type (`priority`, `severity`, `effort`, `evidence`, `actor`, `level`, `blocking`), `files` (globs over the notes' code links) and `missions_since` (missions done since the note was written). `group = "file"` counts the notes per file. `at_least` is the number of notes that fires it. Exactly one action table says what it writes, each of which waits on you:

- `[rule.propose]` (over debts and defects only): a `draft` mission, with `title`, `lane`, `difficulty` and `model`. It links its notes; when the reviewer finds it valid, they are set `fixed`.
- `[rule.alert]`: a `raised` alert at the project scope, with `title` and `level`.
- `[rule.inbox]`: an `open` question that blocks nothing, with `title`, listed by `minifactory status`.

The rules run once after `note write`, `question ask`, `review valid` and `review not-valid`, and nothing else. A note counts once: while a mission, an alert or a question of the same rule is open for it, it is not proposed again. The command's own write is never undone by a rule that fails: the output says which proposal did not run and why. `minifactory rules check` writes nothing and lists, for each rule, what it would do now. Rules are read from the worktree a command runs in, so `git add -f .minifactory/rules.toml` to give a mission's worktree the same rules. No rule validates a mission, acknowledges an alert or answers a question: those stay yours.

A `[steward]` table with `every = N` in the same file makes `minifactory orchestrate` launch one steward session, as `minifactory run --steward` does, between two missions: once N missions have reached `done` since the last steward session ended, or since the first mission when none has. `every` is its only key. A steward session that runs blocks the launch, and the count starts again when it ends, whatever way it ends. `minifactory rules check` prints a `steward` line: `steward every <N> done <K> launch yes`, `launch no`, or `launch no running <session>`. Only `orchestrate` launches one by itself; `minifactory run --steward` launches one by hand. Without the table nothing is launched and the output is as it was.

### AGENTS.md

`minifactory agents` writes `AGENTS.md` at the root of the working tree: the title and body of each accepted decision, in identifier order. It is what the agents read to know what is settled. It installs nothing else: no skill and no prompt. Run it after each accepted decision and commit the file, since a mission's worktree is made from the base branch and only sees what is committed. `minifactory agents --check` writes nothing and exits 1 when the file is missing or stale.

The skills in this repository's `.claude/skills/` are not installed by any command. They are written for this repository's own file-based flow (`mission.md`, `report.md`), not for the CLI. The method of each role for a project that runs on Minifactory is in the binary: `minifactory instructions <role>` prints it, and the agent's prompt below points to it.

## 3. Configure the agent

`run` launches the program named in `agent.toml` (DEC-0013). The file is per user and per machine, never in a repository:

| System | Path |
| --- | --- |
| Linux, macOS | `$XDG_CONFIG_HOME/minifactory/agent.toml` when `XDG_CONFIG_HOME` is an absolute path, else `$HOME/.config/minifactory/agent.toml` |
| Windows | `%APPDATA%\minifactory\agent.toml` |

No option or variable of Minifactory moves it. A path that falls inside the working tree is refused (DEC-0033), because a session writes its tree and could rewrite the command of the next session:

```
minifactory: cannot run MIS-0001 as coder: the configuration …/demo/.minifactory/minifactory/agent.toml is placed by XDG_CONFIG_HOME inside …/demo, which a session can write; fix: set XDG_CONFIG_HOME to a folder outside …/demo
```

A file left at `.minifactory/agent.toml` in the tree is never read; `run` warns about it.

### The format

- `command`: the program, then its arguments. `run` adds the prompt as the last argument.
- `resume`: optional, in the same form as `command`: how to resume an agent session. See "Resuming the coder" below.
- `prompt`: the text of the prompt.
- `heartbeat_seconds`: how often a running session records that it is alive; 300 by default.
- `[models]`: optional, see below.

Placeholders, filled in `prompt` and in every argument of `command` after the program (never in the program itself, so a mission never chooses what runs):

| Placeholder | Value |
| --- | --- |
| `{mission}` | the mission's identifier, such as `MIS-0001` |
| `{role}` | `author`, `coder`, `reviewer` or `fixer` |
| `{lane}` | the mission's lane, `light` or `full` |
| `{difficulty}` | the mission's difficulty, `low`, `medium` or `high` |
| `{model}` | the model of this role on this mission |
| `{agent_session}` | the agent session id: a random UUID `run` makes for each session, and in `resume` the id of the session to resume |

Any other `{word}` is refused as a likely typo; other braces stay as they are.

`{model}` is the mission's own model for the `coder` and for the `fixer` of rounds 1 and 2 (DEC-0029). For the `reviewer`, the `author` and the `fixer` of round 3, it comes from `[models]`, either one name for every difficulty or a table of `low`, `medium` and `high`. A `coder` entry is refused.

The steward (`minifactory run --steward`) works on the project, not on a mission: its `{mission}` is `project`, its `{role}` is `steward`, and `{lane}` and `{difficulty}` are refused in its prompt. Its `{model}` comes from `[models] steward`, which takes one model name and no table, since the steward has no difficulty.

### Example for the Claude Code CLI

```toml
command = [
  "claude",
  "--session-id", "{agent_session}",
  "--model", "{model}",
  "--permission-mode", "acceptEdits",
  "--setting-sources", "project,local",
  "--allowedTools=Bash(minifactory *),Bash(git *),Bash(cargo *),Edit,Write",
  "-p",
]
resume = [
  "claude",
  "--resume", "{agent_session}",
  "--model", "{model}",
  "--permission-mode", "acceptEdits",
  "--setting-sources", "project,local",
  "--allowedTools=Bash(minifactory *),Bash(git *),Bash(cargo *),Edit,Write",
  "-p",
]
prompt = "Run \"minifactory instructions {role}\" and follow it for {mission}."

[models]
author = "opus"
reviewer = { low = "sonnet", medium = "sonnet", high = "opus" }
fixer = "opus"
```

`minifactory run <MIS-ID> --dry-run` printed this command line correctly, but no real `claude` session was launched while writing this guide. The flags come from `claude --help` of Claude Code 2.1.332; `--session-id` and `--resume` were read in that of 2.1.333, and a real resume was not run while writing this guide. Check them on your machine:

- `-p` (print mode) takes the prompt as its argument, which `run` puts last.
- `--permission-mode acceptEdits` lets the agent edit files without asking. Shell commands still need permission: `--allowedTools` lists the ones allowed. The example allows `minifactory` and `git`, the file tools `Edit` and `Write`, and `Bash(cargo *)` for a Rust project's build and tests: replace the last with your project's own build and test commands. The option takes a list, so keep it in one argument with `=`, or it may take the prompt as a tool name.
- The agent writes its notes in the mission drive with the file tools: `Write` creates the folders (`milestones/…`, `fixes/merge-<n>/…`) and `Edit` appends to a file, so the notes need `Edit` and `Write` and no `Bash(mkdir *)`. A shell `mkdir` or `>>` is refused by this list, which has no such pattern; the instructions tell the agent to use the file tools.
- The `Bash(git *)` pattern syntax is the one `claude --help` shows; that `-p` accepts these exact patterns is an assumption. `Edit` is in the same help example; that `Write` is a tool name `--allowedTools` accepts is an assumption, and so is that this exact list is enough for your project: check it on your machine.

The agent's CLI loads your own settings and hooks, and they apply to the agents too: a hook of yours that rewrites shell commands rewrites theirs. For Claude Code, `"--setting-sources", "project,local"` in `command` leaves your user settings out and keeps the project's. The hook problem and the effect of this flag were checked on a real machine on 2026-11-30.

`run` keeps what the agent writes, on stdout and stderr in the order it comes, in `<git common dir>/minifactory/sessions/<SES-ID>.log` (for a normal clone, `.git/minifactory/sessions/`), and still prints it. The file is outside the working tree and is the live log while the session runs. When the session ends, whatever the ending, the whole file is also sent to the server with the session's end, so `minifactory logs` reads it from any clone of the project. Whatever an agent prints, a secret included, then reaches the server: keep secrets out of what agents can print (DEC-0039). Minifactory does not read its format and never removes it. Claude Code in print mode (`-p`) writes only its last answer, so the log fills at the end. For a live log, add `"--output-format", "stream-json", "--verbose"` to `command`: the agent then writes one JSON object per line as it works. The trade-off: `orchestrate` and `run` print those JSON lines instead of the final text. To read them, for example (not run while writing this guide; the field names are an assumption to check against your own log):

```
minifactory logs MIS-0001 -f -n 50 | jq -r 'select(.type == "assistant") | .message.content[]? | select(.type == "text") | .text'
```

The agent gets three variables from `run`: `MINIFACTORY_ROLE` (its role, which every command checks; an agent with a role never passes a human gate), `MINIFACTORY_SESSION` (its session) and `MINIFACTORY_ANSWERS` (the questions answered since its role's last session, when there are any).

Each session also gets a session drive (DEC-0052): `run` creates it with the session, in the same write, named after it (`SES-0003`), and restores its folder, `.minifactory/drives/<DRV-ID>/`, empty and writable for that session's role only. It saves the folder while the session runs and at its end, and a session that writes nothing leaves a drive that was never saved. `minifactory show $MINIFACTORY_SESSION` names it (`link drive <DRV-ID> …`). The sessions after it in the mission find it read-only, `minifactory worktree` restores it with the mission's other drives and refuses to remove a worktree where its folder holds changes never saved, and `minifactory drive clean` cleans it with its mission.

### Resuming the coder

With `resume` set, a coder called back on a mission (milestones left under way, or a merge round) and the fixer of fix rounds 1 and 2 continue the coder's earlier agent session, with its context, instead of starting a fresh one. `--session-id {agent_session}` in `command` gives each session the id that `--resume {agent_session}` in `resume` then names. The agent's sessions are stored on the machine they ran on: a mission continued on another machine starts fresh, and so does a resume that fails (the session log says `resume of <id> failed, launching fresh`). A failed resume and its fresh launch share the one `--timeout`: the fresh launch gets what is left, and none starts when nothing is. A round resumes the latest session that recorded an agent session id among the coder's and the fixers of rounds 1 and 2, so after a fresh launch it is that launch's. Without `resume`, every session starts fresh. The fixer of round 3, the reviewer and the author always do (DEC-0045).

## 4. The cycle

Human gates are marked (gate). An agent with a role is refused at every one of them.

1. **Decision.** `minifactory decision propose --title "<title>" --body "<markdown>"`, then `minifactory decision accept DEC-0001` (gate). `accept` writes `AGENTS.md` in the main working tree and says to commit it: commit it.
2. **Mission.** Write a plan file:

   ```toml
   title = "Write a greeting"
   body = "Create hello.txt at the root with one line: Hello."
   decided = ["DEC-0001"]
   touches = ["hello.txt"]
   lane = "light"
   difficulty = "low"
   model = "sonnet"

   [[milestones]]
   position = 1
   title = "Write hello.txt"
   body = "hello.txt holds Hello."
   ```

   `minifactory mission new --from plan.toml` creates it as a draft, with its milestones and its drive. The plan never changes afterwards; a different plan is a new mission. The plan file may stay in the working tree, untracked: only tracked changes, or an untracked file at a path a merge writes, stop a merge.

   A plan may name one initiative with `initiative = "INI-0001"` before its first `[[milestones]]`. An initiative (DEC-0048) groups missions under one goal: `minifactory initiative new --title "<one line>" --goal "<a few lines>"` creates it as a draft (any role may), and you move it with the gates `minifactory initiative activate INI-0001`, `initiative done` and `initiative abandon`. `mission new` refuses an initiative that does not exist or is `done` or `abandoned`. `initiative done` is refused while a mission naming it is draft, ready, running, in review, in problem or held, and when a mission ref cannot be read; `initiative abandon` leaves its missions as they are. `minifactory show INI-0001` lists the missions that name it, then its live notes and open questions (`link <type> <ID> <status> <title>`), and `list initiatives` lists the initiatives. A draft initiative waits in `status` and in the view for `initiative activate`; the view binds no key to it.
3. **Ready.** `minifactory show MIS-0001` shows what you validate, then `minifactory mission ready MIS-0001` (gate).
4. **Run** (gate), from the main working tree:

   ```sh
   minifactory run MIS-0001 --dry-run          # see the exact command of the next phase first
   minifactory run MIS-0001 --timeout 1800
   ```

   `run` carries the mission from where it is to merged. It creates the branch `minifactory/MIS-0001` and its worktree at `.minifactory/worktrees/MIS-0001/`, launches the coder there (a coder whose milestones are under way resumes), then the reviewer, a fixer after each review that is not valid, and merges when the mission is done. On a terminal it draws the mission, one line per phase and the last three lines of the running session's log, in place, opening with the sessions the mission already had (so a `run` after a `run --step` still shows the coder); otherwise it prints one line per phase as it ends, for example `phase coder SES-0001 exited 0 252s`. It stops where only you can go on, with the reason and the command to run next; a stop on one mission ends the run. Several missions, `minifactory run MIS-0001 MIS-0002`, are carried in the order given.

   `minifactory run --steward` launches one session of the steward (DEC-0051), by hand and as the human: it takes `--timeout` and `--dry-run`, and no mission. The steward reads the open notes, the initiatives, the decisions and the direction, and writes only draft initiatives that gather notes (`minifactory initiative new --link <ID>`) and non-blocking questions at the project; every other command is refused to it. It starts at the root of the main working tree, is never resumed, and a second `run --steward` is refused while one runs. `minifactory instructions steward` prints its text.

   **Or one phase at a time** (gate): `minifactory run MIS-0001 --step` takes the next phase (one session of the role whose turn it is, or the merge of a done mission), stops, and prints the one after it, as `next minifactory run MIS-0001 --step`, or the command that is yours when the next phase is yours. Run it again to take that one. It always works in the mission's worktree.

   **The queue** (gate): `minifactory orchestrate` takes no mission. It carries every validated mission in turn, oldest validation first, and looks for missions validated while it runs, until none is left. One session at a time.
5. **Review.** The reviewer agent records `review valid` or `review not-valid`. After three rounds still not valid, the mission goes to `problem` and you decide: `minifactory mission resolve MIS-0001 done|abandoned` (gate).
6. **Merge.** `run` does it when the mission is done: it merges the branch in a temporary worktree, runs the checks there, and moves the base only if they pass. It removes the mission's worktree and keeps the branch. With `--step` the merge is a phase of its own, taken by the next `run MIS-0001 --step`.
   **When the merge conflicts** (two missions changed the same lines), `run` and `orchestrate` do not stop. The mission goes back to its coder for a *merge round*: the coder merges the base into `minifactory/MIS-0001` with a merge commit, keeps the intent of both sides and runs the checks; the reviewer judges that merge; then the merge is tried again. The base never moves on a merge no reviewer judged. A `not valid` verdict on the round opens an ordinary fix round. `minifactory show MIS-0001` shows `merge round 1`. The third conflict of a mission stops it (`orchestrate` holds it as `done`) with the conflicting paths and the next command: resolve on `minifactory/MIS-0001`, then `minifactory mission release MIS-0001` and `minifactory run MIS-0001`.
7. **Share.** The merge moves the base branch locally and sends nothing: the code is pushed with git, by a human. The records (the human gates `decision accept`, `mission ready`, ... included) are written to the server as they happen, so there is nothing to send.

Other gates: `mission hold`, `mission release`, `mission abandon` (refused while a session of the mission is live: `minifactory logs MIS-0001` shows it), `answer`, `decision reject` and `decision supersede`.

## 5. Supervise

| Command | What it shows |
| --- | --- |
| `minifactory status` | what waits on you, oldest first: proposed decisions, draft initiatives (`waits <INI-ID> draft activate <title>`, settled by `minifactory initiative activate`), drafts, blocking questions, raised alerts (`waits <ALR-ID> raised acknowledge <title>`, settled by `minifactory note acknowledge`), missions in problem or held, each with the command that settles it; then the questions that block nothing (`waits <QST-ID> open a-non-blocking-answer <title>`), oldest first, after everything else; then, as counts, what is running, queued, waiting and done. Every open mission is in exactly one section, the first that applies: needs you (held, in problem, waiting on a question in any state, or `running` with no live session), running (a live session of its current phase, or `running` or `review`), queued (what the queue would take, a done mission whose merge is still to do included), done. Every count is the number of missions in its section (a mission counts once under needs you however many blocking questions it has, and a proposed decision or a question that blocks nothing counts as one; the latter leaves its mission in the section it has without it), and a live session left on a done and merged mission does not make it run. |
| `minifactory show MIS-0001` | a mission: its milestones, its fix items by round, its sessions and questions, then its fields and body. `show` of another entity prints its snapshot, body and links |
| `minifactory log [ID]` | the events of one entity, or of all, oldest first, with the actor of each: `human`, `agent:coder`, … |
| `minifactory logs SES-0001` | the last lines of a session's log, 10 by default (`-n 50`); a mission stands for its latest session. `-f` keeps printing what is appended until the session ends, and `--json` prints `session`, `source` (`file` or `store`), `path` (null for `store`) and `lines` (not with `-f`). It reads the local file, else the copy on the server; `-f` on a log that only the server has prints its last lines and returns. A session started before logs existed has none. |
| `minifactory list sessions` | each session: mission, role, host, start, last heartbeat, how it ended. `--state <state>` and `--mission MIS-0001` keep some; with `--json`, one object per line |
| `minifactory` | with no command: on a terminal, opens the view (the same as `minifactory view`) in a configured project, a repository where `minifactory init` created the project drive; in a git repository where `init` never ran it exits 1 with `no project configured here` and the fix `minifactory init`, and outside any repository with `no project here`, adding `minifactory view --all` as a second fix when `projects.toml` lists a project (plain form: `...; fix: minifactory init; also: minifactory view --all`). Without a terminal, or with `--json`, it prints what `minifactory --help` prints, exit 0, and reads no repository. `minifactory view` in a repository without the project drive refuses the same way. |
| `minifactory view` | a full-screen shell of pages (DEC-0060): a sidebar with the project's name, `Home`, `Inbox`, then `Initiatives`, `Missions` and `Sessions` under `Workshop`, then `Drives`, `Notes`, `Decisions`, `Questions` and `Project` under `Ledger`, each with its count, `Settings` under them, and `N running` (the live sessions of every role, the steward's included, which `Running now` on Home lists) and `N queued` at the bottom; the page is in a rounded frame under a title bar, with the keys on the last line. `1` to `9` show Home, Inbox, Initiatives, Missions, Sessions, Drives, Notes, Decisions and Questions, `,` shows Settings, at the bottom of the sidebar, and `0` shows Project (a page key also works over an open ticket, closing every ticket and showing the page), Tab moves between the sidebar and the content, arrows and `j` `k` move, Left and Right change column on a board, `t` switches Missions and Sessions between a board and a list, Enter opens the selected record as a ticket, `?` shows the help, `r` rereads, `q` quits. `Home` has the counts (`need you`, `running`, `queued`, `done`, and `abandoned` when a mission was abandoned; when the window is too narrow the gaps narrow and then counts are left out from the right, whole) and two cards, what needs you and what runs now: the selection goes down through the first card and on through the second, and Enter on a running session opens its ticket, where no act key is bound. Above them it draws the name `MINIFACTORY` in large blocks (a smaller face under 110 columns, plain letters in ASCII) with a band of heat sweeping across it, and behind everything a dithered forge; the view then draws up to 30 frames a second on Home and 12 on the other pages, none while Motion is off, and still reads the store every two seconds. `Inbox` lists what `minifactory status` lists as waiting on you, in its order, draft initiatives, alerts and questions that block nothing included, each row starting with the glyph of its kind (`◆` mission, `?` question, `!` alert, `▲` initiative, `◇` decision; Home's first card draws the same). `Missions` has five columns, Draft, Ready, In progress (running, problem and held), In review and Done (done and abandoned), each mission with the glyph of its own state (`◌` draft, `○` ready, `◍` running, `◉` review, `●` done, `✕` problem, `‖` held, `⊘` abandoned). `Sessions` has four, Running, Waiting, Ended and Failed. The Workshop and Ledger pages that list records show every one, newest first, as rows with their glyph, id, title and pills: `Initiatives` (`○` draft, `◍` active, `●` done, `⊘` abandoned, a ten-cell bar of the missions done and `done/total`), `Drives` (scope, `active` or `cleaned`, last save), `Notes` (the notes of the six types as `minifactory notes --type` lists them, questions having their page, with their type, an alert's `level`, a defect's or a risk's `severity` or a debt's `priority` as a pill when it has one, status and scope; the count is the ones not closed), `Decisions` (all four states, highest id first) and `Questions` (open and answered, `blocking` when it is; the count is the open ones). A ticket is a large card over the page, which stays behind it, dimmed: a breadcrumb, the title with its state glyph, a card of properties on the right and, for the kinds that have several, tabs that Tab and Shift-Tab go through, wrapping; Esc closes the top ticket. A mission's has Overview (its body, the milestones under "Done when" with their boxes, the fix items under their round), Activity (the events of `minifactory log`, newest first), Sessions (a small board of the four columns, Enter opening the session's ticket over it), Live (the end of the log of its live session, read again at each reading) and Drive (its drive as a tree); a session's is its log, as `minifactory logs` shows it; a drive's has Files (a tree of its last save, folders first and closed, Enter opening or closing a folder or showing a file's text, Esc going back to the tree) and History (each save with its commit, the role that saved it, its moment and its message), and is never restored to a folder; an initiative's has Overview and Missions; a decision, a question (with the answers proposed, and its answer or the line `a` fills) and a note (its body, its links, which Enter opens, and the properties of its type) show their text. `Project` is read-only and has no selection or act key: Up and Down scroll it. It has four sections, Configuration (the project drive, `rules.toml`, whether `/.minifactory/` is excluded from git, `checks.toml`), Server (the address of the project's server, and whether it answers), Agent (`agent.toml` and whether `run` can launch each role) and Rules (each rule, and the steward's schedule), read by the code `init`, `run` and `rules check` use, with the command that changes an item under it as `→ <command>`. While the project has no server, or has a role `run` could not launch, row 4 of the sidebar says so on every page, over tickets too (`! no server +1 · Project`: the first fault, how many more, the page), and the Project entry's count is the number of faults; a narrow sidebar cuts the line with `…`, and the count names the page. The page and the line are read in the repository the view runs in and in a project opened from the selector, with that project's own drive, server and rules (`view --all` has no Project data). Each mission is under one section only, by the rule of `status`, and `need you` and `queued` agree with `status` and `view --all`; `running` counts live sessions, so a steward's session counts and a mission with two sessions counts twice, and `done` and `abandoned` split the `done` of `status`. On the selected row or card, `v` validates a draft or accepts a decision, `x` rejects or abandons, `a` answers a question, `h` holds a queued mission, `u` releases, `d` resolves done, from Inbox and, for missions, from Missions, for a proposed decision from Decisions, for an open question from Questions, and from the ticket of the record, where `a` on a mission's ticket answers the oldest open question asked on it; each act shows its command and waits for `y`. `--read-only` binds none and the key line says so. The project's name at the top of the sidebar is a selector: Up from the first page puts the focus on it (a chevron shows), Enter lists the repository the view started in and the projects of `projects.toml`, and Enter on one shows its pages read-only (no act key, and the key line names the project and says `read-only`); choosing the starting repository gives its acts back. Without `projects.toml` the list says where the file goes, and a project that cannot be opened is listed with `unreadable` and its error. Colour only marks a state, `NO_COLOR` turns it off, and below 80x20 only a request for a larger terminal is drawn. It needs a terminal; it was not run on one while writing this guide. Each page with rows (Initiatives, Missions, Sessions, Drives, Notes, Decisions, Questions) has tabs of saved views under its title bar, each with its count, such as All, Active, Backlog, Needs you or Done for Missions: `]` or `f` and `[` show the next and the previous one, `n` makes a view (a name and, for each field of the page, the values it keeps), `e` edits one of yours or copies a default as `<name> copy`, and `d` deletes one of yours (a default cannot be deleted; on a mission in `problem`, `d` is the act `done`). Your views are kept per user in `views.toml`, next to `agent.toml`, as `[[views]]` tables with `page`, `name` and `filter = { state = ["accepted"] }`; a Notes view can also filter on `level`, `severity` and `priority`, and a file that names the page `notebooks` is read as `notes`. A file that does not parse or names an unknown page, field or value is refused whole: the defaults show and the status line names the file. Views are never written, and the file is not read, when it lies inside the repository's working tree; with `--read-only` and in a project opened from the selector or from `view --all` they are shown but not changed. The look is chosen on Settings (`,`): six themes, Ember (the default), Arc, Quench, Patina, Temper and Iron, each a ten-step gradient whose seventh step is the accent, which Enter applies at once; Motion and Forge background, the two switches of the home page, which Enter toggles; and Icons, which Enter cycles between Nerd Font (the default, which needs a font patched with the Nerd Font glyphs: until you change Icons, a font without them shows missing characters), Unicode and ASCII, where every frame is `+`, `-` and `|`. With fewer than 256 colours the 16 basic colours are used, and with `NO_COLOR` or a terminal without colour none. The choices and the board or list of Missions and Sessions (`t`) are kept per user in `view.toml`, next to `agent.toml`: `theme`, `motion`, `backdrop`, `icons` and a `[layout]` table with `missions` and `sessions`, each written whole after a change. A missing file or key gives the default; a file that does not parse, or holds an unknown key or value, is refused whole (the defaults show, the status line names the file and the first key at fault, and no change is made, so the file is never overwritten). Nothing is written, and the file is not read when it lies inside the repository's working tree, with `--read-only` or in a project opened from the selector or from `view --all`: Settings then shows the values and says the view is read-only, and `t` switches the page for the session only. |
| `minifactory view --all` | one line per project listed in `projects.toml`, next to `agent.toml`: `[[projects]]` with `path = "/abs/path"` and an optional `name`. On a terminal each line has the running, waiting, queued and done counts with their marks, the same as `status` and `view` give, and a project that cannot be read says why; the selected line is in reverse video, and Enter opens the project in the same view, read-only, without the selector; `q` there goes back to the list. Without a terminal it prints the lines once. |
| `minifactory notes` | the notes of the six types (debt, defect, risk, note, trap, alert) and the questions (`--type question`, statuses `open` and `answered`), the live ones by default (`open`, `active`, `raised`, `acknowledged`), oldest written first; `--all` every status, `--status <S>` one, `--type <TYPE>` one type, `--scope project\|MIS-0001\|INI-0001`, `--priority`, `--effort`, `--severity`, `--evidence`, `--actor`, `--level`, `--blocking true|false` by property (the notes whose type has it with that value; `--blocking` keeps questions only), `--for MIS-0001` only the notes with a code link a mission's touches match. `show`, `log` and `search` read notes like any entity. |
| `minifactory notebook` | the open notes of the archive drive named `notebook`. The agents of the instruction set 2.0.0 read only `minifactory notes`, so a project that has a `notebook` drive runs `minifactory note import` once when it upgrades; `--for MIS-0001` only those a mission's touches match, `--all` the closed ones too. Without that drive it prints `no drive named notebook: this project has no notebook archive; minifactory notes lists the notes` and exits 0. |
| `minifactory note write <TYPE>` | writes a typed note: `debt`, `defect`, `risk`, `trap`, `note` or `alert`. `--title` (one line, at most 120 characters) and `--body` (at most 2048 bytes) are required, `--scope project\|MIS-0001\|INI-0001` names where it lives (an initiative must exist and be `active`), and `--link <LINK>` (repeatable) is an identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`; a code link is how `notes --for` finds the note. Each type requires exactly its own properties and refuses another type's: debt `--priority <urgent\|high\|medium\|low>` and `--effort <XS\|S\|M\|L\|XL>`; defect `--severity <critical\|high\|medium\|low>`, `--effort`, `--evidence <reproduced\|read only>` and `--actor <normal use\|plausible misuse\|crafted>`; risk `--severity` and `--actor`; alert `--level <warning\|critical>`; trap and note none. A coder or a fixer writes at its own mission's scope and at the initiative its mission names, and no other; at `project` only a reviewer or a human writes; the human writes anywhere. |
| `minifactory note claim <ID> --link <LINK>` | a coder or a fixer says a change fixes a debt or a defect; the link is the code link or the milestone or fix item that fixes it. The note stays as it is until a reviewer sets it fixed. |
| `minifactory note fix <ID>`, `note mitigate <ID>`, `note obsolete <ID> <REASON>`, `note archive <ID>`, `note move-to-project <ID>` | a reviewer's or a human's moves: `fix` sets a debt or a defect fixed (a claim names the fix), `mitigate` a risk mitigated, `obsolete` closes a debt, defect, risk or trap with its reason, `archive` closes a note, `move-to-project` moves a note of any of the six types from a mission's or an initiative's scope to the project's. A question has no move: the human answers it. |
| `minifactory note accept <ID>`, `note acknowledge <ID>`, `note close <ID>` | human gates: `accept` a risk (the reviewer then does not block on it), `acknowledge` a raised alert, `close` an acknowledged alert. |
| `minifactory note import` | a human gate, to run once: each note file of the last save of the archive drive named `notebook` becomes one typed note at the project scope (DEC-0046), with a drive link to its old file, and the file's old status as a move (a fixed risk `mitigated`, a fixed or obsolete trap `obsolete`, a fixed or obsolete note `archived`, a fixed or obsolete question `answered`); a file that cannot be imported is skipped with its reason and writes nothing. A second run creates nothing: the files already imported are `already`, and a note left in its first status by a run that stopped is `completed`. `--dry-run` prints what it would do and writes nothing. The drive is left as it is. Without that drive it exits 1. |

Every command takes `--json` for one JSON value instead of text; `list` prints one object per line.

### The three forms of every command

Each command writes for its reader (DEC-0041):

| Form | When | What |
| --- | --- | --- |
| human | stdout is a terminal and `MINIFACTORY_ROLE` is not set | glyphs, aligned columns, headings in capitals, the next command on a `→` line; colour only for a state (`● running` and `◎ review` yellow, `✓ done` green, `✗ problem` red), always beside its glyph and word. It may change from version to version |
| plain | stdout is not a terminal, or `MINIFACTORY_ROLE` is set | one fact per line, each starting with a stable lowercase keyword, no glyph, no colour, no padding. It changes only with a decision. This is what agents read |
| JSON | `--json` | the form scripts may rely on across versions: it only adds fields |

`NO_COLOR` set to any non-empty value, or `TERM=dumb`, gives the human form without colour: the layout is the same and the glyphs carry the state. On `TERM=dumb`, the live screen of `run` and `orchestrate` is not redrawn in place: it prints one line per phase as it ends, as when stdout is not a terminal. Results go to stdout; progress, warnings and errors go to stderr.

An error says what failed, why and what to do. In the human form: `✗ <what>`, the reason on the next lines, then `→ <command>`. In the plain form, one line: `minifactory: <what>: <why>; fix: <command>`. With `--json`, stderr holds `{"error": <what>, "why": <why>, "fix": <command>}`, and stdout keeps the object `{"error": {"what", "why", "fix"}}` it always had. A warning is `! <text>` in the human form and `warning: <text>` otherwise.

Exit codes: `0` done; `1` stopped or failed (a check, a merge, a stop that needs you); `2` wrong usage; `3` refused (a human gate run by an agent, a role whose turn it is not, a role marker that is not one of the four roles, a drive's role rules); `124` a session timed out.

### Reading Minifactory from an agent

An agent reads the plain form. Each line is a keyword and space-separated fields; a free-text field (a title, a reason) is always last, and a text of several lines repeats its keyword on each line. For `show MIS-0002`:

```
mission MIS-0002 done
title Counting
round 0
drive DRV-0002
milestone MIL-0003 done Counting function
session SES-0002 coder exited 0
difficulty medium
lane full
model sonnet
touches none
body ## Objective
body
body Count.
link milestone MIL-0003 done Counting function
next minifactory log MIS-0002
```

| Command | Lines (keywords) |
| --- | --- |
| `show` a mission | `mission <id> <state>`, `title`, `round`, `drive`, `milestone <id> <state> <title>`, `fix <id> <state> round-<n> <title>`, `session <id> <role> <running\|stale\|lost\|exited <code>\|timed-out\|interrupted\|waiting\|failed>`, `question <id> <state> <title>`, then its fields (`difficulty`, `lane`, `model`, `touches`, one line each), `body <text>` per line, `link <relation> <id> <state> <title>`, and last `next <command>` |
| `show` another entity | `<kind> <id> <state>`, `title`, one line per field of its JSON (`<field> <value>`, a nested field as `<field> <name> <value>`, a list as one line per item, `none` when empty), `body`, `link` |
| `list <kind>` | `<kind> <id> <state> <field>... <title>` per entity, the fields below, `none <kinds>` when empty, then `stray`, `orphan` and `no drive` notes |
| `status` | for each item `waits <id> <state> <what-it-waits-for> <title>`, an optional `reason <text>` for a held mission, and `next <command>`; `waits none` when nothing waits; then `running <n>` and `queued <n>` |
| `log [id]` | `event <id> <name> <time> <head> <actor>`; a verdict's findings as `finding <n> <title>` and `finding-body <n> <text>` |
| `logs` | the session's lines, as they are |
| `notes` | `<type> <id> <status> <scope> <author> <written> <property>... <title>` per note (a question's property is `blocking`, `true` or `false`; properties in the order of DEC-0046, `-` when empty, spaces as `_`), `none notes` when empty, then `stray <ref>: <reason>`; with `--for` on a mission without touches, `<MIS-ID> has no touches: every note is listed` first |
| `notebook` | `note <id> <status> <file> <text>`, then `unreadable <path> <reason>`; without the drive, `no drive named notebook: this project has no notebook archive; minifactory notes lists the notes` |
| `note write`, `claim`, `fix`, `mitigate`, `obsolete`, `archive`, `move-to-project`, `accept`, `acknowledge`, `close` | one line: `<type> <id> <status> <scope> <title>` |
| `note import` | `imported <path> <id> <type> <status>`, `completed <path> <id> <type> <status>`, `already <path> <id> <type> <status>` or `skipped <path> <reason>` per file in path order (`would-import <path> - <type> <status>` and `would-complete <path> <id> <type> <status>` with `--dry-run`), then `import <drive> done\|dry-run imported <n> completed <n> already <n> skipped <n>`; exit 0 when the run ends, skips included |
| a human gate or a write | one line, `<kind> <id> <state> <title>` (`milestone <id> <step> <mission> <state>`, `review <mission> valid <state>`, `fix <id> <verb> <mission> <state>`), and `next <command>` where a command follows |
| `drive create`, `save`, `restore`, `caps` | `drive create --scope project\|initiative\|mission\|session` (`shared` reads as `project`; `--initiative` and `--session` for the last two; the scope gives the lifetime). One line: `drive <id> created <scope> <lifetime> <layout> <writers> <readers> <name>`, `drive <id> saved\|unchanged <head> <files> <bytes>`, `drive <id> restored <head\|none> <files> read-only\|writable <folder>`, `drive <id> caps <bytes> <files>`; `note <text>` for a created drive's issues. A drive holds text and PNG, JPEG and WebP images, and nothing else: an image is recognised by its first bytes and its file name's extension, and a save or restore of any other binary is refused naming the file |
| `drive status` | `drive <id> changed\|unchanged\|cleaned <time>`, `since <head>`, `ref moved\|unmoved`, `added\|modified\|removed <path>`, `next minifactory drive restore <id>` when the ref moved |
| `drive clean` | `cleaned <id> <head\|never-saved> <folder>`, `skipped <id> <reason>`, `cleaned none`; a project drive is never cleaned, an initiative drive once its initiative is done or abandoned, a session drive once its session's mission is |
| `merge` | `merged <id> into <branch> at <commit>` (then `interrupted` if the interrupt came after the move), `check <name> <result> <seconds>s [<detail>]`, `worktree <id> removed\|kept\|none`; `already-merged <id>`; a failed check adds `output <log line>` per line and `log <path>` |
| `checks` | `check <name> passed\|failed\|timed-out\|interrupted\|not-started\|lost <seconds>s [<detail>]` (`code <n>` for a failed one), and for one that did not pass `output <log line>` per line and `log <path>` |
| `worktree` | `worktree <id> created\|exists\|removed\|none <path>`, `drive <id> restored\|kept <folder>` |
| `agents` | `agents <path> wrote\|current <count>`, `stray <ref> <reason>`, `note <text>` when the file is not committed |
| `init` | `init <git-dir>`, then `drive <id> created <scope> <lifetime> <layout> <writers> <readers> <name>` or `drive <id> kept <scope> <name>` for the project drive, `note <text>` (the project drive not created included) |
| `diff` | `diff <id> <from> <to>` or `diff <id> never-saved`, `unchanged` when equal, then for each file `file added\|removed\|modified\|binary <path>` and its hunks as unified-diff lines (`@@ …`, ` `, `+`, `-`), which are the diff's own format and have no keyword |
| `search` | the matching rows as `list` prints them, each followed by `hit <id> <field> <line> <text>`; `matches 0 <query>` when nothing matches; `stray <ref> <reason>` |
| `instructions` | the role's document, as it is, in every form |
| `view --all` without a terminal | `project <name> running <n> waiting <n> queued <n> strays <n> <path>`, or `project <name> unreadable <path>` and `error <text>` |
| `question ask`, `answer` | `question <id> asked <scope> <session or -> <first line>`, `question <id> answered <time>` |
| `run`, `orchestrate` | `carrying <id>`, `phase <role> <session> <how> <seconds>s`, `merged <id> into <branch> at <commit>`, `mission <id> <fate>` (queue), `steward <id> after <id>` and `steward not launched after <id>: <cause>` (queue, with a `[steward]` table), `stopped <reason>` and `next <command>`, `queue empty`; `already-merged <id>` for a dry run of a mission whose branch is merged |

The fields of a `list` row, after the state and before the title (DEC-0043). Each is always present, `-` when it has no value, and has no space: a time is RFC 3339 in UTC, a size is in bytes, a hash is its first 7 characters, a host name has each space written `_`. Adding a field at the end of a list needs a decision; `--json` is the contract for scripts.

| Type | Fields, in order |
| --- | --- |
| `mission`, `milestone`, `fix`, `decision` | none |
| `drive` | `head files bytes`: `- 0 0` when never saved, `- - -` when its content cannot be read |
| `session` | `mission role host started heartbeat interval ended how`: `interval` in seconds; `ended` and `how` (`exited_<code>`, `timed-out`, `interrupted`, `waiting`, `failed`, `lost`) are `-` while it runs |
| `question` | `mission session role asked options answered` (`project` for a question asked at the project, `-` for the human's session): `options` is how many were proposed, `answered` is the time of the answer or `-` |

A free-text field is last on its line, and a name that may hold a space (a check's) is written with dashes where it is not last. The `view` screen itself is not part of this contract.

## 6. When it stops

**A question.** `question ask <TEXT> [--option <TEXT>]... [--scope <project|MIS-ID|INI-ID>] [--link <LINK>]... [--blocking <true|false>]` asks at a scope, with the links of `note write`. An agent asks at its own mission by default, and its question blocks; with `--blocking false`, or at the project (a reviewer only) or at an active initiative (the human, or an agent whose mission names it), it blocks nothing and waits in `status` after everything else. You ask with `--scope` (required), and your question never blocks. The agent ran a blocking `question ask` and ended; its session is recorded as waiting. `run` then refuses that role (`the coder waits for the answer to QST-0001`) until you run `minifactory answer QST-0001 "<text>"`. The next session gets `MINIFACTORY_ANSWERS=QST-0001`.

**A coder that ended mid-way.** The coder ended with milestones under way, whether it crashed, was refused a command, or asked a question that is now answered: the mission stays `running`. Run `minifactory run <MIS-ID>` again, or `minifactory run <MIS-ID> --step` for the coder alone; the coder resumes from its notes.

**A timeout.** With `--timeout`, a session is stopped with its children after that many seconds and `run` exits 124:

```
minifactory: MIS-0002 coder session stopped: it timed out after 3 seconds, so it was stopped with its children; fix: minifactory run MIS-0002 --step with a longer --timeout
```

The session runs in its own process group then, so it cannot read the terminal. On Linux a descendant that leaves the group is stopped too; on macOS and Windows it can outlive the timeout.

**The lock file.** Writers share one lock in the git directory. A writer waits 10 seconds for it, then fails:

```
minifactory: cannot take the store lock: …/.git/minifactory.lock is held by another writer, by this same process, or was left by one that crashed: remove it if no writer runs; fix: remove …/.git/minifactory.lock if no minifactory command is running
```

Remove the file only when no `minifactory` command runs.

**A stop.** `run` exits 1 with the reason and the next command, for example `stopped the coder ended without moving the mission` then `next minifactory show MIS-0001` (in the human form, `✗ run MIS-0001 stopped`, the reason, and `→ minifactory show MIS-0001`). `orchestrate` carries the queue the same way: a mission that waits on a question or is in `problem` is left as it is, any other stop holds the mission, and `minifactory status` lists it with its reason; `minifactory mission release <MIS-ID>` puts it back. Ctrl-C stops the running session and starts nothing new. A command line that cannot be parsed exits 2.

**A held mission.** `run` on a held mission says it is held before the reason: `✗ run MIS-0001 stopped`, then `MIS-0001 is held: <reason>` and `→ minifactory mission release MIS-0001, then minifactory run MIS-0001` (in the plain form `MIS-0001 held: <reason>`, with `held` first after the identifier). Only `mission release` leaves `held`: release it once the cause is fixed, then run again.

## 7. Repair

These commands are not in `minifactory --help`; each answers `--help` by name. `run` takes their steps itself, so use them when it cannot.

- `minifactory worktree MIS-0001` creates or finds the mission's branch and worktree and prints its path; `--remove` removes the worktree and keeps the branch.
- `minifactory merge MIS-0001` merges a done mission and runs the checks; `run` does it for you, and a conflict opens a merge round there, so this is only for repair.
- `minifactory checks` runs `.minifactory/checks.toml` in the current directory.
- `minifactory rules check` lists what each rule of `.minifactory/rules.toml` would do, and writes nothing.
- `minifactory agents` writes `AGENTS.md` again, or `agents --check` says whether it is current.
- `minifactory drive create`, `drive caps` and `drive clean` make a drive, set its caps, and delete the content of the drives whose mission, initiative or session is over.

## 8. Claude over MCP

A Minifactory server serves MCP at `/p/<slug>/mcp`, one tool per command and query of the protocol (`create`, `append`, `group`, `allocate`, `entity`, `entities`, `history`, `sync_id`). Each call is judged with the bearer token of the request, so a human token can accept a decision and a runner token cannot. Add it to Claude Code with a human token:

```
claude mcp add --transport http minifactory https://<server>/p/<slug>/mcp --header "Authorization: Bearer <token>"
```

## 9. Leaving a server

`minifactory project export <dir>` writes the project as plain files: `events.jsonl` (every event in `syncId` order, with its actor, token and time), `snapshots.jsonl`, `saves.jsonl`, the files of each drive save under `drives/` and each session's log under `logs/`, and `manifest.json` last. `minifactory project import <dir>` restores such a folder into an empty project of any server of the same version, with an owner token (`MINIFACTORY_TOKEN`). The project refuses every other write until a final check finds each snapshot equal to the export's; an import that stopped starts over when you run it again.
