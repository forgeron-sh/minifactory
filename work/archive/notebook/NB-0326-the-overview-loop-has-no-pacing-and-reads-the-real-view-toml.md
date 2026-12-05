+++
id = "NB-0326"
status = "open"
source = "MIS-0105 review 1"
file = "crates/minifactory-cli/src/overview.rs"
commit = "6a00a31"
kind = "design"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

The overview screen (`view --all`) has its own loop with no frame pacing, unlike `view` since MIS-0105. Its tests play `Opened` on the real configuration directory's `view.toml`, as MIS-0104 found for `Seen`: a test run can read the developer's settings.
