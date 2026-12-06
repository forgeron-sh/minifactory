+++
id = "NB-0015"
status = "obsolete"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/transport.rs"
commit = "a2860a2"
+++

`--end-of-options` stops git from reading a caller's string as an option, and git 2.43 also blocks a repository path or ssh host starting with `-` ("strange pathname"). A legitimate path that starts with `-` then needs `./`.

Obsolete at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): the authority is always a configured remote's name (`minifactory-store/src/config.rs:78-87`, NB-0016), so no path or URL is given to git as the remote
