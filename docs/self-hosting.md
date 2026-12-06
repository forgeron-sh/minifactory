# Self-hosting a Minifactory server

A project lives on a Minifactory server (DEC-0109): its records, drives and logs. Git keeps only the code. This guide takes you from a fresh Linux VPS to a repository whose CLI has added a project of that server. For one person on one machine, the loopback setup in [getting-started.md](getting-started.md) is enough.

You need a VPS with a public address, a host name pointing at it (`factory.example.com` below), and ports 80 and 443 open. Commands run as root unless said otherwise.

## 1. Get the server

Each release attaches `minifactory-server-x86_64-unknown-linux-musl.tar.gz` and `minifactory-server-aarch64-unknown-linux-musl.tar.gz` (static, no libraries needed), with a `.sha256` each, and publishes a container image, `ghcr.io/forgeron-sh/minifactory-server`, for linux/amd64 and linux/arm64. Use the binary or the image.

### With the binary

```sh
arch=$(uname -m)   # x86_64 or aarch64
base=https://github.com/forgeron-sh/minifactory/releases/latest/download
curl -fLO "$base/minifactory-server-$arch-unknown-linux-musl.tar.gz"
curl -fLO "$base/minifactory-server-$arch-unknown-linux-musl.tar.gz.sha256"
sha256sum -c minifactory-server-$arch-unknown-linux-musl.tar.gz.sha256
tar -xzf minifactory-server-$arch-unknown-linux-musl.tar.gz -C /usr/local/bin
```

The event warehouse (DEC-0106) runs the DuckDB command line, which the server finds on `PATH`. Install it next to the server from [duckdb.org](https://duckdb.org/docs/installation) (`duckdb` in `/usr/local/bin`). The image already holds it.

Create a user and an empty data directory, run `init` in it, and keep the owner token it prints. It is shown once, and it is the key to every project:

```sh
useradd --system --home-dir /var/lib/minifactory --shell /usr/sbin/nologin minifactory
install -d -o minifactory -g minifactory /var/lib/minifactory
sudo -u minifactory minifactory-server init /var/lib/minifactory   # prints the owner token
```

If you lose it, `minifactory-server --data /var/lib/minifactory owner reset` revokes it and prints a new one. Run it as `minifactory`, so the files stay owned by that user.

Install the unit from `deploy/` of this repository and start it:

```sh
install -m 0644 deploy/minifactory-server.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now minifactory-server
journalctl -u minifactory-server -n 5     # serving /var/lib/minifactory on http://127.0.0.1:8080
```

### With the image

```sh
docker volume create minifactory
docker run --rm -v minifactory:/data ghcr.io/forgeron-sh/minifactory-server init /data   # prints the owner token
docker run -d --name minifactory --restart unless-stopped --network host \
  -v minifactory:/data ghcr.io/forgeron-sh/minifactory-server
```

`--network host` is what lets the container listen on the host's loopback, where the proxy of the next step reaches it. The image holds the binary and DuckDB; the token, the configuration and the data are in the volume. Later `minifactory-server` commands are `docker exec minifactory minifactory-server --data /data <command>`.

## 2. TLS

Tokens travel in every request, so the server refuses plain HTTP on any address but loopback (DEC-0104). Two ways to give it TLS.

**Caddy in front (recommended).** The server keeps its default `listen = "127.0.0.1:8080"` and Caddy gets and renews the certificate. Install Caddy, put `deploy/Caddyfile` in `/etc/caddy/Caddyfile` with your host name, and `systemctl reload caddy`.

**The server itself.** Put a certificate and its key in the data directory and uncomment `[tls]` in `server.toml`, with `listen = "0.0.0.0:443"`:

```toml
listen = "0.0.0.0:443"

[tls]
cert = "cert.pem"
key = "key.pem"
```

Keep `key.pem` readable by the `minifactory` user only, and restart the service. The unit does not give the server the right to bind a port below 1024: add `AmbientCapabilities=CAP_NET_BIND_SERVICE` to it for port 443, or keep Caddy.

Check from your own machine: `curl https://factory.example.com/health`.

## 3. Backups

`minifactory-server backup <dir>` copies every project of the data directory into an empty directory while the server runs, and the copy stands alone: restoring is copying it back over an empty data directory (service stopped), then starting the service. The units in `deploy/` take one copy a day in its own dated directory:

```sh
install -d -o minifactory -g minifactory /var/backups/minifactory
install -m 0644 deploy/minifactory-backup.service deploy/minifactory-backup.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now minifactory-backup.timer
systemctl start minifactory-backup.service   # one now, to see it work
ls /var/backups/minifactory
```

The directories pile up: delete old ones, and copy the newest off the machine (`rsync`, `restic`, your provider's snapshots). A backup on the same disk is not a backup. The backup holds `server.toml` and the projects, tokens included, so protect it like the data directory.

## 4. A project and a token

On the server, as the `minifactory` user:

```sh
minifactory-server --data /var/lib/minifactory project create demo
minifactory-server --data /var/lib/minifactory token mint --kind human --name me --project demo
```

`project create` takes `--repository owner/name` for a project whose code is on GitHub and whose changes the server opens (it then needs the `[github]` table of `server.toml`). `token mint` prints the token once; mint one per person and one `--kind runner` per machine that runs agents, each limited to the projects it names. `token revoke <id>` takes one back.

## 5. Connect a repository

On your own machine, with the CLI installed (`cargo install --path crates/minifactory-cli` from a clone of this repository) and a git repository with at least one commit:

```sh
cd my-project
echo "$TOKEN" | minifactory login https://factory.example.com
minifactory project add https://factory.example.com/p/demo
minifactory init
```

`login` comes first because `project add` talks to the server with your token: it reads the token on stdin, checks it against the server and keeps it in the system keyring. Without a keyring (a headless machine, a CI job), `export MINIFACTORY_TOKEN=...` instead, which wins over the stored token and is how an agent session is given its own. `project add` then checks `/health` and the protocol version before it writes anything. A command that cannot reach the server fails with one line that names the address.

## What the server keeps

Everything is under the data directory: `server.toml`, `server.sqlite` (tokens, as hashes only, and the project list) and `projects/<slug>/` (the project's SQLite database, drive files and logs). Nothing about a project is anywhere else, so the backup of that one directory is the whole state.

## 6. Your first mission, step by step

This section takes one person from the server of the previous sections to a mission run by a runner on their own machine. The commands of 6.1 to 6.5, `runner start` and the first claim of 6.6 were run once against a real server on loopback, built from the commit named in the report of MIS-0283, and the output quoted is what they printed (paths and tokens shortened). Not run: everything after the first claim, and the commands of 6.7 and 6.8 (`mission hold`, `release`, `resolve`, `abandon`, `settings show`, `git worktree remove`, `git branch -D`, `systemctl stop`); they are written from the help of the binary and the decisions. The gaps at the end say what that leaves out.

The names below are examples: `me` is you, `mybox` is your machine, `demo` is the project.

### 6.1 Two tokens

A human token passes the gates (`mission ready`, `run`); a runner token claims jobs and nothing else. Each refuses what is the other's, so mint both on the server:

```sh
minifactory-server --data /var/lib/minifactory token mint --kind human --name me --project demo
minifactory-server --data /var/lib/minifactory token mint --kind runner --name mybox --project demo
```

```
mf_5b3c07b5…
minted tok_fce951f9d7fbb741: the token above is shown once
```

Keep both. The owner token of `init` is for administering the server, not for daily work: with it, `minifactory run` stops with `a owner token cannot release a job: running is the human's`, and `runner start` with `a owner token cannot claim a job: only a runner token does`.

### 6.2 Connect your repository

On your machine, in a git repository with a commit and an `origin` you can push to:

```sh
export MINIFACTORY_TOKEN=<the human token>      # or: echo "$TOKEN" | minifactory login https://factory.example.com
minifactory project add https://factory.example.com/p/demo
minifactory init
```

```
project http://127.0.0.1:8080/p/demo
init /tmp/run1/repo/.git
drive DRV-0001 created project permanent free reviewer everyone project
note merge reads .minifactory/checks.toml, which this exclusion hides: once it exists, git add -f .minifactory/checks.toml
rules written .minifactory/rules.toml
note rules are read from .minifactory/rules.toml in each worktree, which this exclusion hides: to share them, git add -f .minifactory/rules.toml
```

`origin` must have a `HEAD`: a bare repository made with `git init --bare` on a machine whose default branch is not the one you pushed answers `git ls-remote origin HEAD` with nothing, and `doctor` then fails its `git` line. Create it with `git init --bare -b main`.

### 6.3 The agent of this machine

The runner reads two files in the configuration directory (`~/.config/minifactory/` on Linux): `agent.toml`, what to launch, and `machine.toml`, which projects and how many sessions. A job asks for the agent named `claude`, so declare it under that name, not as the top-level `default` form:

```toml
# ~/.config/minifactory/agent.toml
[agents.claude]
command = ["claude", "--session-id", "{agent_session}", "--model", "{model}",
  "--permission-mode", "acceptEdits", "--setting-sources", "project,local",
  "--allowedTools=Bash(minifactory *),Bash(git *),Bash(cargo *),Edit,Write", "-p"]
prompt = "Run \"minifactory instructions {role}\" and follow it for {mission}."
```

`claude` must be signed in on this machine: the runner gives it no credentials. Then write `machine.toml`. `minifactory machine setup` asks the questions in a fixed order and stops at the first empty answer of a list; an empty line ends the projects, another ends the accounts, another ends the pools:

```
machine name: mybox
project address (empty to finish): http://127.0.0.1:8080/p/demo
priority, 1 to 100: 50
pools it may use, comma separated (empty for all):
project address (empty to finish):
account name (empty to finish):
pool name (empty to finish): local
kind (local): local
agent of agent.toml: claude
models, comma separated: sonnet
slots: 1
builds the project (y/n): y
isolation (worktree or container, empty for worktree):
tags, comma separated (empty for none):
pool name (empty to finish):
wrote /home/me/.config/minifactory/machine.toml
```

`models` must hold what the missions ask: a mission whose `model` the pool does not offer is never claimed, and the runner says nothing. `sonnet` matches a mission that says `sonnet`; the catalog `catalog/models.toml` maps the full names. `minifactory machine show` checks the result:

```
machine mybox
project http://127.0.0.1:8080/p/demo priority 50
no [[account]] declared: each pool has an account of its own, metered
account local unknown, metered, no slot limit
pool local local, agent claude, account local, models sonnet, 1 slots, 0 busy, 1 free, isolation worktree, builds
```

### 6.4 `doctor`

```sh
minifactory doctor
```

```
ok   project: http://127.0.0.1:8080/p/demo
ok   server: answers, and the token reaches the project
ok   git: the remote answers with these credentials
ok   duckdb: the server answers a warehouse query
ok   machine: 1 pool(s) declared
ok   pool local: claude found for agent claude
fail runner: no runner is registered with the project (fix: minifactory runner start)
```

The last line is expected until the runner has started once; after it, `ok   runner: registered: local`. A `duckdb` failure is the server's: it needs the `duckdb` command line on its `PATH` (section 1).

### 6.5 A first mission

A small one, with no checks to pass, so that a stop is the factory's and not the code's. Write `plan.toml` (it stays untracked) and create it:

```toml
title = "Write a greeting"
body = "Create hello.txt at the root with one line: Hello."
touches = ["hello.txt"]
difficulty = "low"
model = "sonnet"

[[milestones]]
position = 1
title = "Write hello.txt"
body = "hello.txt holds Hello."
```

```sh
minifactory mission new --from plan.toml
minifactory mission ready MIS-0001     # a human gate
minifactory run MIS-0001               # a human gate: releases the job
```

```
mission MIS-0001 draft DRV-0002 Write a greeting
next minifactory mission ready MIS-0001
mission MIS-0001 ready Write a greeting
next minifactory run MIS-0001
MIS-0001 coder job 1 queued: next for a runner
```

`mission ready` does not start anything: until `run`, a job waits and no runner takes it.

### 6.6 Start the runner

With the runner token, in the repository (it can run in another terminal and in the same directory; leave it open):

```sh
MINIFACTORY_TOKEN=<the runner token> minifactory runner start
```

It claims one job per free slot, makes the worktree `.minifactory/worktrees/MIS-0001` on the branch `minifactory/MIS-0001`, loads the workspace of the mission and launches the agent. Watch it from the human side:

```sh
minifactory list sessions
minifactory logs MIS-0001 -f
minifactory                    # the view, on a terminal
```

```
session SES-0001 ended MIS-0001 coder mybox 2026-12-06T11:40:33Z 2026-12-06T11:40:33Z 60 2026-12-06T11:40:35Z exited_1 coder on MIS-0001
```

(Not run here.) The mission then goes through the coder, the checks, the review (up to three rounds of fixes) and the merge of its pull request. The agent ends its own session with `minifactory finish`, which (not seen here) refuses while a drive file is unsynced or in conflict, a milestone is open, the branch is not pushed or the report is missing, one reason a line.

Stop the runner with Ctrl-C once: it claims nothing more and lets the sessions end. A second Ctrl-C ends them now.

### 6.7 When a step stops

- **Nothing is claimed and the runner is silent.** The job asks for something no pool of this machine offers: the agent name (`claude`), the `model` of the mission, a `tag`, `builds`. Compare `minifactory show MIS-0001` with `minifactory machine show`, and `minifactory settings show` for `model.*`, `tags.*` and `isolation.*`.
- **A job comes back every five seconds.** The agent exits at once, so the session ends `exited_1` and the job is queued again, with no pause and no limit. Read the log (`minifactory logs SES-0001`): in the run above it said `Authentication error · Claude Code isn't signed in`. Stop the runner, fix the cause, and start it again. `minifactory mission hold MIS-0001 "<why>" --next "<command>"` stops the loop without stopping the runner.
- **`drive sync: the server is not reached, changes wait: DRV-0001 is outside the mission and session this job token is scoped to`.** A warning on every round of the runner: the project drive created by `init` is outside the scope of a job token. It does not stop the session.
- **A held mission** is yours: `minifactory show MIS-0001` says why, and `minifactory mission release MIS-0001` goes on.
- **A refused `finish`** lists what is left; do what each line says and run it again. A drive file in conflict leaves a conflict copy beside it: keep one, delete the other, and sync.
- **A red check** sends the mission to the fixer. After three rounds still not valid, it goes to `problem`: `minifactory mission resolve MIS-0001 done|abandoned`.

### 6.8 Stop and clean up

```sh
minifactory mission abandon MIS-0001        # only when no session of it is live
git worktree remove --force .minifactory/worktrees/MIS-0001
git branch -D minifactory/MIS-0001
```

The server is stopped with `systemctl stop minifactory-server`; its data directory, and with it the project, stays until you delete it.

### Gaps

- The agent session was not run to its end here: `claude` was not signed in on the machine of the run, so nothing past the first claim was seen. No mission reached `merged`, and neither the coder's work, `finish`, the checks, the review nor the merge was exercised. Steps 6.6 and after, from the agent's first command, are written from the commands' help and the decisions, not from a run.
- The merge goes through a GitHub App (`[github]` in `server.toml`, and `project create --repository`); the project of the run had no repository, so the merge was not tried.
- `Costed` (the cost of a session) is missing when the agent ends its own session with `finish`: that session reports no cost.
- The pool kind `cloud` does not exist yet (MIS-0248): only `kind = "local"` is accepted.
- A runner whose agent fails at once retries the same job every five seconds, forever (see 6.7).
- `doctor` checks `origin` with `git ls-remote origin HEAD`, so a bare repository without a `HEAD` fails it although pushes work.
