+++
id = "NB-0049"
status = "open"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/session.rs"
commit = "5801df7"
+++

A session descendant that calls setsid or setpgid leaves the process group and escapes the timeout. Agent CLIs often start their tool shells detached so they can kill them by group, so this may be common with real agents. Catching it needs a cgroup or PR_SET_CHILD_SUBREAPER.
