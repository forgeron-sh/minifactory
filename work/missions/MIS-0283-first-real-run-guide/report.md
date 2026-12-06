# Report MIS-0283

The guide is section 6 of `docs/self-hosting.md`, with a pointer from `docs/getting-started.md`. I ran it on commit 9ab1755e of main, on a Linux container, with the server and the CLI built from that commit and the DuckDB command line from the `duckdb-cli` wheel.

## What was run, and what it showed

From an empty data directory: `minifactory-server init`, `project create demo`, `token mint` (human and runner), `login` by `MINIFACTORY_TOKEN`, `project add`, `init`, `machine setup` (answers piped in), `machine show`, `doctor`, `mission new`, `mission ready`, `run`, `runner start`, `list sessions` and `logs`. The outputs quoted in the guide are the ones printed. Every command the guide names answers `--help` (`for c in "login" "project add" ... ; do minifactory \$c --help; done` over 18 CLI commands and 3 server commands printed 21 `ok` and no `MISSING`; the reviewer re-checked the flags).

## Where it stopped

No mission reached `merged`. `claude` is not signed in in this container, so the agent of the first session exited at once (`Authentication error`) and the runner queued the same job again every five seconds, nine sessions in 45 seconds, until I stopped it. Nothing after the first claim (the coder's work, `finish`, checks, review, merge) was run; the merge also needs a GitHub App and the project had no repository. The guide says so in its gaps list. The next real test is the same guide on Ely's machine.

## Awkward points found, all written in the guide and none fixed (no code changes in this mission)

- A job asks for the agent named `claude`, but the example in getting-started writes the top-level `default` form and `machine setup` asks for "agent of agent.toml": with `default`, nothing is ever claimed and the runner says nothing. Same when the mission's `model` is not one the pool lists.
- The owner token cannot run or claim; a human token and a runner token are needed.
- A runner whose agent fails at once retries without pause or limit. A follow-up slice should add a backoff or put the mission in `problem` after N failed sessions.
- Every runner round warns `drive sync: … DRV-0001 is outside the mission and session this job token is scoped to`.
- `doctor` fails the `git` line on a bare `origin` with no `HEAD`.
- `pkill -f` of the server also matches the shell that runs it; irrelevant to users.

## Checklist

- Commands run on a real machine: yes up to the first session, log above. Past it: no.
- First mission `merged`: no, the gaps list names why.
- No command missing from `--help`: shown by the loop above.
- No code touched, so fmt and tests do not apply. Touches were not widened.
