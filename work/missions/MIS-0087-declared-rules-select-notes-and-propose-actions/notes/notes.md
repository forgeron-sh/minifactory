milestone 1: status: closed; tests commit: 0dd53a9   code commit: 3eebf32
milestone 2: status: closed; tests commit: 0dd53a9   code commit: ece669f
milestone 3: status: closed; tests commit: 0dd53a9   code commit: 4599aa5
ruling: one tests commit for the three milestones, with compiling stubs; why: the stubs and fields are shared by the three; if wrong: a reviewer wants three tests commits.
ruling: NoteFacts holds `title`; why: the mission body lists `- <ID> <title>`; if wrong: none, an extra field.
surprise: no type set has every property, so "every optional key at once" is split over defect and the other types; evidence: rule/tests.rs a_rule_using_every_optional_key_a_type_set_allows_parses
next: report.md
