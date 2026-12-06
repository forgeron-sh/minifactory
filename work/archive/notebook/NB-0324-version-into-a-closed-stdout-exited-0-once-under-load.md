+++
id = "NB-0324"
status = "fixed"
source = "MIS-0110 coder and review 1"
file = "crates/minifactory-cli/tests/cli/pipe.rs"
commit = "7dd1726"
kind = "question"
actor = "normal use"
evidence = "seen once"
disposition = "MIS-0113, a38cc19"
+++

`pipe::version_into_a_closed_stdout_exits_1_without_a_panic` failed once in a group-B run at a load average of 11 to 16 (exit 0, expected 1), then passed six times alone and in the workspace run. Likely a race between the reader closing the pipe and the binary writing its version; not reproduced since. A later mission reruns it under load to see whether the test or the product decides the order.
