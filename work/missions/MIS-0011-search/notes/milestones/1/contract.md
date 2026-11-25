# Milestone 1 contract

| # | Requirement (verbatim, shortened) | Variants | Test (crates/minifactory-cli/src/search.rs, `mod tests`) |
| --- | --- | --- | --- |
| 1.1 | pure function: query + text of one field -> hits | - | every test below calls `hits` |
| 1.2 | each line containing the query, ignoring case with `to_lowercase` on both sides | ASCII lower and upper; non-ASCII upper; query in mixed case | `ascii_case_is_ignored_on_both_sides`, `non_ascii_case_is_ignored` |
| 1.3 | line number starting at 1, line as written unchanged | middle of a line; first line; last line | `a_match_in_the_middle_of_a_line_keeps_the_line_as_written`, `the_first_and_the_last_line_of_a_body` |
| 1.4 | a title is a text of one line | one-line text gives line 1 | `ascii_case_is_ignored_on_both_sides` (titles) |
| 1.5 | two matching lines give two hits, in line order | - | `two_lines_of_one_body_give_two_hits_in_order` |
| 1.6 | no match gives none | - | `no_match_gives_no_hit` |
| 1.7 | query checked before any read: empty, only whitespace, line break (`\n` or `\r`) refused with one-line `Failure` naming query and reason | empty; spaces and tab; `\n`; `\r` | `each_refused_query_names_itself_and_its_reason`; "before any read" end to end in milestone 2 (`a_refused_query_is_one_line_on_stderr`, run outside a repository) |

Ruling: `lines()` splits the text, so a `\r\n` ending is not part of "the line as written"; why: bodies are written with `\n` and `show` prints `body.lines()` the same way; if wrong: a CRLF body would print without its `\r`.
Ruling: the line-break check runs before the whitespace check, so "\n" is refused as a line break; why: the more specific reason; if wrong: only the reason's wording changes.
