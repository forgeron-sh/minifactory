+++
id = "DEC-0043"
title = "A plain list row carries its type's detail as positional fields, each always present (`-` when empty), in a fixed order per type, with the title last"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0041 gave agents a plain form, one fact per line, and said it changes only with a decision. MIS-0062 built `list` rows as `<kind> <id> <state> <title>`: a drive's head and size, a session's host and times and a question's fields, shown in the human form and in JSON, are missing for agents (NB-0196). Adding them needs an order, since the title is free text and must stay last.

On 2026-12-01 the human approved the supervising agent's proposals and delegated the decision and its execution.

## Choice

- A plain `list` row is `<kind> <id> <state> <field>... <title>`. Each type has a fixed list of fields, in a fixed order; every field is always printed, `-` when it has no value, so the title always starts at the same position for a type and `cut`, `awk` or a split on spaces finds every field.
- A field's value has no space: times in RFC 3339 UTC, sizes in bytes, hashes short (7 characters), a host name with any space replaced by `_`.
- The fields of each type are the ones its human row and its JSON object already show beyond the state, in that order. The guide lists them per type, under "Reading Minifactory from an agent".
- Adding a field at the end of a type's list, before the title, needs a decision, like any change of the plain form. JSON stays the stable contract for scripts.

## Consequences

- An agent reading `list` gets what the human sees, without `--json`.
- The plain tests that dropped the session host assertions (MIS-0062) get them back.
