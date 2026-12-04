+++
id = "NB-0333"
status = "open"
source = "MIS-0113 review 1"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "88c1798"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`wait_with_deadline` reads the group id only at expiry: when the leader has already exited and been reaped while another member keeps the pipe open, `getpgid` fails and the group is never signalled, yet the panic says "the child and its group were killed". Reproduced with `sh -c 'sleep 1000 & exit 0'`, `process_group(0)` and a 2 s deadline: the `sleep` outlived the test. Reading the group id at entry and killing that group at expiry fixes it.
