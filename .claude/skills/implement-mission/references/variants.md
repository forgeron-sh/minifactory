# Variants: what a requirement ranges over

Read in phase 1. For each requirement with a quantifier, walk these dimensions and write one contract row per case that applies. Stop at the cases the mission's Scope excludes, and say so in the row.

| Dimension | Cases to list | What happened when it was skipped |
| --- | --- | --- |
| Paths to the rule | each public function, each CLI command, the binary under each role | a rule held through `write_group` and not through `append` (MIS-0003) |
| Sibling folders and kinds | missions, milestones, fixes, decisions, drives, counters | a check right for a target in its own folder and wrong for a target in another folder (MIS-0005, NB-0022) |
| Location | the local clone, the authority, after a fetch, after a push by another clone | a test placed the bad ref in the clone and not on the authority (MIS-0005) |
| Roles and actors | `human`, each agent role | a gate tested for one role only |
| States | each state the entity can be in, including the one before creation | a diverged counter not covered (MIS-0006) |
| Outcome | success and refusal, and what is written in each | a refusal that still wrote half a group |
| Limits | both edges of each limit, and one past it | |
| Malformed input | the classes the mission names, no more | |

A table-driven test that loops over the rows is fine. One test per row is fine. A row with no test needs a written reason.
