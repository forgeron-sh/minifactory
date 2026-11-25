# MIS-0026 contract

- default search finds an open question, text and JSON: `a_search_without_type_finds_an_open_question_in_text_and_json` (fails on old code)
- order decision, question, drive: `a_search_without_type_prints_decisions_then_questions_then_drives`, text and JSON (fails on old code)
- sessions not in default search, still found by `--type sessions`: `a_search_without_type_leaves_sessions_out_and_type_sessions_finds_them` (guards preserved behaviour, passes on old code)
- existing tests unchanged: seeded data not extended.
