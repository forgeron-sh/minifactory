+++
id = "NB-0052"
status = "fixed"
fixed_by = "186eda2, MIS-0016"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "5801df7"
+++

.minifactory/agent.toml sits in the working tree that agent sessions write to. A coder session can rewrite the command that the human's next run reviewer executes, including the role marker it sets. The location comes from the mission, so this is a question for a decision, for example the file living outside the repository or in the user's config directory.
