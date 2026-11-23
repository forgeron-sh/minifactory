+++
id = "NB-0028"
status = "open"
source = "MIS-0006 review"
file = "crates/minifactory-cli/src/sync.rs"
commit = "d858806"
+++

When a counter diverges, `sync` prints `minifactory log missions`, which the CLI refuses. For a counter, print only the `git update-ref` and pick the first diverged entity ref for `log`. The test only diverged a decision, so it could not catch it: a rule that prints a fix is tested on each kind of ref it can name.
