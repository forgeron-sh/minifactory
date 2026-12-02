+++
id = "NB-0263"
status = "open"
source = "MIS-0090 review 1, note 3"
file = "crates/minifactory-cli/src/init.rs"
commit = "111b875"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`init` with an authority now does network I/O: a fetch, and a push when it creates the drive. An unreachable path fails fast and is tested. `run_git` sets `GIT_TERMINAL_PROMPT=0`, so git does not stop at a credential prompt. It sets no timeout, though, so a host that never answers holds `init` for as long as git or ssh waits. Before this mission, `init` never touched the network.

If this matters, a later mission could add a connect timeout (`http.lowSpeedTime`, ssh `ConnectTimeout`) to `run_git`'s network calls. Small.
