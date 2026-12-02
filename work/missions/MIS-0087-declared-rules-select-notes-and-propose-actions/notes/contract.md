# Contract MIS-0087

Each checklist line maps to tests in `crates/minifactory-model/src/rule/tests.rs` (R), `alert/tests.rs` (A), `question/tests.rs` (Q), `entity/tests.rs` (E).

| Line | Variants | Tests |
| --- | --- | --- |
| parse accepts | example, comments, empty, every optional key | R: the_example_rules..., a_file_of_comments..., a_rule_using_every_optional_key... |
| parse refuses | one test per input class (macro `refuses!`) | R: names, types, status, scope, properties, blocking, files, missions_since, group, at_least, actions, titles |
| stored before reads back byte for byte | mission, alert, question; with fields reads equal | E, A, Q (guard preserved behaviour: pass before the code) |
| NoteFacts per type | 7 types, imported debt, alert and question per status | R: the_facts_of_* |
| each filter alone | type, status, scope, 6 properties, empty property, blocking, files | R: one test per filter |
| missions_since | after T, equal T, running/abandoned | R: three tests |
| at_least | 3 give one, 2 none, id order | R |
| acting once | 6 open mission states, raised/acknowledged alert, open question; done, abandoned, closed, answered, other rule, no rule | R: macro per case |
| group = file | per file in path order, two-file note, group of one, no code link, below threshold consumes nothing | R |
| body | first line, File line, mission note lines | R |
| builders | raise_by_rule, ask_by_rule, mission, milestone, wrong action | A, Q, R |
| no I/O, toml only | read of rule.rs and rule/ | review |
| preserved | workspace tests | final run |

Rulings:
- "A rule using every optional key at once" cannot name every property: no type set has them all (a defect has no priority, a debt no severity). The test uses `defect` with every key the type has and the other properties in separate accepted shapes.
- `NoteFacts` also holds `title`: the mission body lists `- <ID> <title>` per note.
- The body of a proposal is its lines joined by one line break, no blank line.
- Refusal keys are paths: `propose.lane`, `alert.level`, `inbox.title`; `action` when there is none or two tables, `propose` when it is not allowed over the types.
