+++
id = "NB-0049"
status = "fixed"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/session.rs"
commit = "0f4631b"
+++

A session descendant that calls setsid or setpgid leaves the process group and escapes the timeout. Agent CLIs often start their tool shells detached so they can kill them by group, so this may be common with real agents. Catching it needs a cgroup or PR_SET_CHILD_SUBREAPER.

Fixed on Linux by MIS-0053 (`0f4631b`, valid at review 1, 2026-11-28). macOS and Windows stay an accepted risk (DEC-0036).
