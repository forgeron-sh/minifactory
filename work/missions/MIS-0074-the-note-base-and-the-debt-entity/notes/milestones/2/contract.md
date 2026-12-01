# Milestone 2 contract

Tests are in crates/minifactory-model/src/note/tests.rs.

| Requirement | Variants | Test |
| --- | --- | --- |
| NoteBase fields | all six | a_note_is_written_with_its_fields |
| title not blank, no control, at most 120 chars | blank forms, control forms, 120/121, multibyte | a_title_is_one_non_blank_line... |
| body at most 2048 bytes, no control but \n \t | empty, 2048, 2049, multibyte bytes, \r, escape, NUL | a_body_is_at_most_2048_bytes... |
| NoteScope Project, Mission, Initiative | serde of each | the_scopes_and_links_are_written... |
| author: agent has session, human none | 4 roles with/without, human with/without; at check and at writing | an_agent_has_a_session... |
| link paths pass check_path | Code and Drive, each PathIssue | a_code_or_drive_path_passes... |
| commit 7 to 64 lowercase hex | 6/7/40/64/65, uppercase, non-hex, blank, newline | a_commit_is_7_to_64... |
| two equal links refused | per link kind, by position, near-equal distinct | two_equal_links_are_refused... |
| any entity kind linkable (Notes for the coder) | all seven kinds before Debt | any_entity_kind_can_be_linked |
| Priority and Effort text, serde, refused values | each value; refused list incl. xs, Xs, huge, critical, empty, " high", also serde | three tests |
| scope check | role x scope: own mission ok per agent; other mission refused per agent, ok human; Project reviewer+human ok, three refused; Initiative refused for five naming DEC-0048; agent without session mission | five scope tests |
| one NoteError, a variant per refusal | all variants asserted by equality | all |
| link to itself (base helper, used by Debt) | match and non-match | the_base_refuses_a_link_to_the_note_itself |
| note.rs names no Debt type | grep | command |
