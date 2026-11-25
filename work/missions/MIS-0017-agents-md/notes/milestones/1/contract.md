# Milestone 1 contract: the digest

| Requirement | Variants | Test (crates/minifactory-cli/src/agents.rs) |
| --- | --- | --- |
| Pure function: decisions in, text of AGENTS.md out | - | `digest(&[Decision]) -> String`, no I/O |
| Header line, blank line, `# Accepted decisions` | with and without accepted decisions | `the_exact_text_of_two_sections`, `no_accepted_decision_says_so` |
| Each accepted decision: `## DEC-NNNN: <title>`, blank line, body as written, blank line | body ending with a line break, without one, empty | `the_exact_text_of_two_sections`, `an_empty_body_gives_a_heading_and_a_blank_line` |
| Identifier order | given out of order | `accepted_decisions_come_out_in_identifier_order` |
| No accepted decision: `No decision is accepted yet.` after the heading | - | `no_accepted_decision_says_so` (also when only other statuses are given) |
| Ends with exactly one line break | last body with no, one and several trailing line breaks; empty case | `the_text_ends_with_exactly_one_line_break` |
| proposed, rejected, superseded never appear | each of the three | `only_the_accepted_decision_appears` |
| Same input, same bytes | - | `the_same_decisions_give_the_same_bytes` |

Rulings:
- ruling: blank lines separate; nothing is inserted where the mission names none (no blank line between `# Accepted decisions` and the first section or the "No decision" line); why: the mission's words; if wrong: one line of output to change.
- ruling: the last section's trailing blank line is dropped, and trailing line breaks of the whole text collapse to one; why: "ends with exactly one line break" wins at the end; if wrong: one line.
- ruling: a body without a final line break gets one, so the blank line after it is a blank line; an empty body adds no line; why: otherwise the next heading would join the body; if wrong: small.
