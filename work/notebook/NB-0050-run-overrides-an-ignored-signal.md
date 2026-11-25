+++
id = "NB-0050"
status = "fixed"
fixed_by = "4e20556, MIS-0014"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/session.rs"
commit = "5801df7"
+++

Registering handlers for INT, TERM and HUP replaces an inherited SIG_IGN, so the session gets the default action and run forwards a signal the caller chose to ignore. nohup minifactory run does not protect the session. One option is to leave a signal alone when it is ignored at startup.
