# Milestone 4 contract

Tests are in crates/minifactory-model/src/debt/tests.rs, after the line "milestone 4".

| Requirement | Variants | Test |
| --- | --- | --- |
| FixClaimed by coder or fixer; status stays open; claim recorded | five roles | a_fix_claim_is_accepted_from_a_coder_or_a_fixer_only |
| claim link: Code, FIX, MIL accepted | each; Drive and the seven other kinds refused (six kinds plus Drive... EntityKind has eight: Fix and Milestone ok, six refused, plus Drive link = 7); bad code link | a_fix_claim_links_code_a_fix_item_or_a_milestone |
| Fixed, Obsoleted, MovedToProject by reviewer or human | five roles x three events | fixed_obsolete_and_moved_to_project_are_accepted... |
| Obsoleted reason follows the title's rules | blank, break, CR, escape, 121, 120 multibyte | an_obsolete_reason_follows_the_title_rules |
| MovedToProject refused on Project scope; allowed in every status | project; mission scopes; fixed; obsolete | moving_a_project_debt..., only_an_open_debt... |
| FixClaimed, Fixed, Obsoleted refused unless open | fixed and obsolete x three events | only_an_open_debt_is_claimed... |
| every event before written_at refused | four events; same second ok | an_event_before_the_time_written... |
| refused event leaves debt equal | three refusals | a_refused_event_leaves... |
| replay claim then fix validates | and the reverse order refused | replaying_a_claim_then_a_fix... |
| Refusal variants name the note by EntityId, role and event | text | refusals_name_the_note... |
