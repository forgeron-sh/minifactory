+++
id = "QST-0263"
type = "QST"
title = "init with an authority now does network I/O"
status = "open"
priority = ""
source = "NB-0263, MIS-0090 review 1, note 3"
closed_by = ""
blocking = false
+++

## What

`init` with an authority now does network I/O: a fetch, and a push when it creates the drive. An unreachable path fails fast and is tested. `run_git` sets `GIT_TERMINAL_PROMPT=0`, so git does not stop at a credential prompt. It sets no timeout, though, so a host that never answers holds `init` for as long as git or ssh waits. Before this mission, `init` never touched the network.

If this matters, a later mission could add a connect timeout (`http.lowSpeedTime`, ssh `ConnectTimeout`) to `run_git`'s network calls. Small.

## Where

- Note: `work/archive/notebook/NB-0263-init-with-an-authority-now-does-network-io.md` (kind `question`)
- File: crates/minifactory-cli/src/init.rs
- Commit: 111b875
- Actor: normal use
- Evidence: read only
- Disposition: none
