+++
id = "NB-0015"
status = "open"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/transport.rs"
commit = "a2860a2"
+++

`--end-of-options` stops git from reading a caller's string as an option, and git 2.43 also blocks a repository path or ssh host starting with `-` ("strange pathname"). A legitimate path that starts with `-` then needs `./`.
