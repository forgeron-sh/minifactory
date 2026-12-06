+++
id = "NB-0065"
status = "fixed"
source = "MIS-0016 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "88e4cdb"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

When `XDG_CONFIG_HOME`, or `HOME` with `XDG_CONFIG_HOME` unset, points into the working tree `run` is invoked in (a dotfiles repository at `$HOME`, or a human who exports `XDG_CONFIG_HOME=$PWD`), the user configuration file is inside the working tree that sessions write, and `run` reads it. Reproduced with the binary at `c373925`: `XDG_CONFIG_HOME=<repo> minifactory run MIS-0001 coder --lane full --dry-run` shows the command from `<repo>/minifactory/agent.toml`; likewise `HOME=<repo>` with `<repo>/.config/minifactory/agent.toml`. It is DEC-0013's rule applied as written, and only the invoking human sets that environment, so it does not block.

A later mission could refuse a configuration path inside the working tree, about ten lines in `run.rs` plus a test; it needs a decision first, since DEC-0013 does not say so.
